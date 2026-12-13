//! Exercise the documented CLI with Cargo's built binaries and public controls.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use prooflab_core::{
    BenchExportEntry, BenchExportManifest, BenchKind, BenchSourceLabel, ClaimStatus,
    EnvironmentLock, ProofObligation, ReproMeta,
};
use prooflab_lean::{CONTROLLED_FALSE_CONJECTURES, KNOWN_THEOREM_CORPUS, LeanKernel};
use serde::Serialize;
use serde_json::Value;

const CLI: &str = env!("CARGO_BIN_EXE_prooflab");
const IMPORTER: &str = env!("CARGO_BIN_EXE_prooflab-ingest-execution");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn stdout(command: &mut Command) -> Vec<u8> {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{command:?} failed ({})\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn example(dir: &Path, args: &[&str]) -> Value {
    let bytes = stdout(Command::new(CLI).current_dir(dir).args(args));
    let report: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(report["command"], args[0]);
    assert_eq!(report["ok"], true);
    report
}

fn workspace(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("prooflab-guide-{label}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

fn write_json(path: &Path, data: &impl Serialize) {
    fs::write(path, serde_json::to_vec(data).unwrap()).unwrap();
}

#[test]
fn cargo_selects_prooflab_and_both_binaries_offer_help() {
    let metadata = stdout(Command::new(env!("CARGO")).current_dir(root()).args([
        "metadata",
        "--locked",
        "--offline",
        "--format-version",
        "1",
        "--no-deps",
    ]));
    let data: Value = serde_json::from_slice(&metadata).unwrap();
    let cli = data["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "prooflab-cli")
        .unwrap();
    assert_eq!(cli["default_run"], "prooflab");

    for (binary, flag) in [(CLI, "falsify"), (IMPORTER, "--expected-execution-id")] {
        let help = stdout(Command::new(binary).arg("--help"));
        assert!(String::from_utf8(help).unwrap().contains(flag));
    }
}

#[test]
fn public_controls_falsify_and_inspect_without_lean() {
    let report = example(&root(), &["falsify"]);
    let rows = report["falsify"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows.len(), CONTROLLED_FALSE_CONJECTURES.len());
    for (row, control) in rows.iter().zip(CONTROLLED_FALSE_CONJECTURES) {
        assert_eq!(row["entry_id"], control.id);
        assert_eq!(row["witness_n"].as_u64(), control.witness_n);
        assert_ne!(
            row["left_value"].as_u64().unwrap(),
            row["right_value"].as_u64().unwrap()
        );
        assert_eq!(row["falsified"], true);
        assert_eq!(row["proof_search_blocked"], true);
        assert_eq!(row["status"], "falsified");
    }
    for bench in ["riemann", "tdi"] {
        let report = example(
            &root(),
            &[
                "inspect",
                "--kind",
                &format!("{bench}-stub-manifest"),
                "--input",
                &format!("experiments/PL-2.0/fixtures/{bench}_stub_manifest.json"),
            ],
        );
        let inspect = &report["inspect"];
        assert_eq!(inspect["sealed_proved"], false);
        assert_eq!(inspect["integrity_ok"], true);
        let rows = inspect["stub_rows"].as_array().unwrap();
        assert_eq!(rows.len(), 4);
        for row in rows {
            assert_eq!(row["proved"], false);
            assert_eq!(row["status"], "observed");
        }
    }
}

fn write_synthetic_bench(dir: &Path) {
    let payload = b"synthetic CLI control";
    let path = "artifacts/run-17.bin";
    fs::create_dir(dir.join("artifacts")).unwrap();
    fs::write(dir.join(path), payload).unwrap();
    let entry = BenchExportEntry::from_payload(
        "run-17",
        BenchSourceLabel::Numerical,
        "synthetic example",
        path,
        payload,
    );
    let manifest = BenchExportManifest::new(
        BenchKind::Tdi,
        "Memorithm/TDI",
        "0123456789abcdef0123456789abcdef01234567",
        "cli-example",
        vec![entry],
    )
    .unwrap();
    write_json(&dir.join("tdi-export.json"), &manifest);
}

#[test]
fn bench_example_stops_at_a_formal_obligation() {
    let dir = workspace("bench");
    let identity = identity_control("guide-fixture");
    write_json(&dir.join("claim.json"), &identity.claim);
    write_json(&dir.join("formal.json"), &identity.formal_statement);
    write_synthetic_bench(&dir);
    let ingest = example(
        &dir,
        &[
            "ingest-bench-export",
            "--claim",
            "claim.json",
            "--manifest",
            "tdi-export.json",
            "--entry-id",
            "run-17",
            "--payload",
            "artifacts/run-17.bin",
            "--observation-output",
            "observation.json",
            "--evidence-output",
            "evidence.json",
        ],
    );
    assert_eq!(ingest["bench_ingest"]["payload_verified"], true);
    assert_eq!(ingest["bench_ingest"]["status"], "observed");
    let inspect = example(
        &dir,
        &[
            "inspect",
            "--kind",
            "observation",
            "--input",
            "observation.json",
        ],
    );
    assert_eq!(inspect["inspect"]["sealed_proved"], false);
    let promoted = example(
        &dir,
        &[
            "promote",
            "--claim",
            "claim.json",
            "--evidence",
            "evidence.json",
            "--statement-sketch",
            "n = n",
            "--assumption",
            "n : Nat",
            "--authority",
            "agent",
            "--promoter-id",
            "agent-42",
            "--rationale",
            "check the observed identity",
            "--output",
            "conjecture.json",
        ],
    );
    assert_eq!(promoted["transition"]["status"], "conjectured");
    let formalized = example(
        &dir,
        &[
            "formalize",
            "--conjecture",
            "conjecture.json",
            "--formal",
            "formal.json",
            "--authority",
            "agent",
            "--formalizer-id",
            "agent-43",
            "--rationale",
            "translate candidate into Lean",
            "--output",
            "obligation.json",
        ],
    );
    assert_eq!(formalized["transition"]["status"], "formalized");
    let obligation: ProofObligation =
        serde_json::from_slice(&fs::read(dir.join("obligation.json")).unwrap()).unwrap();
    assert!(obligation.check_id());
    assert_eq!(obligation.formal_statement_id, identity.formal_statement.id);
    assert_eq!(obligation.status, ClaimStatus::Formalized);
    fs::remove_dir_all(dir).unwrap();
}

fn identity_control(revision: &str) -> prooflab_lean::CorpusPrepared {
    let mut repro = ReproMeta::bootstrap("cli-guide");
    repro.prooflab_revision = revision.into();
    KNOWN_THEOREM_CORPUS
        .iter()
        .find(|entry| entry.id == "nat-identity-rfl")
        .unwrap()
        .prepare_for_kernel(&LeanKernel::default(), root(), repro)
        .unwrap()
}

#[test]
#[ignore = "requires lake build and PROOFLAB_TEST_REVISION"]
fn lean_guide_examples() {
    let revision = std::env::var("PROOFLAB_TEST_REVISION").unwrap();
    for (command, key, minimum) in [("verify-corpus", "corpus", 5), ("minimize", "minimize", 2)] {
        let report = example(
            &root(),
            &[
                command,
                "--repo-root",
                ".",
                "--prooflab-revision",
                &revision,
            ],
        );
        assert!(report[key].as_array().unwrap().len() >= minimum);
    }

    // Obtain a real accepted artifact before exercising either reproduction mode.
    let identity = identity_control(&revision);
    let lock = EnvironmentLock::from_repro(&identity.job.repro).unwrap();
    let (outcome, _) = identity
        .verify(&LeanKernel::default(), Some(&lock))
        .unwrap();
    let dir = workspace("reproduce");
    write_json(&dir.join("artifact.json"), &outcome.proof.unwrap());
    write_json(&dir.join("lock.json"), &lock);
    write_json(&dir.join("formal.json"), &identity.formal_statement);
    let mut args = vec![
        "reproduce",
        "--artifact",
        "artifact.json",
        "--lock",
        "lock.json",
    ];
    let core = example(&dir, &args);
    assert_eq!(core["reproduce"]["lean_reverified"], false);
    args.extend([
        "--formal",
        "formal.json",
        "--source",
        identity.source_path.to_str().unwrap(),
    ]);
    let lean = example(&dir, &args);
    assert_eq!(lean["reproduce"]["lean_reverified"], true);
    assert!(lean["reproduce"]["reverified_artifact_id_hex"].is_string());
    fs::remove_dir_all(dir).unwrap();
}
