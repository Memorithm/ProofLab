//! PL-3.4. One typed Nat equality, no user-supplied Lean or reference proofs.
mod chain;
mod dynamic;
mod recovery;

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
    Compose,
    Chain,
    Dynamic,
}

impl Order {
    fn fallback(self, question: &Question) -> [String; 3] {
        match self {
            Self::Dynamic | Self::Chain => {
                let queue = Self::Compose.fallback(question);
                return prioritize(queue, chain::script(question.left, question.right));
            }
            Self::Compose => {
                if let (Some(left), Some(right)) = (reduce(question.left), reduce(question.right))
                    && left != right
                {
                    return ["rfl".into(), compose(left, right), ADD.into()];
                }
                return Self::Structural.fallback(question);
            }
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
                    _ => ["rfl", ADD, MUL],
                }
            }
        }
        .map(str::to_owned)
    }
}

fn prioritize(mut queue: [String; 3], script: Option<String>) -> [String; 3] {
    if let Some(script) = script {
        if let Some(index) = queue.iter().position(|item| item == &script) {
            queue.swap(0, index);
        } else {
            queue.rotate_right(1);
            queue[0] = script;
        }
    }
    queue
}

// Each rule has the same target n. No Lean fragment comes from the input.
const RULES: [&str; 4] = ["Nat.zero_add", "Nat.add_zero", "Nat.one_mul", "Nat.mul_one"];

fn reduce(expr: NatExpr) -> Option<&'static str> {
    use NatAtom::{Const, Var};
    use NatBinOp::{Add, Mul};
    use NatExpr::Bin;

    match expr {
        Bin(Add, Const(0), Var) => Some(RULES[0]),
        Bin(Add, Var, Const(0)) => Some(RULES[1]),
        Bin(Mul, Const(1), Var) => Some(RULES[2]),
        Bin(Mul, Var, Const(1)) => Some(RULES[3]),
        _ => None,
    }
}

fn compose(left: &str, right: &str) -> String {
    format!("exact Eq.trans ({left} n) ({right} n).symm")
}

// The declaration validator also runs when a stored proof is replayed.
pub(super) fn admitted(statement: &str, line: &str) -> bool {
    allowed_lemma(line) || chain::matches(statement, line) || dynamic::matches(statement, line)
}

fn allowed_lemma(line: &str) -> bool {
    let Some(script) = line.strip_prefix("  ") else {
        return false;
    };
    matches!(
        script,
        ADD | MUL | TWO_MUL | MUL_TWO | TWO_MUL_REV | MUL_TWO_REV
    ) || RULES.iter().any(|left| {
        RULES
            .iter()
            .any(|right| left != right && script == compose(left, right))
    })
}

#[derive(Debug, Args)]
pub struct SearchArgs {
    /// JSON with exactly two `NatExpr` members, left and right.
    #[arg(long)]
    input: PathBuf,
    /// Single-writer directory for one problem and one strategy.
    #[arg(long)]
    store: PathBuf,
    /// Full expected Git revision for isolated verification.
    #[arg(long)]
    revision: String,
    #[arg(long, value_enum, default_value = "rfl-first")]
    order: Order,
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(1..=3))]
    max_attempts: u8,
    /// Pause after a rejected attempt if another trial remains.
    #[arg(long)]
    step: bool,
    /// Independently retained checkpoint SHA-256 from a paused run.
    #[arg(long)]
    resume: Option<String>,
    /// Emit an independent recovery receipt before each isolated attempt.
    #[arg(long, conflicts_with_all = ["step", "resume", "recover"])]
    journal: bool,
    /// Recover one interrupted journalled attempt on the same Linux host.
    #[arg(long, conflicts_with_all = ["step", "resume"])]
    recover: Option<String>,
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

fn sign(op: NatBinOp) -> &'static str {
    match op {
        NatBinOp::Add => "+",
        NatBinOp::Mul => "*",
    }
}

