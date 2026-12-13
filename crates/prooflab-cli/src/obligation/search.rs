//! PL-3.4. One typed Nat equality, no user-supplied Lean or reference proofs.
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use clap::{Args, ValueEnum};
use prooflab_core::{
    CheapClaimShape, Claim, ClaimBody, ConjectureCandidate, CounterexampleWitness, EvidenceClaim,
    EvidenceStrength, FalsificationOutcome, FalsificationRecord, FormalStatement,
    FormalizationAuthority, FormalizationMeta, NatAtom, NatBinOp, NatExpr, Observation,
    ObservationKind, PromotionAuthority, PromotionMeta, ProofObligation, sha256_bytes, try_falsify,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    AttemptReport, Bundle, CliReport, Destination, err_string, hex32, persist, read_bounded, run,
};

const ADD: &str = "exact Nat.add_comm _ _";
const MUL: &str = "exact Nat.mul_comm _ _";
const TWO_MUL: &str = "exact Nat.two_mul _";
const MUL_TWO: &str = "exact Nat.mul_two _";
const TWO_MUL_REV: &str = "exact (Nat.two_mul _).symm";
const MUL_TWO_REV: &str = "exact (Nat.mul_two _).symm";
const TIMEOUT_MS: u64 = 30_000;

#[derive(Clone, Copy, Debug, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
enum Order {
    RflFirst,
    CommFirst,
    Structural,
}

impl Order {
    fn scripts(self, question: &Question) -> [&'static str; 3] {
        match self {
            Self::RflFirst => ["rfl", ADD, MUL],
            Self::CommFirst => [ADD, MUL, "rfl"],
            Self::Structural => {
                use NatBinOp::{Add, Mul};
                use NatExpr::Bin;

                match (question.left, question.right) {
                    (Bin(Add, ..), Bin(Mul, ..)) => [TWO_MUL_REV, MUL_TWO_REV, "rfl"],
                    (Bin(Mul, ..), Bin(Add, ..)) => [TWO_MUL, MUL_TWO, "rfl"],
                    (Bin(Add, ..), Bin(Add, ..)) => [ADD, "rfl", MUL],
                    (Bin(Mul, ..), Bin(Mul, ..)) => [MUL, "rfl", ADD],
                    _ => Self::RflFirst.scripts(question),
                }
            }
        }
    }
}

// The declaration validator also runs when a stored proof is replayed.
pub(super) fn allowed_lemma(line: &str) -> bool {
    matches!(
        line.strip_prefix("  "),
        Some(ADD | MUL | TWO_MUL | MUL_TWO | TWO_MUL_REV | MUL_TWO_REV)
    )
}

#[derive(Debug, Args)]
pub struct SearchArgs {
    /// JSON with exactly two `NatExpr` members, left and right.
    #[arg(long)]
    input: PathBuf,
    /// New single-writer directory for one problem and one strategy.
    #[arg(long)]
    store: PathBuf,
    /// Full expected Git revision for isolated verification.
    #[arg(long)]
    revision: String,
    #[arg(long, value_enum, default_value = "rfl-first")]
    order: Order,
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(1..=3))]
    max_attempts: u8,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Question {
    left: NatExpr,
    right: NatExpr,
}

fn atom(value: NatAtom) -> String {
    match value {
        NatAtom::Var => "n".into(),
        NatAtom::Const(n) => n.to_string(),
    }
}

fn render(expr: NatExpr) -> String {
    match expr {
        NatExpr::Atom(x) => atom(x),
        NatExpr::Succ(x) => format!("Nat.succ {}", atom(x)),
        NatExpr::Bin(op, a, b) => {
            let sign = match op {
                NatBinOp::Add => "+",
                NatBinOp::Mul => "*",
            };
            format!("{} {sign} {}", atom(a), atom(b))
        }
    }
}

