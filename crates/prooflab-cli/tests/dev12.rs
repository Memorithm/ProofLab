//! Public development matrix. Never use a reserved evaluation set here.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use prooflab_core::{CounterexampleWitness, FalsificationRecord, sha256_bytes};
use serde::Serialize;
use serde_json::{Value, json};

const QUESTIONS: &[u8] = include_bytes!("../../../experiments/PL-3.4/dev12.json");
const SHA: &str = "1f217a70a9c5436e38dc6b3fbcc615571ee8387085b747943665e24e9d3ba114";
const ORDERS: [&str; 4] = ["rfl-first", "comm-first", "structural", "compose"];

fn digest(bytes: &[u8]) -> String {
    let mut hex = String::new();
    for byte in sha256_bytes(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

fn questions() -> Vec<Value> {
    assert_eq!(digest(QUESTIONS), SHA);
    let rows: Vec<Value> = serde_json::from_slice(QUESTIONS).unwrap();
    assert_eq!(rows.len(), 12);
    rows
}

fn rotation(index: usize) -> [&'static str; 4] {
    let mut orders = ORDERS;
    orders.rotate_left(index % ORDERS.len());
    orders
}

#[test]
fn distinct_questions_and_balanced_positions() {
    let mut seen = BTreeSet::new();
    let mut positions = BTreeMap::new();
    let controls = include_str!("../../../experiments/PL-3.4/questions.json");
    let public: Value = serde_json::from_str(controls).unwrap();
    for q in public
        .as_object()
        .unwrap()
        .values()
        .chain(questions().iter())
    {
        assert_eq!(q.as_object().unwrap().len(), 2);
        let mut sides = [q["left"].to_string(), q["right"].to_string()];
        sides.sort();
        assert_ne!(sides[0], sides[1]);
        assert!(seen.insert(sides));
    }
    for i in 0..12 {
        for (slot, order) in rotation(i).into_iter().enumerate() {
            *positions.entry((order, slot)).or_insert(0) += 1;
        }
    }
    assert_eq!(positions.len(), 16);
    assert!(positions.values().all(|n| *n == 3));
}

#[derive(Default, Serialize)]
struct Score {
    accepted: BTreeSet<usize>,
    falsified: BTreeSet<usize>,
    exhausted: BTreeSet<usize>,
    timeouts: BTreeSet<usize>,
    incidents: BTreeSet<usize>,
    calls: usize,
    missing_costs: usize,
    rejected: usize,
    cpu_usec: u64,
    peak_bytes: u64,
    wall_ms: u64,
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn audit_trial(dir: &Path, plan: &Value, i: usize, trial: &Value, score: &mut Score) {
    let attempt = format!("try-{}", i + 1);
    let record = &trial["record"];
    assert_eq!(record["attempt"], attempt);
    assert_eq!(trial["script"], plan["queue"][i]);
    let path = dir.join("attempts").join(attempt).join("record.json");
    let bytes = fs::read(path).unwrap();
    assert_eq!(record["receipt_sha256"], digest(&bytes));
    let saved: Value = serde_json::from_slice(&bytes).unwrap();
    for key in ["attempt", "verdict", "cpu_usec", "memory_peak_bytes"] {
        assert_eq!(saved[key], record[key]);
    }
    assert_eq!(saved["input"]["claim"], plan["claim"]);
    assert_eq!(saved["input"]["revision"], plan["revision"]);
    assert_eq!(saved["allowed_axioms"], json!([]));
    let accepted = record["verdict"] == "accepted";
    assert_eq!(record["proof_id_hex"].is_string(), accepted);
    assert_eq!(!saved["proof_id"].is_null(), accepted);
    if accepted {
        assert_eq!(saved["observed_axioms"], json!([]));
    }
    score.calls += 1;
    score.rejected += usize::from(record["verdict"] == "rejected");
    let cpu = record["cpu_usec"].as_u64();
    let peak = record["memory_peak_bytes"].as_u64();
    if let (Some(cpu), Some(peak)) = (cpu, peak)
        && cpu > 0
        && peak > 0
    {
        score.cpu_usec += cpu;
        score.peak_bytes = score.peak_bytes.max(peak);
    } else {
        eprintln!("DEV12 incomplete measurement {record}");
        score.missing_costs += 1;
    }
    score.wall_ms += trial["wall_ms"].as_u64().unwrap();
}

fn audit_outcome(id: usize, plan: &Value, result: &Value, score: &mut Score) {
    let attempts = result["attempts"].as_array().unwrap();
    let verdict = result["verdict"].as_str().unwrap();
    assert_eq!(result["remaining"], 3 - attempts.len());
    if id.is_multiple_of(3) {
        assert_eq!(verdict, "falsified");
        assert!(attempts.is_empty());
        let pair = result["falsification"].clone();
        let (record, witness): (FalsificationRecord, CounterexampleWitness) =
            serde_json::from_value(pair).unwrap();
        witness.validate().unwrap();
        assert!(record.check_id());
        assert_eq!(json!(record.claim_id), plan["claim"]["id"]);
        assert_eq!(record.witness_id, witness.id);
        assert_eq!(result["falsification"][1]["n"], (id / 3 - 1) % 2);
        assert!(score.falsified.insert(id));
        return;
    }
    assert_eq!(result["probes"].as_array().unwrap().len(), 8);
    assert!(result["falsification"].is_null());
    let (last, prefix) = attempts.split_last().unwrap();
    for prior in prefix {
        assert_eq!(prior["record"]["verdict"], "rejected");
    }
    let status = last["record"]["verdict"].as_str().unwrap();
    assert!(match (verdict, status) {
        ("accepted", "accepted") => score.accepted.insert(id),
        ("exhausted", "rejected") if attempts.len() == 3 => score.exhausted.insert(id),
        ("timeout", "timeout") => score.timeouts.insert(id),
        ("incident", _) => score.incidents.insert(id),
        _ => false,
    });
}

fn run(root: &Path, revision: &str, id: usize, order: &str, q: &Value, score: &mut Score) {
    let input = root.join(format!("q{id}.json"));
    let dir = root.join(format!("q{id}-{order}"));
    // Cargo starts integration tests in the package, Lean needs the Lake root.
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(env!("CARGO_BIN_EXE_prooflab"))
        .current_dir(workspace)
        .args(["search-nat", "--input"])
        .arg(&input)
        .arg("--store")
        .arg(&dir)
        .args(["--order", order, "--max-attempts", "3"])
        .args(["--revision", revision])
        .output()
        .unwrap();
    fs::write(dir.with_extension("stdout"), &output.stdout).unwrap();
    fs::write(dir.with_extension("stderr"), &output.stderr).unwrap();
    let plan = read(&dir.join("plan.json"));
    assert_eq!(plan["revision"], revision);
    assert_eq!(plan["question"], *q);
    assert_eq!(plan["order"], order);
    assert_eq!(plan["max_attempts"], 3);
    assert_eq!(plan["probe_count"], 8);
    assert_eq!(plan["timeout_ms"], 30_000);
    assert_eq!(plan["imports"], json!([]));
    assert_eq!(plan["allowed_axioms"], json!([]));
    assert_eq!(plan["input_sha256"], digest(&fs::read(input).unwrap()));
    let result = read(&dir.join("result.json"));
    let cli: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(cli["search"], result);
    assert_eq!(cli["ok"], output.status.success());
    let success = result["verdict"] == "accepted" || result["verdict"] == "falsified";
    assert_eq!(cli["ok"], success);
    let trials = result["attempts"].as_array().unwrap();
    assert!(trials.len() <= 3);
    for (i, trial) in trials.iter().enumerate() {
        audit_trial(&dir, &plan, i, trial, score);
    }
    audit_outcome(id, &plan, &result, score);
    println!("DEV12 q{id} {order} {} {}", result["verdict"], trials.len());
}

#[test]
#[ignore = "requires the pinned isolated Lean environment"]
fn paired_searches() {
    let revision = std::env::var("PROOFLAB_TEST_REVISION").unwrap();
    let root = PathBuf::from(std::env::var_os("PROOFLAB_LOG_DIR").unwrap()).join("dev12");
    fs::create_dir(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let mut scores = BTreeMap::<&str, Score>::new();
    for (i, question) in questions().iter().enumerate() {
        let id = i + 1;
        let path = root.join(format!("q{id}.json"));
        fs::write(path, serde_json::to_vec(question).unwrap()).unwrap();
        for order in rotation(i) {
            let score = scores.entry(order).or_default();
            run(&root, &revision, id, order, question, score);
        }
    }
    let baseline = &scores["rfl-first"].accepted;
    let mut rows = Vec::new();
    for (order, score) in &scores {
        let row = json!({
            "order": order, "score": score,
            "gains": &score.accepted - baseline, "losses": baseline - &score.accepted
        });
        println!("DEV12_SUMMARY {row}");
        rows.push(row);
    }
    let report = json!({"revision": revision, "dev12_sha256": SHA, "rows": rows});
    let path = root.join("report.json");
    fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    for score in scores.values() {
        assert_eq!(score.missing_costs, 0);
        assert!(score.incidents.is_empty());
    }
}
