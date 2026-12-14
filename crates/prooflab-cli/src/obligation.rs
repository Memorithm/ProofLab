//! PL-3.1. Only the isolated obligation API can supply a proof for this path.
mod bundle;
pub(crate) mod fep;
mod runtime;
pub(crate) mod search;

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::Args;
use prooflab_core::{
    EnvironmentLock, KernelOutcome, KernelResult, ProofArtifact, ProofArtifactId, VerificationJob,
    reproduce, sha256_bytes,
};
use prooflab_fs_store::FsProofStore;
use prooflab_lean::{EvidenceVerificationOutcome, TheoremAuditPolicy};
use serde::{Deserialize, Serialize};

use self::bundle::{Bundle, read_bounded};
use super::{CliReport, err_string, hex32};

type Fault = (&'static str, String);
type Checked<T> = Result<T, Fault>;

fn integrity(error: impl std::fmt::Display) -> Fault {
    ("integrity_error", error.to_string())
}

#[derive(Debug, Args)]
struct Destination {
    /// Trusted single-writer directory outside the submitted bundle.
    #[arg(long)]
    store: PathBuf,
    /// New operator-assigned attempt ID. Reuse fails, including after a crash.
    #[arg(long)]
    attempt: String,
}

#[derive(Debug, Args)]
pub struct VerifyArgs {
    #[command(flatten)]
    destination: Destination,
    /// Prepared claim, conjecture, formal statement, obligation and Proof.lean.
    #[arg(long)]
    bundle: PathBuf,
    /// Exact declaration reviewed by the operator.
    #[arg(long)]
    theorem: String,
    /// Expected full Git revision of the trusted workspace.
    #[arg(long)]
    revision: String,
    /// Supervisor wall-clock deadline, capped at 120 seconds.
    #[arg(long, default_value_t = 120_000, value_parser = clap::value_parser!(u64).range(1..=120_000))]
    timeout_ms: u64,
}

#[derive(Debug, Args)]
pub struct ReplayArgs {
    #[command(flatten)]
    destination: Destination,
    /// ID of a previously accepted attempt.
    #[arg(long)]
    from: String,
    /// Independently retained SHA-256 printed by the original invocation.
    #[arg(long)]
    receipt: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttemptReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cpu_usec: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    memory_peak_bytes: Option<u64>,
    pub attempt: String,
    pub receipt_sha256: String,
    pub verdict: String,
    pub diagnostic: String,
    pub proof_id_hex: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cpu_usec: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    memory_peak_bytes: Option<u64>,
    schema: String,
    attempt: String,
    parent_receipt: Option<String>,
    input: Option<Bundle>,
    observed: Option<EnvironmentLock>,
    measurements: std::collections::BTreeMap<String, String>,
    job: Option<VerificationJob>,
    allowed_axioms: Vec<String>,
    observed_axioms: Option<Vec<String>>,
    kernel: Option<KernelResult>,
    proof_id: Option<ProofArtifactId>,
    stdout: String,
    stderr: String,
    verdict: String,
    diagnostic: String,
}

const SCHEMA: &str = "prooflab.isolated-attempt.v1";

impl Record {
    fn new(attempt: &str, parent_receipt: Option<String>) -> Self {
        Self {
            cpu_usec: None,
            memory_peak_bytes: None,
            schema: SCHEMA.into(),
            attempt: attempt.into(),
            parent_receipt,
            input: None,
            observed: None,
            measurements: std::collections::BTreeMap::new(),
            job: None,
            allowed_axioms: Vec::new(),
            observed_axioms: None,
            kernel: None,
            proof_id: None,
            stdout: String::new(),
            stderr: String::new(),
            verdict: "incomplete".into(),
            diagnostic: String::new(),
        }
    }

    fn execute(&mut self, original: Option<&Record>) -> Checked<ProofArtifact> {
        self.execute_with(original, |_| Ok(()))
    }

    fn execute_with(
        &mut self,
        original: Option<&Record>,
        before: impl FnOnce(&Self) -> Checked<()>,
    ) -> Checked<ProofArtifact> {
        let input = self
            .input
            .as_ref()
            .ok_or_else(|| integrity("missing bundle"))?;
        input.validate()?;
        let policy = TheoremAuditPolicy::new(&input.theorem, std::iter::empty::<&str>())
            .map_err(|e| ("declaration_mismatch", e.to_string()))?;
        let runtime = runtime::Runtime::observe(input, &mut self.measurements)?;
        self.observed = Some(runtime.lock.clone());
        if runtime.lock.body.prooflab_revision != input.revision {
            return Err(("environment_drift", "unexpected workspace revision".into()));
        }
        let job = runtime.job(input, &policy)?;
        self.job = Some(job.clone());
        if let Some(old) = original {
            if old.observed.as_ref() != Some(&runtime.lock) || old.measurements != self.measurements
            {
                return Err(("environment_drift", "observed lock has changed".into()));
            }
            if old.job.as_ref() != Some(&job) || old.allowed_axioms != self.allowed_axioms {
                return Err(("policy_drift", "job or axiom policy changed".into()));
            }
        }
        before(self)?;
        let result = runtime.verify(input, &job)?;
        let proof = self.classify(result)?;
        if let Some(old) = original
            && (old.observed_axioms != self.observed_axioms || old.verdict != "accepted")
        {
            return Err(("replay_mismatch", "axioms or verdict changed".into()));
        }
        Ok(proof)
    }

    fn classify(&mut self, outcome: EvidenceVerificationOutcome) -> Checked<ProofArtifact> {
        self.cpu_usec = outcome.process.usage.cpu_usec;
        self.memory_peak_bytes = outcome.process.usage.memory_peak_bytes;
        self.stdout = outcome.process.stdout;
        self.stderr = outcome.process.stderr;
        self.kernel = Some(outcome.kernel_result.clone());
        match outcome.kernel_result.outcome {
            KernelOutcome::Timeout { elapsed_ms } => Err(("timeout", format!("{elapsed_ms} ms"))),
            KernelOutcome::Unknown { reason } => Err(("technical_error", reason)),
            KernelOutcome::Rejected { receipt } => {
                if receipt.exit_code == Some(1)
                    && self
                        .stdout
                        .lines()
                        .chain(self.stderr.lines())
                        .any(|s| s.contains(": error"))
                {
                    Err(("rejected", "Lean rejected the submitted proof".into()))
                } else {
                    Err((
                        "technical_error",
                        format!("unexpected exit {:?}", receipt.exit_code),
                    ))
                }
            }
            KernelOutcome::Accepted { .. } => {
                let audit = outcome
                    .theorem_audit
                    .ok_or_else(|| integrity("missing audit"))?;
                let proof = outcome
                    .proof
                    .ok_or_else(|| integrity("missing sealed proof"))?;
                if !proof.check_id()
                    || !audit.axioms.is_empty()
                    || Some(&audit.theorem_name) != self.input.as_ref().map(|b| &b.theorem)
                {
                    return Err(integrity("invalid proof or declaration audit"));
                }
                self.observed_axioms = Some(audit.axioms);
                Ok(proof)
            }
        }
    }
}

fn attempt_dir(store: &Path, id: &str) -> Result<PathBuf, String> {
    if id.is_empty()
        || id.len() > 96
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err("attempt ID must contain 1..96 ASCII letters, digits, '-' or '_'".into());
    }
    Ok(store.join("attempts").join(id))
}

