//! PL-1.2 assumption-minimization integration gate.
//!
//! Runs only under the pinned Lean CI environment (`--ignored`). Measures
//! automatic assumption removal followed by kernel re-verification for known
//! proved controls. Does not claim mathematical novelty or assumption necessity.

use std::path::PathBuf;

use prooflab_core::{EnvironmentLock, ReproMeta, VerificationJob};
use prooflab_lean::{
    ExpectedRemovalOutcome, LeanKernel, MinimizationError, MinimizationPrepared,
    ProcessTermination, RemovalOutcome, VerificationError, VerificationOutcome,
    prepare_minimization_corpus,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn repro_meta() -> ReproMeta {
    let mut repro = ReproMeta::bootstrap("pl-1.2-assumption-minimization");
    repro.prooflab_revision =
        std::env::var("PROOFLAB_TEST_REVISION").unwrap_or_else(|_| "local-integration-test".into());
    repro
}

fn assert_verified(outcome: &VerificationOutcome, job: &VerificationJob) {
    assert_eq!(outcome.result.termination, ProcessTermination::Exited);
    assert_eq!(outcome.result.exit_code, Some(0));
    assert!(outcome.result.accepted);
    assert!(outcome.theorem_audit.is_some());
    let proof = outcome.proof.as_ref().expect("expected an audited proof");
    assert!(proof.check_id());
    assert_eq!(proof.body.formal_statement_id, job.formal_statement_id);
    assert_eq!(proof.body.proof_source_digest, job.proof_source_digest);
    assert_eq!(proof.body.repro, job.repro);
}

fn assert_unproved_original_stops_trials(
    kernel: &LeanKernel,
    observed: &EnvironmentLock,
    entries: &[MinimizationPrepared],
) {
    let failed = entries
        .iter()
        .flat_map(|entry| &entry.trials)
        .find(|trial| trial.expected == ExpectedRemovalOutcome::KernelRejects)
        .expect("missing rejection control");
    let mut invalid = MinimizationPrepared {
        entry_id: "unproved-original",
        full_claim: failed.claim.clone(),
        full_formal_statement: failed.formal_statement.clone(),
        full_job: failed.job.clone(),
        full_source_path: failed.source_path.clone(),
        full_source_bytes: failed.source_bytes.clone(),
        trials: entries[0].trials.clone(),
    };
    // If the runner reaches a removal, the missing source produces an I/O
    // error instead of the expected failure of the original statement.
    invalid.trials[0].source_path = PathBuf::new();
    assert!(matches!(
        invalid.verify(kernel, Some(observed)),
        Err(MinimizationError::Verification(
            VerificationError::InconclusiveControl(_)
        ))
    ));
}

#[test]
#[ignore = "requires the pinned Lean/mathlib environment"]
fn assumption_minimization_matches_accept_and_reject_controls() {
    let repro = repro_meta();
    let observed = EnvironmentLock::from_repro(&repro).expect("lock from repro");
    let prepared = prepare_minimization_corpus(repo_root(), &repro).expect("prepare");
    assert!(
        prepared.len() >= 2,
        "expected the minimal PL-1.2 minimization corpus, got {}",
        prepared.len()
    );

    let kernel = LeanKernel::default();
    assert_unproved_original_stops_trials(&kernel, &observed, &prepared);
    let mut removable = 0usize;
    let mut rejected = 0usize;

    for entry in &prepared {
        let (outcomes, report) = entry
            .verify(&kernel, Some(&observed))
            .unwrap_or_else(|error| {
                panic!(
                    "minimization entry {} failed closed: {error}",
                    entry.entry_id
                )
            });

        assert!(
            report.full_accepted && report.full_produced_proof,
            "full statement {} must be proved before minimization trials",
            report.entry_id
        );

        assert_eq!(outcomes.len(), entry.trials.len() + 1);
        assert_eq!(report.trials.len(), entry.trials.len());
        assert_verified(&outcomes[0], &entry.full_job);
        for ((trial, prepared_trial), outcome) in
            report.trials.iter().zip(&entry.trials).zip(&outcomes[1..])
        {
            assert_eq!(trial.entry_id, entry.entry_id);
            assert_eq!(trial.remove_index, prepared_trial.remove_index);
            assert_eq!(trial.expected, prepared_trial.expected);
            assert_eq!(trial.produced_proof, outcome.proof.is_some());
            assert!(
                !trial.necessity_claimed,
                "trial on {} must never claim necessity",
                trial.removed_assumption
            );
            assert!(
                trial.matches_expectation,
                "trial removing {} on {} violated expectation {:?}: got {:?}",
                trial.removed_assumption, trial.entry_id, trial.expected, trial.outcome
            );
            match trial.outcome {
                RemovalOutcome::Removable => {
                    removable += 1;
                    assert_eq!(trial.expected, ExpectedRemovalOutcome::KernelAccepts);
                    assert!(trial.produced_proof);
                    assert_verified(outcome, &prepared_trial.job);
                }
                RemovalOutcome::RemovalRejected => {
                    rejected += 1;
                    assert_eq!(trial.expected, ExpectedRemovalOutcome::KernelRejects);
                    assert!(!trial.produced_proof);
                    assert_eq!(outcome.result.termination, ProcessTermination::Exited);
                    assert_eq!(outcome.result.exit_code, Some(1));
                    assert!(!outcome.result.accepted);
                    assert!(outcome.theorem_audit.is_none());
                    assert!(outcome.proof.is_none());
                }
            }
        }
    }

    println!("minimization: {removable} removable, {rejected} expected rejection without proof");
    assert!(
        removable >= 1,
        "need at least one Removable control, got {removable}"
    );
    assert!(
        rejected >= 1,
        "need at least one RemovalRejected control, got {rejected}"
    );
}
