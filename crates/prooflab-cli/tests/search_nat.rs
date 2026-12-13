//! Exercise the public search boundary without having to install Lean.
use std::fs;
use std::process::Command;

use serde_json::{Value, json};

#[test]
fn no_script_injection_no_overwrite_and_no_unisolated_fallback() {
    let dir = std::env::temp_dir().join(format!("pl34-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let input = dir.join("input.json");
    let store = dir.join("search");
    let command = |budget: &str| {
        Command::new(env!("CARGO_BIN_EXE_prooflab"))
            .args(["search-nat", "--input"])
            .arg(&input)
            .arg("--store")
            .arg(&store)
            .args(["--revision", &"a".repeat(40), "--max-attempts", budget])
            .env_remove("PROOFLAB_CGROUP_ROOT")
            .output()
            .unwrap()
    };
    let mut question = json!({"left":{"Atom":"Var"},"right":{"Atom":"Var"},"proof":"rfl"});
    fs::write(&input, question.to_string()).unwrap();
    assert_eq!(command("1").status.code(), Some(2));
    question.as_object_mut().unwrap().remove("proof");
    fs::write(&input, question.to_string()).unwrap();
    for invalid in ["0", "4"] {
        assert_eq!(command(invalid).status.code(), Some(2));
    }
    assert!(!store.exists());
    let result = command("3");
    assert_eq!(result.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    let search = &report["search"];
    assert_eq!(search["verdict"], "incident");
    assert_eq!(search["remaining"], 2);
    assert_eq!(
        search["attempts"][0]["record"]["verdict"],
        "isolation_unavailable"
    );
    let saved = fs::read(store.join("result.json")).unwrap();
    assert_eq!(command("3").status.code(), Some(2));
    assert_eq!(fs::read(store.join("result.json")).unwrap(), saved);
    assert!(!store.join("artifacts").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn overflow_is_inconclusive_and_stops_before_lean() {
    let dir = std::env::temp_dir().join(format!("pl34-overflow-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let input = dir.join("overflow.json");
    let problem = json!({"left":{"Succ":{"Const":u64::MAX}},"right":{"Atom":"Var"}});
    fs::write(&input, problem.to_string()).unwrap();
    let store = dir.join("out");
    let result = Command::new(env!("CARGO_BIN_EXE_prooflab"))
        .args(["search-nat", "--input"])
        .arg(&input)
        .arg("--store")
        .arg(&store)
        .args(["--revision", &"a".repeat(40)])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["search"]["verdict"], "overflow");
    assert!(report["search"]["falsification"].is_null());
    assert!(!store.join("attempts").exists());
    fs::remove_dir_all(dir).unwrap();
}
