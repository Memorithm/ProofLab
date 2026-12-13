//! Public synthetic controls. No kernel result is supplied by the preparer.

use std::{fs, path::Path};

use prooflab_core::{
    Claim, ClaimBody, ConjectureCandidate, EvidenceClaim, EvidenceStrength, FormalStatement,
    FormalizationAuthority, FormalizationMeta, Observation, PromotionAuthority, PromotionMeta,
    ProofObligation,
};

pub fn write_bundle(
    dir: &Path,
    statement: &str,
    tactic: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir(dir)?;
    let claim = Claim::new(ClaimBody {
        statement: statement.into(),
        assumptions: vec!["n : Nat".into()],
        parents: vec![],
    });
    let observation = Observation::stub("stub://pl-3.1/cli", b"public synthetic control");
    let evidence =
        EvidenceClaim::from_observations(claim.id, &[&observation], EvidenceStrength::Suggestive)?;
    let conjecture = ConjectureCandidate::from_evidence(
        claim.id,
        &[&evidence],
        statement,
        claim.body.assumptions.clone(),
        PromotionMeta::new(
            PromotionAuthority::Agent,
            "pl31-example",
            "test the prepared control",
        )?,
    )?;
    let source = format!(
        "import Mathlib.Data.Nat.Basic\ntheorem demo (n : Nat) : {statement} := by\n  {tactic}\n"
    );
    let formal = FormalStatement::lean4(
        claim.id,
        source.as_bytes(),
        vec!["Mathlib.Data.Nat.Basic".into()],
    );
    let obligation = ProofObligation::from_conjecture(
        &conjecture,
        &formal,
        FormalizationMeta::new(
            FormalizationAuthority::Agent,
            "pl31-example",
            "bind the exact control source",
        )?,
    )?;
    fs::write(dir.join("Proof.lean"), source)?;
    for (name, bytes) in [
        ("claim", serde_json::to_vec_pretty(&claim)?),
        ("observation", serde_json::to_vec_pretty(&observation)?),
        ("evidence", serde_json::to_vec_pretty(&evidence)?),
        ("conjecture", serde_json::to_vec_pretty(&conjecture)?),
        ("formal", serde_json::to_vec_pretty(&formal)?),
        ("obligation", serde_json::to_vec_pretty(&obligation)?),
    ] {
        fs::write(dir.join(format!("{name}.json")), bytes)?;
    }
    Ok(())
}
