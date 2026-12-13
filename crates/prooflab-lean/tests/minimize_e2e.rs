//! PL-1.2 assumption-minimization integration gate.
//!
//! Runs only under the pinned Lean CI environment (`--ignored`). Measures
//! automatic assumption removal followed by kernel re-verification for known
//! proved controls. Does not claim mathematical novelty or assumption necessity.

use std::path::PathBuf;

use prooflab_core::{EnvironmentLock, ReproMeta, VerificationJob};
use prooflab_lean::{
    ExpectedRemovalOutcome, LeanKernel, ProcessTermination, RemovalOutcome, VerificationOutcome,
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