#[derive(Clone, Debug, Serialize)]
struct Trial {
    script: &'static str,
    wall_ms: u128,
    record: AttemptReport,
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchReport {
    verdict: &'static str,
    probes: Vec<(u64, u64, u64)>,
    attempts: Vec<Trial>,
    remaining: u8,
    falsification: Option<(Box<FalsificationRecord>, Box<CounterexampleWitness>)>,
}

fn prepare(
    claim: &Claim,
    candidate: &ConjectureCandidate,
    script: &str,
    revision: &str,
) -> Result<Bundle, String> {
    let source = format!(
        "theorem pl34Goal (n : Nat) : {} := by\n  {script}\n",
        claim.body.statement
    );
    let formal = FormalStatement::lean4(claim.id, source.as_bytes(), vec![]);
    let obligation = ProofObligation::from_conjecture(
        candidate,
        &formal,
        FormalizationMeta::new(
            FormalizationAuthority::Agent,
            "pl34-nat-v1",
            "render the same Nat expression tree as the counterexample checker",
        )
        .map_err(err_string)?,
    )
    .map_err(err_string)?;
    let bundle = Bundle {
        claim: claim.clone(),
        conjecture: candidate.clone(),
        formal,
        obligation,
        source,
        theorem: "pl34Goal".into(),
        revision: revision.into(),
        timeout_ms: TIMEOUT_MS,
    };
    bundle.validate().map_err(|(_, message)| message)?;
    Ok(bundle)
}

fn search(
    args: &SearchArgs,
    claim: &Claim,
    queue: [&'static str; 3],
    report: &mut SearchReport,
) -> Result<(), String> {
    let payload = serde_json::to_vec(&report.probes).map_err(err_string)?;
    let observation = Observation::new(
        ObservationKind::SymbolicExperiment,
        "pl34-nat-samples-v1",
        &payload,
        vec![],
    );
    let evidence =
        EvidenceClaim::from_observations(claim.id, &[&observation], EvidenceStrength::Suggestive)
            .map_err(err_string)?;
    let candidate = ConjectureCandidate::from_evidence(
        claim.id,
        &[&evidence],
        &claim.body.statement,
        claim.body.assumptions.clone(),
        PromotionMeta::new(
            PromotionAuthority::Agent,
            "pl34-nat-v1",
            "no disagreement on the public bounded probes",
        )
        .map_err(err_string)?,
    )
    .map_err(err_string)?;
    let trace = json!({"observation": observation, "evidence": evidence, "probes": report.probes});
    persist(
        &args.store.join("probes.json"),
        &serde_json::to_vec(&trace).map_err(err_string)?,
    )?;

    for script in queue {
        if report.remaining == 0 {
            break;
        }
        let input = prepare(claim, &candidate, script, &args.revision)?;
        let destination = Destination {
            store: args.store.clone(),
            attempt: format!("try-{}", report.attempts.len() + 1),
        };
        let start = Instant::now();
        let result = run("search-nat", &destination, None, |record| {
            record.input = Some(input);
            record.execute(None)
        })?;
        let record = result.verification.ok_or("missing verification report")?;
        let next = match record.verdict.as_str() {
            "accepted" if result.ok && record.proof_id_hex.is_some() => Some("accepted"),
            "rejected" => None,
            "timeout" => Some("timeout"),
            _ => Some("incident"),
        };
        report.remaining -= 1;
        report.attempts.push(Trial {
            script,
            wall_ms: start.elapsed().as_millis(),
            record,
        });
        if let Some(verdict) = next {
            report.verdict = verdict;
            return Ok(());
        }
    }
    report.verdict = "exhausted";
    Ok(())
}

pub(crate) fn execute(args: &SearchArgs) -> Result<CliReport, String> {
    if args.revision.len() != 40 || !args.revision.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("expected full Git revision".into());
    }
    let bytes = read_bounded(&args.input, 4096)?;
    let question: Question = serde_json::from_slice(&bytes).map_err(err_string)?;
    let shape = CheapClaimShape::UniversalEquality {
        left: question.left,
        right: question.right,
    };
    let claim = Claim::new(ClaimBody {
        statement: format!("{} = {}", render(question.left), render(question.right)),
        assumptions: vec!["n : Nat".into()],
        parents: vec![],
    });
    let queue = args.order.scripts(&question);
    let plan = json!({
        "schema": "prooflab.nat-search.v1", "revision": args.revision,
        "claim": claim, "question": question, "input_sha256": hex32(&sha256_bytes(&bytes)),
        "order": args.order, "queue": queue, "max_attempts": args.max_attempts,
        "timeout_ms": TIMEOUT_MS, "probe_count": 8, "imports": [], "allowed_axioms": []
    });
    fs::create_dir(&args.store).map_err(err_string)?;
    persist(&args.store.join("input.json"), &bytes)?;
    persist(
        &args.store.join("plan.json"),
        &serde_json::to_vec_pretty(&plan).map_err(err_string)?,
    )?;
    let mut report = SearchReport {
        verdict: "pending",
        probes: vec![],
        attempts: vec![],
        remaining: args.max_attempts,
        falsification: None,
    };
    for n in 0..8 {
        let Ok((left, right)) = shape.evaluate_sides(Some(n)) else {
            report.verdict = "overflow";
            break;
        };
        report.probes.push((n, left, right));
        if let FalsificationOutcome::Falsified {
            witness, record, ..
        } = try_falsify(claim.clone(), shape, Some(n)).map_err(err_string)?
        {
            witness.validate().map_err(err_string)?;
            if !record.check_id() || record.claim_id != claim.id || record.witness_id != witness.id
            {
                return Err("invalid falsification record".into());
            }
            report.falsification = Some((record, witness));
            report.verdict = "falsified";
            break;
        }
    }
    if report.verdict == "pending" {
        search(args, &claim, queue, &mut report)?;
    }
    persist(
        &args.store.join("result.json"),
        &serde_json::to_vec_pretty(&report).map_err(err_string)?,
    )?;
    Ok(CliReport {
        command: "search-nat".into(),
        ok: matches!(report.verdict, "accepted" | "falsified"),
        search: Some(report),
        ..CliReport::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_exact_single_lemma_lines_are_admitted() {
        for lemma in [ADD, MUL, TWO_MUL, MUL_TWO, TWO_MUL_REV, MUL_TWO_REV] {
            assert!(allowed_lemma(&format!("  {lemma}")));
            assert!(!allowed_lemma(&format!("  {lemma}\n  sorry")));
            assert!(!allowed_lemma(&format!("  {lemma} -- extra")));
        }
        assert!(!allowed_lemma("  exact Nat.mul_two n"));
        assert!(!allowed_lemma("  exact (Nat.two_mul _).symm; sorry"));
    }

    #[test]
    fn the_queue_depends_on_operators_only() {
        let q = Question {
            left: NatExpr::Bin(NatBinOp::Add, NatAtom::Var, NatAtom::Const(5)),
            right: NatExpr::Bin(NatBinOp::Mul, NatAtom::Var, NatAtom::Const(3)),
        };
        assert_eq!(
            Order::Structural.scripts(&q),
            [TWO_MUL_REV, MUL_TWO_REV, "rfl"]
        );
        assert_eq!(Order::RflFirst.scripts(&q), ["rfl", ADD, MUL]);
        assert_eq!(Order::CommFirst.scripts(&q), [ADD, MUL, "rfl"]);

        let definition = Question {
            left: NatExpr::Bin(NatBinOp::Add, NatAtom::Var, NatAtom::Const(0)),
            right: NatExpr::Atom(NatAtom::Var),
        };
        assert_eq!(Order::Structural.scripts(&definition), ["rfl", ADD, MUL]);
    }
}
