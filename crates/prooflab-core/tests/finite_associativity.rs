use prooflab_core::FalsifyError;
use prooflab_core::finite_associativity::{Operation, Outcome, Report, Witness};

fn fep() -> Operation {
    Operation::new(4, vec![0, 1, 0, 3, 0, 1, 2, 1, 2, 1, 2, 3, 0, 3, 2, 3]).unwrap()
}

#[test]
fn public_control_and_first_discovery_are_independently_checked() {
    let op = fep();
    let reference = Witness {
        triple: [3, 0, 1],
        left: 1,
        right: 3,
    };
    op.verify(op.claim().id, reference).unwrap();
    let report = op.search(64);
    assert_eq!(report.checked, 7);
    let first = Witness {
        triple: [0, 1, 2],
        left: 2,
        right: 0,
    };
    assert_eq!(report.outcome, Outcome::Counterexample(first));
    op.verify(op.claim().id, first).unwrap();
    let reopened: Report = serde_json::from_slice(&serde_json::to_vec(&report).unwrap()).unwrap();
    assert_eq!(
        op.allow_proof_search(&reopened, 64),
        Err(FalsifyError::ProofSearchBlocked)
    );
    // A valid but later counterexample cannot replace the first one in a run.
    assert!(
        op.replay(
            &Report {
                outcome: Outcome::Counterexample(reference),
                ..report
            },
            64
        )
        .is_err()
    );
}

#[test]
fn refuses_non_closed_operations_wrong_claims_and_corrupted_witnesses() {
    for (order, cells) in [
        (0, vec![]),
        (257, vec![]),
        (2, vec![0; 3]),
        (2, vec![0, 1, 1, 2]),
    ] {
        assert!(Operation::new(order, cells).is_err());
    }
    let op = fep();
    let w = Witness {
        triple: [3, 0, 1],
        left: 1,
        right: 3,
    };
    for bad in [
        Witness {
            triple: [4, 0, 1],
            ..w
        },
        Witness {
            triple: [3, 0, 3],
            ..w
        },
        Witness { right: 0, ..w },
        Witness {
            left: 3,
            right: 1,
            ..w
        },
    ] {
        assert!(op.verify(op.claim().id, bad).is_err());
    }
    let other = Operation::new(4, vec![0; 16]).unwrap();
    assert!(other.verify(op.claim().id, w).is_err());
    assert!(other.replay(&op.search(64), 64).is_err());
}

#[test]
fn stop_before_first_witness_does_not_decide_the_claim() {
    let op = fep();
    for budget in [0, 1, 6] {
        let report = op.search(budget);
        assert_eq!(report.checked, budget);
        assert_eq!(op.replay(&report, budget).unwrap(), Outcome::Inconclusive);
    }
    assert!(matches!(op.search(7).outcome, Outcome::Counterexample(_)));
    let singleton = Operation::new(1, vec![0]).unwrap();
    let report = singleton.search(u32::MAX);
    assert_eq!(report.checked, 1);
    assert_eq!(
        singleton.replay(&report, u32::MAX).unwrap(),
        Outcome::Exhausted
    );
    let large = Operation::new(256, vec![255; 65_536]).unwrap();
    assert_eq!(
        large.replay(&large.search(256), 256).unwrap(),
        Outcome::Inconclusive
    );
}

#[test]
fn forged_coverage_and_table_substitutions_cannot_clear_the_gate() {
    let op = fep();
    let report = op.search(64);
    for mut bad in [report.clone(), op.search(6)] {
        bad.checked = 64;
        bad.outcome = Outcome::Exhausted;
        assert!(op.allow_proof_search(&bad, 64).is_err());
    }
    assert!(op.replay(&report, 65).is_err());
    let mut bad = report.clone();
    bad.cells[15] = 0; // Even an unused entry is part of the hypothesis.
    assert!(op.replay(&bad, 64).is_err());
    let mut bad = report.clone();
    bad.checked = 6;
    assert!(op.replay(&bad, 64).is_err());
    let mut bad = report;
    bad.schema.push('2');
    assert!(op.replay(&bad, 64).is_err());
}

#[test]
fn every_binary_table_on_two_elements_replays_at_every_budget() {
    let mut associative = 0;
    for mask in 0_u8..16 {
        let op = Operation::new(2, (0..4).map(|i| (mask >> i) & 1).collect()).unwrap();
        for budget in 0..=9 {
            let report = op.search(budget);
            assert_eq!(op.replay(&report, budget).unwrap(), report.outcome);
        }
        if op.search(8).outcome == Outcome::Exhausted {
            associative += 1;
        }
    }
    assert_eq!(associative, 8);
}
