//! Revision-pinned public FEP control. Import is always observational.
//! The verifier does not execute the upstream Python protocol.

pub mod graphs;

use serde::{Deserialize, Serialize};

use crate::finite_associativity::{Operation, Outcome, Report};
use crate::{Claim, ClaimStatus, FalsifyError, Observation, ObservationKind, sha256_bytes};

/// Exact producer output and provenance. The digest is pinned outside the input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub producer: String,
    pub revision: String,
    pub protocol: String,
    pub protocol_sha256: String,
    pub path: String,
    pub sha256: String,
    pub payload: String,
}

const OUTPUT: [u8; 32] = [
    53, 79, 124, 84, 72, 208, 106, 88, 79, 178, 74, 26, 50, 46, 97, 203, 9, 113, 40, 146, 89, 78,
    226, 109, 250, 154, 51, 112, 205, 10, 218, 45,
];

/// Only this adapter constructs the accepted observation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Import {
    pub observation: Observation,
    pub status: ClaimStatus,
}

/// Check the upstream identity and the exact UTF-8 bytes including the final LF.
///
/// # Errors
/// Returns an error for any unreviewed source, protocol or changed output.
pub fn ingest(source: &Source) -> Result<Import, &'static str> {
    if source.producer != "Memorithm/FEP"
        || source.revision != "8efbc645ee68f966b5ee664ec201dcb4c2278b07"
        || source.protocol != "verification/FEP_6.0_antiassociativite_K4.py"
        || source.protocol_sha256
            != "55d2bb97fff9d8fc08ff8345e7866e2ad5ac8d4d49a2df2331855e5662e95349"
        || source.path != "results/FEP_6.0_antiassociativite_K4.txt"
    {
        return Err("unrecognized FEP producer, revision, protocol or path");
    }
    let bytes = source.payload.as_bytes();
    if source.sha256 != "354f7c5448d06a584fb24a1a322e61cb09712892594ee26dfa9a3370cd0ada2d"
        || sha256_bytes(bytes) != OUTPUT
    {
        return Err("FEP payload digest mismatch");
    }
    let label = format!(
        "https://github.com/{}/blob/{}/{}#protocol={}&sha256={}",
        source.producer, source.revision, source.path, source.protocol, source.protocol_sha256
    );
    Ok(Import {
        observation: Observation::new(ObservationKind::SymbolicExperiment, label, bytes, vec![]),
        status: ClaimStatus::Observed,
    })
}

/// Rebuild the table from cyclic displacement, never from a witness or the report.
fn operation() -> Result<Operation, FalsifyError> {
    let mut cells = Vec::with_capacity(16);
    for a in 0_u8..4 {
        for b in 0_u8..4 {
            let step = match (b + 4 - a) % 4 {
                1 => 1,
                3 => 3, // -1 modulo 4
                _ => 0,
            };
            cells.push((a + step) % 4);
        }
    }
    Operation::new(4, cells)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refutation {
    pub claim: Claim,
    pub report: Report,
    pub status: ClaimStatus,
}

/// Check the search veto for the associativity claim before any proof work.
///
/// # Errors
/// Rejects invalid reports, inconclusive runs and absence of a witness.
pub fn check_refutation(report: &Report) -> Result<(), FalsifyError> {
    let op = operation()?;
    match op.allow_proof_search(report, 64) {
        Err(FalsifyError::ProofSearchBlocked) => {
            let Outcome::Counterexample(witness) = report.outcome else {
                return Err(FalsifyError::WitnessDoesNotFalsify);
            };
            op.verify(report.claim_id, witness)
        }
        Ok(()) => Err(FalsifyError::WitnessDoesNotFalsify),
        Err(error) => Err(error),
    }
}

/// Search the full domain with early exit. Only the two distinct parity
/// propositions may subsequently be submitted to Lean.
///
/// # Errors
/// Propagates an invalid table or a failed independent replay.
pub fn refute_associativity() -> Result<Refutation, FalsifyError> {
    let op = operation()?;
    let report = op.search(64);
    check_refutation(&report)?;
    Ok(Refutation {
        claim: op.claim().clone(),
        report,
        status: ClaimStatus::Falsified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finite_associativity::Witness;

    fn source() -> Source {
        serde_json::from_str(include_str!(
            "../../../experiments/PL-3.5/fep/observation.json"
        ))
        .unwrap()
    }

    #[test]
    fn rejects_every_substitution_and_never_promotes_the_observation() {
        let original = source();
        let admitted = ingest(&original).unwrap();
        assert_eq!(admitted.status, ClaimStatus::Observed);
        assert!(admitted.observation.check_id());
        let mut data = serde_json::to_value(&original).unwrap();
        for key in [
            "producer",
            "revision",
            "protocol",
            "protocol_sha256",
            "path",
            "sha256",
            "payload",
        ] {
            let mut changed = data.clone();
            changed[key] = "other".into();
            assert!(ingest(&serde_json::from_value(changed).unwrap()).is_err());
        }
        let mut changed = original;
        changed.payload.pop();
        assert!(ingest(&changed).is_err());
        data["status"] = "Proved".into();
        assert!(serde_json::from_value::<Source>(data).is_err());
    }

    #[test]
    fn cyclic_law_matches_the_independent_selector_and_both_witnesses() {
        let op = operation().unwrap();
        let result = refute_associativity().unwrap();
        assert_eq!(result.status, ClaimStatus::Falsified);
        let reference: Report = serde_json::from_str(include_str!(
            "../../../experiments/PL-3.3/fep-associativity.json"
        ))
        .unwrap();
        assert_eq!(result.report, reference);
        op.verify(
            result.claim.id,
            Witness {
                triple: [3, 0, 1],
                left: 1,
                right: 3,
            },
        )
        .unwrap();
        let mut bad = result.report.clone();
        bad.cells[0] = 3;
        assert!(check_refutation(&bad).is_err());
        let mut bad = result.report;
        bad.outcome = Outcome::Counterexample(Witness {
            triple: [0, 1, 1],
            left: 2,
            right: 0,
        });
        assert!(check_refutation(&bad).is_err());
    }
}