fn reopen(args: &ReplayArgs) -> Checked<Record> {
    let dir = attempt_dir(&args.destination.store, &args.from).map_err(integrity)?;
    let bytes = read_bounded(&dir.join("record.json"), 32 << 20).map_err(integrity)?;
    if hex32(&sha256_bytes(&bytes)) != args.receipt {
        return Err(integrity("attempt receipt mismatch"));
    }
    let old: Record = serde_json::from_slice(&bytes).map_err(integrity)?;
    if old.schema != SCHEMA
        || old.attempt != args.from
        || old.verdict != "accepted"
        || !old.allowed_axioms.is_empty()
        || !old.observed_axioms.as_ref().is_some_and(Vec::is_empty)
    {
        return Err(integrity(
            "expected an accepted attempt with the empty axiom policy",
        ));
    }
    let input = old
        .input
        .as_ref()
        .ok_or_else(|| integrity("missing input"))?;
    input.validate()?;
    let job = old.job.as_ref().ok_or_else(|| integrity("missing job"))?;
    let lock = old
        .observed
        .as_ref()
        .ok_or_else(|| integrity("missing environment lock"))?;
    let result = old
        .kernel
        .as_ref()
        .ok_or_else(|| integrity("missing kernel result"))?;
    let id = old
        .proof_id
        .ok_or_else(|| integrity("missing proof address"))?;
    let store = FsProofStore::open(&args.destination.store).map_err(integrity)?;
    let proof = store
        .get(id)
        .map_err(integrity)?
        .ok_or_else(|| integrity("proof missing"))?;
    reproduce(&proof, lock, None).map_err(integrity)?;
    if !job.check_id()
        || !result.check_id()
        || !result.outcome.is_accepting()
        || result.obligation_id != input.obligation.id
        || result.formal_statement_id != input.formal.id
        || job.formal_statement_id != input.formal.id
        || job.repro != proof.body.repro
        || job.invocation != proof.body.kernel.invocation
        || !job.dependencies.is_empty()
        || job.proof_source_digest != input.formal.source_digest
        || proof.body.formal_statement_id != input.formal.id
        || proof.body.claim_id != input.claim.id
        || proof.body.proof_source_digest != input.formal.source_digest
        || !proof.body.dependencies.is_empty()
        || !matches!(&result.outcome, KernelOutcome::Accepted { receipt } if *receipt == proof.body.kernel)
    {
        return Err(integrity(
            "mismatched job, obligation, proof or kernel receipt",
        ));
    }
    Ok(old)
}

