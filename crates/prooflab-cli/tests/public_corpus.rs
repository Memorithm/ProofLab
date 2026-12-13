//! PL-3.2: only the pinned public fixtures. No generated Lean or user paths.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use prooflab_core::{Claim, ClaimBody, EnvironmentLock, ReproMeta, sha256_bytes};
use prooflab_lean::{CorpusEntry, ExpectedOutcome, LeanKernel, ProcessTermination};
use serde::Deserialize;
use serde_json::{Value, json};

const QUESTIONS: &str = include_str!("../../../experiments/PL-3.2/questions.json");
const REFERENCES: &str = include_str!("../../../experiments/PL-3.2/references.json");
const PINS: &str = include_str!("../../../experiments/PL-3.2/SHA256SUMS");
const IMPORT: &str = "ProofLab.Corpus.Public.Definitions";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestionSheet {
    schema: String,
    split: String,
    questions: Vec<Question>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Question {
    id: String,
    family: String,
    binders: String,
    premises: Vec<String>,
    conclusion: String,
}

impl Question {
    fn statement(&self) -> String {
        let mut result = format!("∀ {}, ", self.binders);
        for premise in &self.premises {
            write!(result, "({premise}) → ").unwrap();
        }
        result.push_str(&self.conclusion);
        result
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerKey {
    schema: String,
    split: String,
    references: Vec<Reference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    id: String,
    group: String,
    solution: Solution,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Solution {
    Proof,
    Witness(Vec<String>),
}

struct Control {
    family: &'static str,
    original: Claim,
    target: CorpusEntry,
    witness: Option<Vec<String>>,
    group: String,
    source: &'static str,
}

macro_rules! module {
    ($family:literal) => {
        (
            $family,
            concat!("ProofLab/Corpus/Public/", $family, ".lean"),
            include_str!(concat!(
                "../../../ProofLab/Corpus/Public/",
                $family,
                ".lean"
            )),
        )
    };
}

const MODULES: &[(&str, &str, &str)] = &[
    module!("Arithmetic"),
    module!("Logic"),
    module!("Finite"),
    module!("Algebra"),
    module!("Graphs"),
];

fn digest(bytes: &[u8]) -> String {
    sha256_bytes(bytes).iter().fold(String::new(), |mut s, b| {
        write!(s, "{b:02x}").unwrap();
        s
    })
}

fn check_pins() {
    let mut files = vec![
        ("experiments/PL-3.2/questions.json", QUESTIONS),
        ("experiments/PL-3.2/references.json", REFERENCES),
        (
            "ProofLab/Corpus/Public/Definitions.lean",
            include_str!("../../../ProofLab/Corpus/Public/Definitions.lean"),
        ),
    ];
    files.extend(MODULES.iter().map(|&(_, path, source)| (path, source)));
    let mut sums = String::new();
    for (path, source) in files {
        writeln!(sums, "{}  {path}", digest(source.as_bytes())).unwrap();
    }
    assert_eq!(PINS, sums, "unexpected change to the public corpus");
}

// Parse only the exact, one-line headers of these versioned fixtures. The
// kernel independently elaborates the entire file and audits the named theorem.
fn bind(
    question: &Question,
    reference: Reference,
    block: &'static str,
    module: (&'static str, &'static str, &'static str),
) -> Control {
    let (family, relative_path, source) = module;
    assert_eq!(question.family, family);
    assert_eq!(question.id, reference.id);
    let (head, body) = block.split_once(" := by\n").unwrap();
    let (theorem_name, ty) = head
        .strip_prefix("theorem ")
        .unwrap()
        .split_once(" : ")
        .unwrap();
    let id = theorem_name.strip_prefix("PL32.").unwrap();
    assert_eq!(id, question.id);
    let statement = question.statement();
    let witness = match reference.solution {
        Solution::Proof => {
            assert_eq!(ty, statement);
            None
        }
        Solution::Witness(args) => {
            assert_eq!(ty, format!("¬ ({statement})"));
            let (names, domain) = question.binders.split_once(" : ").unwrap();
            assert_eq!(args.len(), names.split_whitespace().count());
            assert!(args.iter().all(|arg| matches!(
                arg.as_str(),
                "true" | "false" | "True" | "False"
            ) || arg.parse::<u32>().is_ok()));
            // Explicit Fin constructors make an out-of-range witness fail
            // elaboration instead of reducing a numeral modulo the size.
            let terms = if let Some(size) = domain.strip_prefix("Fin ") {
                let bound = size.parse::<u32>().unwrap();
                args.iter()
                    .map(|arg| {
                        assert!(arg.parse::<u32>().unwrap() < bound, "Fin out of range");
                        format!("⟨{arg}, by decide⟩")
                    })
                    .collect::<Vec<_>>()
            } else {
                args.clone()
            };
            assert_eq!(
                body,
                format!(
                    "  intro h\n  have bad := h {}\n  revert bad\n  decide",
                    terms.join(" ")
                ),
                "witness differs from Lean"
            );
            Some(args)
        }
    };
    // These are closed propositions. All premises occur inside the ∀,
    // including under negation. No witness is an external assumption.
    let original = Claim::new(ClaimBody {
        statement,
        assumptions: vec![],
        parents: vec![],
    });
    let target = CorpusEntry {
        id,
        statement: ty,
        assumptions: &[],
        relative_path,
        imports: &[IMPORT],
        proof_shape: if witness.is_some() {
            "specialize-decide"
        } else {
            "reference"
        },
        theorem_name,
        expected: ExpectedOutcome::Accept,
    };
    assert_eq!(target.claim().id == original.id, witness.is_none());
    Control {
        family,
        original,
        target,
        witness,
        group: reference.group,
        source,
    }
}

fn catalog() -> Vec<Control> {
    check_pins();
    let questions: QuestionSheet = serde_json::from_str(QUESTIONS).unwrap();
    let refs: AnswerKey = serde_json::from_str(REFERENCES).unwrap();
    assert_eq!(questions.schema, "prooflab-public-questions-v1");
    assert_eq!(refs.schema, "prooflab-public-references-v1");
    assert_eq!(questions.split, "public-ci");
    assert_eq!(refs.split, "public-ci");
    let mut statements = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut groups = BTreeMap::new();
    let mut questions = questions.questions.into_iter();
    let mut refs = refs.references.into_iter();
    let mut controls = Vec::new();
    for &module in MODULES {
        let mut blocks = module.2.trim_end().split("\n\n");
        assert_eq!(blocks.next().unwrap(), format!("import {IMPORT}"));
        let mut proofs = 0;
        let mut witnesses = 0;
        for block in blocks {
            let item = bind(
                &questions.next().unwrap(),
                refs.next().unwrap(),
                block,
                module,
            );
            assert!(ids.insert(item.target.id));
            assert!(
                statements.insert(item.original.id.0),
                "duplicate proposition"
            );
            assert!(!item.group.trim().is_empty());
            let pair = groups
                .entry(item.group.clone())
                .or_insert((item.family, 0, 0));
            assert_eq!(pair.0, item.family);
            if item.witness.is_some() {
                witnesses += 1;
                pair.2 += 1;
            } else {
                proofs += 1;
                pair.1 += 1;
            }
            controls.push(item);
        }
        assert_eq!((proofs, witnesses), (4, 4), "{}", module.0);
    }
    assert!(questions.next().is_none() && refs.next().is_none());
    assert_eq!(groups.len(), 18);
    assert!(groups.values().all(|&(_, p, w)| p == w && p > 0));
    controls
}

#[test]
fn public_questions_and_answer_key_are_pinned_and_disjoint_from_pl1() {
    let old: Value = serde_json::from_str(include_str!(
        "../../../experiments/PL-3.2/public-controls.json"
    ))
    .unwrap();
    let canonical = |s: &str| {
        s.replace("forall ", "∀ ")
            .split_whitespace()
            .collect::<String>()
    };
    let history: BTreeSet<_> = old["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| canonical(r["statement"].as_str().unwrap()))
        .collect();
    let items = catalog();
    assert_eq!(items.len(), 40);
    for control in items {
        assert!(!history.contains(&canonical(&control.original.body.statement)));
    }
}

#[test]
fn question_format_refuses_leaked_solution_or_unknown_fields() {
    let mut raw: Value = serde_json::from_str(QUESTIONS).unwrap();
    raw["questions"][0]["solution"] = json!("proof");
    assert!(serde_json::from_value::<QuestionSheet>(raw).is_err());
}

#[test]
#[should_panic(expected = "witness differs from Lean")]
fn changed_reference_is_rejected_even_when_the_statement_matches() {
    let questions: QuestionSheet = serde_json::from_str(QUESTIONS).unwrap();
    let mut refs: AnswerKey = serde_json::from_str(REFERENCES).unwrap();
    let mut changed = refs.references.remove(1);
    changed.solution = Solution::Witness(vec!["1".into(), "2".into()]);
    let block = MODULES[0].2.split("\n\n").nth(2).unwrap();
    bind(&questions.questions[1], changed, block, MODULES[0]);
}

#[test]
#[should_panic(expected = "Fin out of range")]
fn finite_witness_cannot_wrap_modulo_the_domain() {
    let questions: QuestionSheet = serde_json::from_str(QUESTIONS).unwrap();
    let mut refs: AnswerKey = serde_json::from_str(REFERENCES).unwrap();
    let i = refs.references.iter().position(|r| r.id == "f03").unwrap();
    let mut changed = refs.references.remove(i);
    changed.solution = Solution::Witness(vec!["3".into(), "2".into()]);
    let block = MODULES[2].2.split("\n\n").nth(3).unwrap();
    bind(&questions.questions[i], changed, block, MODULES[2]);
}

fn verify(
    control: &Control,
    root: &Path,
    kernel: &LeanKernel,
    repro: &ReproMeta,
    lock: &EnvironmentLock,
) -> Result<Value, String> {
    let prepared = control
        .target
        .prepare_for_kernel(kernel, root, repro.clone())
        .map_err(|e| e.to_string())?;
    if prepared.source_bytes != control.source.as_bytes() {
        return Err("fixture bytes changed after compilation".into());
    }
    let (outcome, report) = prepared
        .verify(kernel, Some(lock))
        .map_err(|e| e.to_string())?;
    let result = outcome.result;
    let (Some(proof), Some(audit)) = (outcome.proof, outcome.theorem_audit) else {
        return Err(format!(
            "{:?}: {} {}",
            result.termination, result.stdout, result.stderr
        ));
    };
    if !report.matches_expectation
        || result.termination != ProcessTermination::Exited
        || result.exit_code != Some(0)
        || !proof.check_id()
        || proof.body.claim_id != prepared.claim.id
        || proof.body.formal_statement_id != prepared.formal_statement.id
        || proof.body.proof_source_digest != prepared.job.proof_source_digest
        || audit.theorem_name != control.target.theorem_name
        || !audit.axioms.is_empty()
    {
        return Err("reference did not pass the named, axiom-free audit".into());
    }
    Ok(json!({
        "verified_claim": prepared.claim, "formal": prepared.formal_statement,
        "job": prepared.job, "proof": proof, "axioms": audit.axioms,
        "stdout": result.stdout, "stderr": result.stderr,
    }))
}

#[test]
#[ignore = "requires pinned Lean after lake build"]
fn replay_all_public_references() {
    let controls = catalog();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let definitions = fs::read(root.join("ProofLab/Corpus/Public/Definitions.lean")).unwrap();
    assert_eq!(
        definitions,
        include_bytes!("../../../ProofLab/Corpus/Public/Definitions.lean").as_slice()
    );
    let mut repro = ReproMeta::bootstrap(digest(PINS.as_bytes()));
    repro.prooflab_revision = std::env::var("PROOFLAB_TEST_REVISION").unwrap();
    let lock = EnvironmentLock::from_repro(&repro).unwrap();
    let kernel = LeanKernel::default();
    let mut rows = Vec::new();
    let mut counts = BTreeMap::new();
    for control in &controls {
        let n = counts.entry(control.family).or_insert([0u32; 3]);
        let (verdict, evidence) = match verify(control, &root, &kernel, &repro, &lock) {
            Ok(data) if control.witness.is_none() => {
                n[0] += 1;
                ("proof", data)
            }
            Ok(data) => {
                n[1] += 1;
                ("refutation", data)
            }
            Err(error) => {
                n[2] += 1;
                eprintln!("{}: {error}", control.target.id);
                ("unresolved", json!({"error":error}))
            }
        };
        rows.push(json!({
            "id": control.target.id, "family": control.family, "group": control.group,
            "original_claim": control.original, "witness": control.witness,
            "file": control.target.relative_path, "declaration": control.target.theorem_name,
            "verdict": verdict, "evidence": evidence
        }));
    }
    let mut families = BTreeMap::new();
    for (family, [p, w, u]) in &counts {
        println!("PL-3.2 {family}: {p}/4 proofs, {w}/4 refutations, {u} unresolved");
        families.insert(
            family,
            json!({"total":8,"proofs":p,"refutations":w,"unresolved":u}),
        );
    }
    if let Some(dir) = std::env::var_os("PROOFLAB_LOG_DIR") {
        let report = json!({
            "schema":"prooflab-public-replay-v1", "split":"public-ci", "revision":repro.prooflab_revision,
            "manifest_sha256":digest(PINS.as_bytes()), "families":families, "controls":rows
        });
        fs::write(
            Path::new(&dir).join("public-corpus.json"),
            serde_json::to_vec_pretty(&report).unwrap(),
        )
        .unwrap();
    }
    assert!(counts.values().all(|n| *n == [4, 4, 0]));
}
