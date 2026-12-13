//! Public PL-3.5 control. Each CLI call uses a separate process.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use prooflab_fs_store::FsProofStore;
use serde_json::Value;

const INPUT: &[u8] = include_bytes!("../../../experiments/PL-3.5/fep/observation.json");

fn command(kind: &str, store: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_prooflab"));
    cmd.current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args([kind, "--store"])
        .arg(store);
    cmd
}

fn start(store: &Path, file: &Path, revision: &str) -> Command {
    let mut cmd = command("fep-pilot", store);
    cmd.arg("--input").arg(file).args(["--revision", revision]);
    cmd
}

fn replay(store: &Path, receipt: &str, id: &str) -> Command {
    let mut cmd = command("replay-fep", store);
    cmd.args(["--receipt", receipt, "--attempt", id]);
    cmd
}

fn invoke(mut cmd: Command, code: i32) -> Value {
    let out = cmd.output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{cmd:?}: {} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if code == 2 {
        assert!(!out.stderr.is_empty());
        return Value::Null;
    }
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["ok"], code == 0);
    assert_eq!(report["fep"]["observation"], "Observed");
    assert_eq!(report["fep"]["associativity"], "Falsified");
    report["fep"].clone()
}

fn json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn substitution_stops_before_storage_and_missing_isolation_cannot_seal() {
    let tmp = std::env::temp_dir().join(format!("fep-negative-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let input = tmp.join("input.json");
    let store = tmp.join("store");
    let revision = "a".repeat(40);
    let mut bad: Value = serde_json::from_slice(INPUT).unwrap();
    bad["producer"] = "Memorithm/another".into();
    fs::write(&input, serde_json::to_vec(&bad).unwrap()).unwrap();
    invoke(start(&store, &input, &revision), 2);
    assert!(!store.exists());
    fs::write(&input, INPUT).unwrap();
    let mut cmd = start(&store, &input, &revision);
    cmd.env_remove("PROOFLAB_CGROUP_ROOT");
    let failed = invoke(cmd, 1);
    assert_eq!(failed["attempts"][0]["verdict"], "isolation_unavailable");
    assert!(failed["receipt_sha256"].is_null());
    assert!(store.join("plan.json").is_file());
    assert!(!store.join("receipt.json").exists());
    assert!(!store.join("artifacts").exists());
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[ignore = "requires pinned Lean and the delegated Linux sandbox"]
fn replay_closed_pilot_with_no_original_submission() {
    assert_eq!(
        std::env::var("PROOFLAB_RUN_ISOLATED_LEAN_E2E").as_deref(),
        Ok("1")
    );
    let root = PathBuf::from(std::env::var_os("PROOFLAB_LOG_DIR").unwrap());
    let store = root.join("fep");
    let revision = std::env::var("PROOFLAB_TEST_REVISION").unwrap();
    let input = root.join("fep-submission.json");
    fs::write(&input, INPUT).unwrap();
    let first = invoke(start(&store, &input, &revision), 0);
    fs::remove_file(input).unwrap();
    let digest = first["receipt_sha256"].as_str().unwrap();
    println!("FEP receipt {digest}");
    let plan = store.join("plan.json");
    let original = fs::read(&plan).unwrap();
    let data = json(&plan);
    assert_eq!(data["associativity"]["report"]["checked"], 7);
    assert_eq!(data["revision"], revision);
    let ids = FsProofStore::open(&store).unwrap().proof_ids();
    assert_eq!(ids.len(), 2);
    invoke(replay(&store, &"0".repeat(64), "wrong"), 2);
    let mut modified = data;
    modified["associativity"]["report"]["cells"][0] = 3.into();
    fs::write(&plan, serde_json::to_vec_pretty(&modified).unwrap()).unwrap();
    invoke(replay(&store, digest, "tampered"), 2);
    fs::write(&plan, &original).unwrap();
    assert_eq!(FsProofStore::open(&store).unwrap().proof_ids(), ids);
    let second = invoke(replay(&store, digest, "second"), 0);
    for (i, name) in ["fepSame", "fepDifferent"].into_iter().enumerate() {
        let a = &first["attempts"][i];
        let b = &second["attempts"][i];
        assert_eq!(a["attempt"], name);
        assert_eq!(a["verdict"], "accepted");
        assert_eq!(b["verdict"], "accepted");
        assert_ne!(a["receipt_sha256"], b["receipt_sha256"]);
        let receipt = json(&store.join(format!("attempts/second-{name}/record.json")));
        assert_eq!(receipt["parent_receipt"], a["receipt_sha256"]);
        assert_eq!(receipt["observed_axioms"], serde_json::json!([]));
        assert_eq!(receipt["input"]["formal"]["imports"], serde_json::json!([]));
        let source = receipt["input"]["source"].as_str().unwrap();
        assert!(source.starts_with(include_str!("../../../ProofLab/FEP/Phase.lean")));
        assert!(!source.contains("import ProofLab.FEP.Phase"));
        assert!(receipt["kernel"]["outcome"]["Accepted"].is_object());
        println!("{name}: accepted twice, empty axiom set");
    }
    invoke(replay(&store, digest, "second"), 2);
    assert_eq!(fs::read(plan).unwrap(), original);
}
