//! A closed public pilot. Only sources compiled into the operator's binary are used.
use std::fs;
use std::path::{Path, PathBuf};

use clap::Args;
use prooflab_core::fep::{
    Import, Refutation, Source, check_refutation, ingest, refute_associativity,
};
use prooflab_core::{
    Claim, ClaimBody, ClaimStatus, ConjectureCandidate, EvidenceClaim, EvidenceStrength,
    FormalStatement, FormalizationAuthority, FormalizationMeta, PromotionAuthority, PromotionMeta,
    ProofObligation, sha256_bytes,
};
use serde::{Deserialize, Serialize};

use super::{
    AttemptReport, Bundle, CliReport, Destination, ReplayArgs, attempt_dir, err_string, hex32,
    persist, read_bounded, reopen, run,
};

#[derive(Debug, Args)]
pub struct PilotArgs {
    /// Public producer envelope, pinned by the FEP adapter.
    #[arg(long)]
    input: PathBuf,
    /// New single-writer directory outside the submitted input.
    #[arg(long)]
    store: PathBuf,
    /// Full expected Git revision of the trusted project.
    #[arg(long)]
    revision: String,
}

#[derive(Debug, Args)]
pub struct ReplayFepArgs {
    #[arg(long)]
    store: PathBuf,
    /// Independently retained receipt from fep-pilot.
    #[arg(long)]
    receipt: String,
    /// Fresh prefix for the two attempts.
    #[arg(long)]
    attempt: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FepReport {
    pub observation: ClaimStatus,
    pub associativity: ClaimStatus,
    pub attempts: Vec<AttemptReport>,
    pub receipt_sha256: Option<String>,
}

#[derive(Serialize)]
struct Plan {
    schema: &'static str,
    revision: String,
    source: Source,
    imported: Import,
    associativity: Refutation,
    definition: &'static str,
    evidence: [EvidenceClaim; 2],
    obligations: [Bundle; 2],
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    plan_sha256: String,
    same: String,
    different: String,
}

pub(super) const DEFINITION: &str = include_str!("../../../../ProofLab/FEP/Phase.lean");
const SAME: &str = include_str!("../../../../ProofLab/FEP/Same.lean");
const DIFFERENT: &str = include_str!("../../../../ProofLab/FEP/Different.lean");

// Inline the exact definition into the audited bytes. Never resolve a
// project .olean on the isolated proof path, even if a stale one exists.
fn declaration(name: &str) -> Option<&'static str> {
    let module = match name {
        "fepSame" => SAME,
        "fepDifferent" => DIFFERENT,
        _ => return None,
    };
    module.strip_prefix("import ProofLab.FEP.Phase\n")
}

pub(super) fn approved_body<'a>(name: &str, source: &'a str) -> Option<&'a str> {
    let body = source.strip_prefix(DEFINITION)?.strip_prefix('\n')?;
    (declaration(name)? == body).then_some(body)
}

fn prepare_law(
    imported: &Import,
    revision: &str,
    name: &str,
    statement: &str,
) -> Result<(EvidenceClaim, Bundle), String> {
    let body = declaration(name).ok_or("unrecognized FEP declaration")?;
    let source = format!("{DEFINITION}\n{body}");
    let claim = Claim::new(ClaimBody {
        statement: statement.into(),
        assumptions: vec![],
        parents: vec![],
    });
    let evidence = EvidenceClaim::from_observations(
        claim.id,
        &[&imported.observation],
        EvidenceStrength::Suggestive,
    )
    .map_err(err_string)?;
    let conjecture = ConjectureCandidate::from_evidence(
        claim.id,
        &[&evidence],
        statement,
        vec![],
        PromotionMeta::new(
            PromotionAuthority::Agent,
            "prooflab-pl35",
            "submit the public parity control independently of associativity",
        )
        .map_err(err_string)?,
    )
    .map_err(err_string)?;
    let formal = FormalStatement::lean4(claim.id, source.as_bytes(), vec![]);
    let obligation = ProofObligation::from_conjecture(
        &conjecture,
        &formal,
        FormalizationMeta::new(
            FormalizationAuthority::Agent,
            "prooflab-pl35",
            "bind the closed Fin 4 proposition to the pinned cyclic displacement definition",
        )
        .map_err(err_string)?,
    )
    .map_err(err_string)?;
    let bundle = Bundle {
        claim,
        conjecture,
        formal,
        obligation,
        source,
        theorem: name.into(),
        revision: revision.into(),
        timeout_ms: 120_000,
    };
    bundle.validate().map_err(|(_, message)| message)?;
    Ok((evidence, bundle))
}

fn prepare(source: Source, revision: &str) -> Result<Plan, String> {
    let imported = ingest(&source).map_err(err_string)?;
    // No target triple enters the search. If the expected veto is absent, stop.
    let associativity = refute_associativity().map_err(err_string)?;
    let (a, same) = prepare_law(
        &imported,
        revision,
        "fepSame",
        "∀ a b : Fin 4, a.val % 2 = b.val % 2 → FEP.phase a b = a.val",
    )?;
    let (b, different) = prepare_law(
        &imported,
        revision,
        "fepDifferent",
        "∀ a b : Fin 4, a.val % 2 ≠ b.val % 2 → FEP.phase a b = b.val",
    )?;
    Ok(Plan {
        schema: "prooflab.fep-pilot.v1",
        revision: revision.into(),
        source,
        imported,
        associativity,
        definition: DEFINITION,
        evidence: [a, b],
        obligations: [same, different],
    })
}

