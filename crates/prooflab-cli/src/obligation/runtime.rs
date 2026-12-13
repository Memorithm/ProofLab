use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use prooflab_core::{EnvironmentLock, ReproMeta, VerificationJob, sha256_bytes};
use prooflab_lean::{
    BubblewrapIsolation, CgroupV2Policy, EvidenceVerificationOutcome, LeanIsolationLimits,
    LeanKernel, LeanProcessLimits, TheoremAuditError, TheoremAuditPolicy, VerificationError,
};

use super::{Bundle, Checked, Fault, hex32, integrity, read_bounded};

fn environment(error: impl std::fmt::Display) -> Fault {
    ("environment_drift", error.to_string())
}

fn isolation(error: impl std::fmt::Display) -> Fault {
    ("isolation_unavailable", error.to_string())
}

fn location(key: &str) -> Checked<PathBuf> {
    let path = std::env::var_os(key)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| isolation(format!("missing {key}")))?;
    PathBuf::from(path).canonicalize().map_err(isolation)
}

fn output(cmd: &mut Command) -> Checked<String> {
    let result = cmd.output().map_err(environment)?;
    if !result.status.success() {
        return Err(environment(format!("cannot observe {cmd:?}")));
    }
    Ok(String::from_utf8(result.stdout)
        .map_err(environment)?
        .trim()
        .to_owned())
}

fn revision(dir: &Path) -> Checked<String> {
    output(
        Command::new("git")
            .current_dir(dir)
            .args(["rev-parse", "--verify", "HEAD"]),
    )
}

fn digest(path: &Path) -> Checked<String> {
    let bytes = read_bounded(path, 64 << 20).map_err(environment)?;
    Ok(hex32(&sha256_bytes(&bytes)))
}

pub(super) struct Runtime {
    pub lock: EnvironmentLock,
    kernel: LeanKernel,
    project: PathBuf,
    repro: ReproMeta,
}

impl Runtime {
    // All executable paths come from the trusted operator, never from a bundle.
    pub fn observe(input: &Bundle, measurements: &mut BTreeMap<String, String>) -> Checked<Self> {
        let cgroup = location("PROOFLAB_CGROUP_ROOT")?;
        let root = location("PROOFLAB_LEAN_RUNTIME_ROOT")?;
        let lake = location("PROOFLAB_LAKE_BINARY")?;
        if lake != root.join("bin/lake").canonicalize().map_err(isolation)? {
            return Err(isolation("Lake is outside the configured toolchain"));
        }
        let project = std::env::current_dir().map_err(environment)?;
        let (lock, repro) = observe_project(&project, &root, &lake, input, measurements)?;
        let limit = 8 * 1024 * 1024 * 1024;
        let sandbox = BubblewrapIsolation::new("/usr/bin/bwrap", "/usr/bin/prlimit")
            .with_runtime_root(root)
            .with_limits(LeanIsolationLimits {
                max_address_space_bytes: limit,
                max_processes: 1024,
                max_lean_threads: 1,
                ..LeanIsolationLimits::default()
            })
            .with_cgroup_v2(CgroupV2Policy::new(cgroup).with_limits(limit, 1024, 200_000, 100_000));
        let kernel = LeanKernel::new(lake)
            .with_isolation(sandbox)
            .with_limits(LeanProcessLimits {
                timeout: Duration::from_millis(input.timeout_ms),
                ..LeanProcessLimits::default()
            });
        Ok(Self {
            lock,
            kernel,
            project,
            repro,
        })
    }

    pub fn job(&self, input: &Bundle, policy: &TheoremAuditPolicy) -> Checked<VerificationJob> {
        let invocation = self
            .kernel
            .isolated_invocation_contract_for_theorem(policy)
            .map_err(isolation)?;
        VerificationJob::new(
            &input.formal,
            input.source.as_bytes(),
            invocation,
            self.repro.clone(),
        )
        .map_err(integrity)
    }

