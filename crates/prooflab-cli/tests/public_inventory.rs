//! PL-3.2. Keep the public inventory tied to the same controls as the CLI.
//! Never read a development or evaluation split here.

use std::collections::{BTreeMap, BTreeSet};

use prooflab_lean::{
    CONTROLLED_FALSE_CONJECTURES, ExpectedOutcome, KNOWN_THEOREM_CORPUS,
    run_controlled_false_conjecture_battery,
};
use serde_json::{Value, json};

const INVENTORY: &str = include_str!("../../../experiments/PL-3.2/public-controls.json");

#[test]
fn every_public_reference_matches_its_source_and_group() {
    let inventory: Value = serde_json::from_str(INVENTORY).unwrap();
    assert_eq!(inventory["schema"], "prooflab-public-controls-v1");
    assert_eq!(inventory["split"], "public-ci");
    assert_eq!(inventory["family"], "arithmetic.nat");

    let mut rows = BTreeMap::new();
    let mut groups = BTreeMap::new();
    for row in inventory["controls"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let group = row["group"].as_str().unwrap();
        assert!(!group.trim().is_empty());
        assert!(rows.insert(id, row).is_none(), "duplicate control {id}");
        groups.insert(id, group);
    }

    let mut claims = BTreeMap::new();
    for entry in KNOWN_THEOREM_CORPUS {
        let row = rows.remove(entry.id).unwrap();
        claims.insert(entry.id, entry.claim().id.0);
        let expected = match entry.expected {
            ExpectedOutcome::Accept => "accept",
            ExpectedOutcome::Reject => "reject",
        };
        assert_eq!(
            *row,
            json!({
                "id": entry.id, "group": groups[entry.id],
                "statement": entry.statement, "assumptions": entry.assumptions,
                "lean": {
                    "file": entry.relative_path, "declaration": entry.theorem_name,
                    "expected": expected,
                },
            })
        );
    }

    let reports = run_controlled_false_conjecture_battery().unwrap();
    assert_eq!(reports.len(), CONTROLLED_FALSE_CONJECTURES.len());
    for (entry, report) in CONTROLLED_FALSE_CONJECTURES.iter().zip(reports) {
        assert_eq!(report.entry_id, entry.id);
        assert!(report.falsified && report.proof_search_blocked);
        let row = rows.remove(entry.id).unwrap();
        claims.insert(entry.id, entry.claim().id.0);
        assert_eq!(
            *row,
            json!({
                "id": entry.id, "group": groups[entry.id],
                "statement": entry.statement, "assumptions": entry.assumptions,
                "witness": {
                    "n": report.witness_n, "left": report.left_value, "right": report.right_value,
                },
            })
        );
    }
    assert!(rows.is_empty(), "unexpected controls: {rows:?}");

    assert_eq!(
        claims["nat-false-decide-reject"],
        claims["closed-two-plus-two-eq-five"]
    );
    assert_eq!(claims.values().collect::<BTreeSet<_>>().len(), 9);

    // These are curated split constraints, not an equivalence prover.
    for (first, second) in [
        ("nat-false-decide-reject", "closed-two-plus-two-eq-five"),
        ("universal-n-plus-one-eq-n", "universal-succ-n-eq-n"),
        ("universal-n-eq-zero", "universal-n-mul-zero-eq-n"),
    ] {
        assert_eq!(groups[first], groups[second]);
    }
    assert_eq!(groups.len(), 10);
    assert_eq!(groups.values().collect::<BTreeSet<_>>().len(), 7);
}