fn report(
    command: &str,
    plan: &Plan,
    attempts: Vec<AttemptReport>,
    receipt: Option<String>,
) -> CliReport {
    CliReport {
        command: command.into(),
        ok: attempts.len() == 2 && attempts.iter().all(|a| a.verdict == "accepted"),
        fep: Some(FepReport {
            observation: plan.imported.status,
            associativity: plan.associativity.status,
            attempts,
            receipt_sha256: receipt,
        }),
        ..CliReport::default()
    }
}

fn attempt(result: CliReport) -> Result<AttemptReport, String> {
    result
        .verification
        .ok_or_else(|| "missing isolation report".into())
}

pub(crate) fn pilot(args: &PilotArgs) -> Result<CliReport, String> {
    let input = read_bounded(&args.input, 16_384)?;
    let plan = prepare(
        serde_json::from_slice(&input).map_err(err_string)?,
        &args.revision,
    )?;
    let bytes = serde_json::to_vec_pretty(&plan).map_err(err_string)?;
    fs::create_dir(&args.store).map_err(err_string)?;
    persist(&args.store.join("plan.json"), &bytes)?;
    let mut attempts = Vec::new();
    for law in &plan.obligations {
        let destination = Destination {
            store: args.store.clone(),
            attempt: law.theorem.clone(),
        };
        let result = run("verify-obligation", &destination, None, |record| {
            record.input = Some(law.clone());
            record.execute(None)
        })?;
        let ok = result.ok;
        attempts.push(attempt(result)?);
        if !ok {
            return Ok(report("fep-pilot", &plan, attempts, None));
        }
    }
    let receipt = Receipt {
        plan_sha256: hex32(&sha256_bytes(&bytes)),
        same: attempts[0].receipt_sha256.clone(),
        different: attempts[1].receipt_sha256.clone(),
    };
    let bytes = serde_json::to_vec(&receipt).map_err(err_string)?;
    persist(&args.store.join("receipt.json"), &bytes)?;
    Ok(report(
        "fep-pilot",
        &plan,
        attempts,
        Some(hex32(&sha256_bytes(&bytes))),
    ))
}

fn load_plan(store: &Path, expected: &str) -> Result<(Plan, Receipt), String> {
    let bytes = read_bounded(&store.join("receipt.json"), 4096)?;
    if hex32(&sha256_bytes(&bytes)) != expected {
        return Err("FEP receipt mismatch".into());
    }
    let receipt: Receipt = serde_json::from_slice(&bytes).map_err(err_string)?;
    let bytes = read_bounded(&store.join("plan.json"), 256 * 1024)?;
    if hex32(&sha256_bytes(&bytes)) != receipt.plan_sha256 {
        return Err("FEP plan mismatch".into());
    }
    // Never use a deserialized claim, theorem source, verdict or table as authority.
    let data: serde_json::Value = serde_json::from_slice(&bytes).map_err(err_string)?;
    let source = serde_json::from_value(data["source"].clone()).map_err(err_string)?;
    let witness =
        serde_json::from_value(data["associativity"]["report"].clone()).map_err(err_string)?;
    check_refutation(&witness).map_err(err_string)?;
    let revision = data["revision"].as_str().ok_or("missing FEP revision")?;
    let plan = prepare(source, revision)?;
    if serde_json::to_vec_pretty(&plan).map_err(err_string)? != bytes {
        return Err("FEP plan does not reproduce".into());
    }
    Ok((plan, receipt))
}

pub(crate) fn replay_pilot(args: &ReplayFepArgs) -> Result<CliReport, String> {
    let (plan, receipt) = load_plan(&args.store, &args.receipt)?;
    let mut jobs = Vec::new();
    attempt_dir(&args.store, &args.attempt)?;
    // Reopen both sealed originals before launching either kernel.
    for (law, digest) in plan
        .obligations
        .iter()
        .zip([receipt.same, receipt.different])
    {
        let id = format!("{}-{}", args.attempt, law.theorem);
        if attempt_dir(&args.store, &id)?
            .try_exists()
            .map_err(err_string)?
        {
            return Err("FEP replay attempt already exists".into());
        }
        let job = ReplayArgs {
            destination: Destination {
                store: args.store.clone(),
                attempt: id,
            },
            from: law.theorem.clone(),
            receipt: digest,
        };
        let old = reopen(&job).map_err(|(_, message)| message)?;
        if old.input.as_ref() != Some(law) {
            return Err("FEP original is bound to another obligation".into());
        }
        jobs.push(job);
    }
    let mut attempts = Vec::new();
    for job in &jobs {
        let result = super::replay(job)?;
        let ok = result.ok;
        attempts.push(attempt(result)?);
        if !ok {
            break;
        }
    }
    Ok(report("replay-fep", &plan, attempts, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_two_exact_self_contained_controls_are_admitted() {
        let body = declaration("fepSame").unwrap();
        let source = format!("{DEFINITION}\n{body}");
        assert_eq!(approved_body("fepSame", &source), Some(body));
        assert!(approved_body("fepDifferent", &source).is_none());
        assert!(approved_body("fepSame", SAME).is_none());
        assert!(approved_body("fepSame", &source.replace("(a.val + step) % 4", "0")).is_none());
        assert!(approved_body("fepSame", &source.replace("decide", "sorry")).is_none());
    }
}