    pub fn verify(
        &self,
        input: &Bundle,
        job: &VerificationJob,
    ) -> Checked<EvidenceVerificationOutcome> {
        // Stage only the exact reviewed bytes in the trusted project. In
        // particular a bundle's own lakefile must never select the Lake root.
        let path = self
            .project
            .join(format!(".prooflab-obligation-{}.lean", std::process::id()));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .map_err(|e| ("staging_error", e.to_string()))?;
        let result = file
            .write_all(input.source.as_bytes())
            .map_err(|e| ("staging_error", e.to_string()))
            .and_then(|()| {
                drop(file);
                self.kernel
                    .verify_untrusted_obligation_with_lock(
                        &input.obligation,
                        &input.formal,
                        job,
                        &path,
                        &self.lock,
                    )
                    .map_err(|err| classify(&err))
            });
        fs::remove_file(path).map_err(|e| ("staging_error", e.to_string()))?;
        result
    }
}

fn observe_project(
    project: &Path,
    root: &Path,
    lake: &Path,
    input: &Bundle,
    measurements: &mut BTreeMap<String, String>,
) -> Checked<(EnvironmentLock, ReproMeta)> {
    let expected = ReproMeta::bootstrap("PL-3.1");
    let lean = root.join("bin/lean");
    let lean_version = output(Command::new(&lean).arg("--version"))?;
    let mathlib = project.join(".lake/packages/mathlib");
    let mathlib_revision = revision(&mathlib)?;
    if !lean_version.starts_with("Lean (version 4.33.1,")
        || mathlib_revision != expected.mathlib_revision
        || fs::read("lakefile.lean").map_err(environment)?
            != include_bytes!("../../../../lakefile.lean")
        || fs::read("lean-toolchain").map_err(environment)?
            != include_bytes!("../../../../lean-toolchain")
        || project.join("lakefile.toml").exists()
    {
        return Err(environment(
            "Lean, mathlib or project configuration differs from the pins",
        ));
    }
    measurements.insert("lean_version".into(), lean_version);
    for (name, path) in [
        ("lean", lean),
        ("lake", lake.to_path_buf()),
        ("Init.olean", root.join("lib/lean/Init.olean")),
        ("lakefile.lean", project.join("lakefile.lean")),
        ("lake-manifest.json", project.join("lake-manifest.json")),
    ] {
        measurements.insert(name.into(), digest(&path)?);
    }
    if input
        .formal
        .imports
        .first()
        .is_some_and(|s| s == "ProofLab.FEP.Phase")
    {
        let definition = project.join("ProofLab/FEP/Phase.lean");
        if fs::read(&definition).map_err(environment)?
            != include_bytes!("../../../../ProofLab/FEP/Phase.lean")
        {
            return Err(environment(
                "FEP definition differs from the compiled control",
            ));
        }
        measurements.insert("ProofLab.FEP.Phase.lean".into(), digest(&definition)?);
        measurements.insert(
            "ProofLab.FEP.Phase.olean".into(),
            digest(&project.join(".lake/build/lib/lean/ProofLab/FEP/Phase.olean"))?,
        );
    } else if !input.formal.imports.is_empty() {
        measurements.insert(
            "Mathlib.Data.Nat.Basic.olean".into(),
            digest(&mathlib.join(".lake/build/lib/lean/Mathlib/Data/Nat/Basic.olean"))?,
        );
    }
    let fingerprint = hex32(&sha256_bytes(
        &serde_json::to_vec(measurements).map_err(environment)?,
    ));
    let observed = EnvironmentLock::new(
        "v4.33.1",
        mathlib_revision,
        revision(project)?,
        &fingerprint,
    )
    .map_err(environment)?;
    let mut repro = ReproMeta::bootstrap(fingerprint);
    repro.prooflab_revision.clone_from(&input.revision);
    Ok((observed, repro))
}

fn classify(err: &VerificationError) -> Fault {
    let code = match err {
        VerificationError::TheoremAudit(
            TheoremAuditError::ForbiddenAxioms(_) | TheoremAuditError::SorryAxiom,
        ) => "forbidden_axiom",
        VerificationError::TheoremAudit(_) => "audit_error",
        VerificationError::SourceDigestMismatch => "source_mismatch",
        VerificationError::Drift(_) | VerificationError::LockIntegrity => "environment_drift",
        VerificationError::Io(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            "technical_error"
        }
        VerificationError::Io(_) => "isolation_error",
        _ => "integrity_error",
    };
    (code, err.to_string())
}