fn render(expr: NatExpr) -> String {
    match expr {
        NatExpr::Atom(x) => atom(x),
        NatExpr::Succ(x) => format!("Nat.succ {}", atom(x)),
        NatExpr::Bin(op, a, b) => format!("{} {} {}", atom(a), sign(op), atom(b)),
        NatExpr::Nested(outer, a, inner, b, c) => {
            let rhs = render(NatExpr::Bin(inner, b, c));
            format!("{} {} ({rhs})", atom(a), sign(outer))
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Trial {
    script: String,
    wall_ms: u128,
    record: AttemptReport,
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchReport {
    verdict: &'static str,
    probes: Vec<(u64, u64, u64)>,
    attempts: Vec<Trial>,
    #[serde(skip_serializing_if = "Option::is_none")]
    interrupted: Option<recovery::Interruption>,
    remaining: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    checkpoint_sha256: Option<String>,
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

fn bind(args: &SearchArgs, name: &str, bytes: &[u8]) -> Result<(), String> {
    let path = args.store.join(name);
    if args.resume.is_none() && args.recover.is_none() {
        return persist(&path, bytes);
    }
    if read_bounded(&path, 1 << 20)? != bytes {
        return Err(format!("resume mismatch in {name}"));
    }
    Ok(())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    plan_sha256: String,
    attempts: Vec<Trial>,
}

fn plan_digest(args: &SearchArgs) -> Result<String, String> {
    let bytes = read_bounded(&args.store.join("plan.json"), 1 << 20)?;
    Ok(hex32(&sha256_bytes(&bytes)))
}

fn pause(args: &SearchArgs, report: &mut SearchReport) -> Result<(), String> {
    let bytes = serde_json::to_vec(&Checkpoint {
        plan_sha256: plan_digest(args)?,
        attempts: report.attempts.clone(),
    })
    .map_err(err_string)?;
    let digest = hex32(&sha256_bytes(&bytes));
    persist(&args.store.join(format!("pause-{digest}.json")), &bytes)?;
    report.checkpoint_sha256 = Some(digest);
    report.verdict = "paused";
    Ok(())
}

fn check_rejection(args: &SearchArgs, trial: &Trial, input: &Bundle) -> Result<(), String> {
    let dir = super::attempt_dir(&args.store, &trial.record.attempt)?;
    let bytes = read_bounded(&dir.join("record.json"), 32 << 20)?;
    if hex32(&sha256_bytes(&bytes)) != trial.record.receipt_sha256
        || dir.join("pending.json").try_exists().map_err(err_string)?
    {
        return Err("uncommitted or altered rejection".into());
    }
    let old: super::Record = serde_json::from_slice(&bytes).map_err(err_string)?;
    if old.cpu_usec != trial.record.cpu_usec
        || old.memory_peak_bytes != trial.record.memory_peak_bytes
        || old.attempt != trial.record.attempt
        || old.verdict != "rejected"
    {
        return Err("rejection mismatch".into());
    }
    check_context(&old, input)
}

fn check_context(old: &super::Record, input: &Bundle) -> Result<(), String> {
    let mut measurements = std::collections::BTreeMap::new();
    let runtime = super::runtime::Runtime::observe(input, &mut measurements).map_err(|e| e.1)?;
    let policy = super::TheoremAuditPolicy::new(&input.theorem, std::iter::empty::<&str>())
        .map_err(err_string)?;
    let job = runtime.job(input, &policy).map_err(|e| e.1)?;
    if old.schema != super::SCHEMA
        || old.input.as_ref() != Some(input)
        || runtime.lock.body.prooflab_revision != input.revision
        || old.proof_id.is_some()
        || old.observed.as_ref() != Some(&runtime.lock)
        || old.measurements != measurements
        || old.job.as_ref() != Some(&job)
        || !old.allowed_axioms.is_empty()
    {
        return Err("rejection, environment or job mismatch".into());
    }
    Ok(())
}

fn restore(
    args: &SearchArgs,
    digest: &str,
    claim: &Claim,
    candidate: &ConjectureCandidate,
    queue: &[String; 3],
    report: &mut SearchReport,
) -> Result<(), String> {
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("expected checkpoint SHA-256".into());
    }
    let path = args.store.join(format!("pause-{digest}.json"));
    let bytes = read_bounded(&path, 1 << 20)?;
    if hex32(&sha256_bytes(&bytes)) != digest {
        return Err("checkpoint receipt mismatch".into());
    }
    let saved: Checkpoint = serde_json::from_slice(&bytes).map_err(err_string)?;
    let count = saved.attempts.len();
    let finished = args
        .store
        .join("result.json")
        .try_exists()
        .map_err(err_string)?;
    let attempts = fs::read_dir(args.store.join("attempts")).map_err(err_string)?;
    if saved.plan_sha256 != plan_digest(args)?
        || count == 0
        || count >= usize::from(args.max_attempts)
        || finished
        || attempts.count() != count
    {
        return Err("stale or inconsistent checkpoint".into());
    }
    restore_prefix(args, saved.attempts, claim, candidate, queue, report)?;
    // Reserve this continuation before any new verification, even after a crash.
    persist(&args.store.join(format!("used-{digest}")), b"consumed\n")
}

fn restore_prefix(
    args: &SearchArgs,
    attempts: Vec<Trial>,
    claim: &Claim,
    candidate: &ConjectureCandidate,
    queue: &[String; 3],
    report: &mut SearchReport,
) -> Result<(), String> {
    for (index, trial) in attempts.into_iter().enumerate() {
        if trial.script != queue[index]
            || trial.record.attempt != format!("try-{}", index + 1)
            || trial.record.verdict != "rejected"
            || trial.record.proof_id_hex.is_some()
        {
            return Err("invalid rejected prefix".into());
        }
        let input = prepare(claim, candidate, &trial.script, &args.revision)?;
        check_rejection(args, &trial, &input)?;
        report.attempts.push(trial);
        report.remaining -= 1;
    }
    Ok(())
}

fn search(
    args: &SearchArgs,
    claim: &Claim,
    queue: [String; 3],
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
    let probes = serde_json::to_vec(&trace).map_err(err_string)?;
    bind(args, "probes.json", &probes)?;
    if let Some(receipt) = &args.resume {
        restore(args, receipt, claim, &candidate, &queue, report)?;
    }

    if let Some(receipt) = &args.recover {
        recovery::restore(args, receipt, claim, &candidate, &queue, report)?;
    }
    let spent = usize::from(args.max_attempts - report.remaining);
    for (index, script) in queue.into_iter().enumerate().skip(spent) {
        if report.remaining == 0 {
            break;
        }
        let input = prepare(claim, &candidate, &script, &args.revision)?;
        let destination = Destination {
            store: args.store.clone(),
            attempt: format!("try-{}", index + 1),
        };
        let start = Instant::now();
        let result = run("search-nat", &destination, None, |record| {
            record.input = Some(input);
            record.execute_with(None, |prepared| {
                if args.journal {
                    recovery::arm(args, report, prepared).map_err(super::integrity)?;
                }
                Ok(())
            })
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
        if args.step && report.remaining > 0 {
            pause(args, report)?;
            return Ok(());
        }
    }
    report.verdict = if report.interrupted.is_some() {
        "incident"
    } else {
        "exhausted"
    };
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
    let graph = if matches!(args.order, Order::Dynamic) {
        Some(dynamic::build(question.left, question.right).ok_or("graph limit exceeded")?)
    } else {
        None
    };
    let fallback = args.order.fallback(&question);
    let queue = prioritize(fallback, graph.as_ref().and_then(dynamic::Graph::script));
    let mut plan = json!({
        "schema": "prooflab.nat-search.v1", "revision": args.revision,
        "claim": claim, "question": question, "input_sha256": hex32(&sha256_bytes(&bytes)),
        "order": args.order, "queue": queue, "max_attempts": args.max_attempts,
        "timeout_ms": TIMEOUT_MS, "probe_count": 8, "imports": [], "allowed_axioms": []
    });
    if let Some(graph) = graph {
        plan["graph"] = serde_json::to_value(graph).map_err(err_string)?;
    }
    if args.resume.is_none() && args.recover.is_none() {
        fs::create_dir(&args.store).map_err(err_string)?;
    }
    let writer = fs::File::open(&args.store).map_err(err_string)?;
    writer.try_lock().map_err(err_string)?;
    bind(args, "input.json", &bytes)?;
    bind(
        args,
        "plan.json",
        &serde_json::to_vec_pretty(&plan).map_err(err_string)?,
    )?;
    let mut report = SearchReport {
        verdict: "pending",
        probes: vec![],
        attempts: vec![],
        interrupted: None,
        remaining: args.max_attempts,
        checkpoint_sha256: None,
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
    } else if args.resume.is_some() || args.recover.is_some() {
        return Err("cannot resume a terminal probe result".into());
    }
    if report.verdict != "paused" {
        persist(
            &args.store.join("result.json"),
            &serde_json::to_vec_pretty(&report).map_err(err_string)?,
        )?;
    }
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
    fn compose_only_distinct_reductions_to_the_same_variable() {
        use NatAtom::{Const, Var};
        use NatBinOp::{Add, Mul};
        use NatExpr::Bin;

        let sides = [
            Bin(Add, Const(0), Var),
            Bin(Add, Var, Const(0)),
            Bin(Mul, Const(1), Var),
            Bin(Mul, Var, Const(1)),
        ];
        for left in sides {
            for right in sides {
                let question = Question { left, right };
                let scripts = Order::Compose.fallback(&question);
                if left == right {
                    assert_eq!(scripts, Order::Structural.fallback(&question));
                } else {
                    let line = format!("  {}", scripts[1]);
                    assert!(line.starts_with("  exact Eq.trans "));
                    assert!(allowed_lemma(&line));
                    assert!(!allowed_lemma(&format!("{line}\n  sorry")));
                    assert!(!allowed_lemma(&line.replace(" n)", " m)")));
                }
            }
        }
        assert_eq!(reduce(Bin(Mul, Const(2), Var)), None);
        assert_eq!(reduce(Bin(Add, Const(0), Const(1))), None);
    }

    #[test]
    fn the_queue_depends_on_operators_only() {
        let q = Question {
            left: NatExpr::Bin(NatBinOp::Add, NatAtom::Var, NatAtom::Const(5)),
            right: NatExpr::Bin(NatBinOp::Mul, NatAtom::Var, NatAtom::Const(3)),
        };
        assert_eq!(
            Order::Structural.fallback(&q),
            [TWO_MUL_REV, MUL_TWO_REV, "rfl"]
        );
        assert_eq!(Order::RflFirst.fallback(&q), ["rfl", ADD, MUL]);
        assert_eq!(Order::CommFirst.fallback(&q), [ADD, MUL, "rfl"]);

        let definition = Question {
            left: NatExpr::Bin(NatBinOp::Add, NatAtom::Var, NatAtom::Const(0)),
            right: NatExpr::Atom(NatAtom::Var),
        };
        assert_eq!(Order::Structural.fallback(&definition), ["rfl", ADD, MUL]);
    }
}