fn persist(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(err_string)?;
    file.write_all(bytes).map_err(err_string)?;
    file.sync_all().map_err(err_string)
}

fn run(
    command: &str,
    destination: &Destination,
    parent: Option<String>,
    prepare: impl FnOnce(&mut Record) -> Checked<ProofArtifact>,
) -> Result<CliReport, String> {
    let dir = attempt_dir(&destination.store, &destination.attempt)?;
    fs::create_dir_all(destination.store.join("attempts")).map_err(err_string)?;
    fs::create_dir(&dir).map_err(|e| format!("cannot reserve attempt: {e}"))?;
    let mut record = Record::new(&destination.attempt, parent);
    let result = prepare(&mut record).and_then(|proof| {
        let mut store = FsProofStore::open(&destination.store).map_err(integrity)?;
        record.verdict = "accepted".into();
        record.proof_id = Some(proof.id);
        let pending = serde_json::to_vec(&record).map_err(integrity)?;
        persist(&dir.join("pending.json"), &pending).map_err(integrity)?;
        store.put(&proof).map_err(integrity)?;
        Ok(pending)
    });
    let bytes = match result {
        Ok(bytes) => {
            fs::rename(dir.join("pending.json"), dir.join("record.json")).map_err(err_string)?;
            bytes
        }
        Err((code, message)) => {
            record.verdict = code.into();
            record.diagnostic = message;
            record.proof_id = None;
            let bytes = serde_json::to_vec(&record).map_err(err_string)?;
            persist(&dir.join("record.json"), &bytes)?;
            bytes
        }
    };
    #[cfg(unix)]
    fs::File::open(&dir)
        .and_then(|f| f.sync_all())
        .map_err(err_string)?;
    Ok(CliReport {
        command: command.into(),
        ok: record.verdict == "accepted",
        verification: Some(AttemptReport {
            cpu_usec: record.cpu_usec,
            memory_peak_bytes: record.memory_peak_bytes,
            attempt: record.attempt,
            receipt_sha256: hex32(&sha256_bytes(&bytes)),
            verdict: record.verdict,
            diagnostic: record.diagnostic,
            proof_id_hex: record.proof_id.map(|id| hex32(&id.0)),
        }),
        ..CliReport::default()
    })
}

pub(super) fn verify(args: &VerifyArgs) -> Result<CliReport, String> {
    run("verify-obligation", &args.destination, None, |record| {
        record.input = Some(Bundle::load(args)?);
        record.execute(None)
    })
}

pub(super) fn replay(args: &ReplayArgs) -> Result<CliReport, String> {
    run(
        "replay-obligation",
        &args.destination,
        Some(args.receipt.clone()),
        |record| {
            let old = reopen(args)?;
            record.input.clone_from(&old.input);
            record.execute(Some(&old))
        },
    )
}
