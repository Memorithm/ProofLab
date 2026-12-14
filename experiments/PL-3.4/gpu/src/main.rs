#![forbid(unsafe_code)]
mod device;

use device::Prober;
use prooflab_core::NatAtom::{Const, Var};
use prooflab_core::NatBinOp::{self, Add, Mul};
use prooflab_core::NatExpr::{self, Atom, Bin, Nested, Succ};
use serde::Deserialize;
use serde_json::json;
use std::time::Instant;

const NONE: u32 = 8;
const FALLBACK: u32 = 9;
const OVERFLOW: u32 = 10;

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Question {
    left: NatExpr,
    right: NatExpr,
}

fn pack(expr: NatExpr, bytes: &mut Vec<u8>) {
    let zero = Const(0);
    let (a, outer, b, inner, c) = match expr {
        Atom(x) => (x, Add, zero, Add, zero),
        Succ(x) => (x, Add, Const(1), Add, zero),
        Bin(op, x, y) => (x, op, y, Add, zero),
        Nested(op, x, sub, y, z) => (x, op, y, sub, z),
    };
    let mut flags = u32::from(outer == Mul) * 8 + u32::from(inner == Mul) * 16;
    for (i, operand) in [a, b, c].into_iter().enumerate() {
        let value = match operand {
            Var => {
                flags |= 1 << i;
                0
            }
            Const(x) => u32::try_from(x).unwrap_or_else(|_| {
                flags |= 32;
                0
            }),
        };
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(flags.to_le_bytes());
}

fn oracle(q: &Question) -> u32 {
    for n in 0..8 {
        let (Ok(l), Ok(r)) = (q.left.eval(Some(n)), q.right.eval(Some(n))) else {
            return OVERFLOW;
        };
        if l != r {
            return n as u32;
        }
    }
    NONE
}

// Independent checked-width oracle for the shader's abstention contract.
fn narrow(expr: NatExpr, n: u32) -> Option<u32> {
    let atom = |x| match x {
        Var => Some(n),
        Const(x) => u32::try_from(x).ok(),
    };
    let apply = |op: NatBinOp, x: u32, y: u32| match op {
        Add => x.checked_add(y),
        Mul => x.checked_mul(y),
    };
    match expr {
        Atom(a) => atom(a),
        Succ(a) => atom(a)?.checked_add(1),
        Bin(op, a, b) => apply(op, atom(a)?, atom(b)?),
        Nested(op, a, sub, b, c) => apply(op, atom(a)?, apply(sub, atom(b)?, atom(c)?)?),
    }
}

fn expected(q: &Question) -> u32 {
    for n in 0..8 {
        let (Some(a), Some(b)) = (narrow(q.left, n), narrow(q.right, n)) else {
            return FALLBACK;
        };
        if a != b {
            return n;
        }
    }
    NONE
}

fn generated(i: usize) -> Question {
    let k = Const((i as u64 * 7919) % 65521 + 2);
    let (left, right) = match i % 12 {
        0 => (Bin(Add, Var, k), Bin(Add, k, Var)),
        1 => (Bin(Mul, Var, k), Bin(Mul, k, Var)),
        2 => (Nested(Add, k, Mul, Var, Var), Bin(Add, k, Var)),
        3 => (
            Nested(Mul, k, Add, Var, Const(1)),
            Nested(Mul, k, Add, Const(1), Var),
        ),
        4 => (Nested(Add, k, Mul, Var, k), Atom(k)),
        5 => (Succ(k), Atom(k)),
        6 => (Nested(Mul, Var, Mul, k, k), Nested(Mul, Var, Mul, k, k)),
        7 => (Nested(Add, Var, Add, k, Var), Nested(Add, k, Add, Var, Var)),
        8 => (Bin(Mul, k, Const(0)), Atom(Const(0))),
        9 => (Nested(Mul, k, Mul, Var, Var), Bin(Mul, k, Var)),
        10 => (Succ(Var), Bin(Add, Var, Const(1))),
        _ => (Nested(Add, k, Mul, Var, k), Nested(Add, k, Mul, k, Var)),
    };
    Question { left, right }
}

fn controls() -> Vec<Question> {
    let mut rows: Vec<Question> = include_str!("../../dynamic.jsonl")
        .lines()
        .chain(include_str!("../../chain.jsonl").lines())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let max = Const(u64::from(u32::MAX));
    for left in [
        Atom(max),
        Succ(max),
        Atom(Const(u64::MAX)),
        Bin(Mul, max, Const(2)),
        Nested(Mul, Const(0), Add, max, Const(1)),
        Nested(Add, max, Mul, Var, Var),
        Bin(Mul, Var, Var),
        Succ(Var),
    ] {
        rows.push(Question { left, right: left });
    }
    rows
}

fn matches_raw(actual: &[u32], expected: &[u32]) -> bool {
    actual == expected
}

fn run(gpu: &Prober, label: &str, rows: &[Question]) {
    let start = Instant::now();
    let mut packed = Vec::with_capacity(rows.len() * 32);
    for row in rows {
        pack(row.left, &mut packed);
        pack(row.right, &mut packed);
    }
    let pack_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    let batch = gpu.prepare(rows.len());
    let buffers_ns = start.elapsed().as_nanos();
    let targets: Vec<_> = rows.iter().map(expected).collect();
    let reference: Vec<_> = rows.iter().map(oracle).collect();
    let mut warm = batch.run(&packed);
    assert!(matches_raw(&warm, &targets));
    warm[0] ^= 1;
    assert!(!matches_raw(&warm, &targets));
    let mut cpu = Vec::new();
    let mut roundtrip = Vec::new();
    let mut corrected = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        let truth: Vec<_> = std::hint::black_box(rows).iter().map(oracle).collect();
        cpu.push(start.elapsed().as_nanos());
        let start = Instant::now();
        let mut results = batch.run(&packed);
        roundtrip.push(start.elapsed().as_nanos());
        let raw_ok = matches_raw(&results, &targets);
        for (result, q) in results.iter_mut().zip(rows) {
            if *result == FALLBACK {
                *result = oracle(q);
            }
        }
        corrected.push(start.elapsed().as_nanos());
        assert!(raw_ok, "shader mismatch in {label}");
        assert_eq!(results, truth);
        assert_eq!(truth, reference);
    }
    cpu.sort_unstable();
    roundtrip.sort_unstable();
    corrected.sort_unstable();
    let report = json!({
        "batch": label, "rows": rows.len(), "pack_ns": pack_ns, "buffers_ns": buffers_ns,
        "cpu_ns": cpu, "roundtrip_ns": roundtrip, "checked_ns": corrected,
        "fallback": targets.iter().filter(|v| **v == FALLBACK).count(),
        "overflow": reference.iter().filter(|v| **v == OVERFLOW).count(),
        "candidates": reference.iter().filter(|v| **v < NONE).count(),
        "no_mismatch": reference.iter().filter(|v| **v == NONE).count(),
        "mismatches": 0
    });
    println!("{report}");
    if label == "input" {
        println!("{}", json!({"cpu_checked_codes": reference}));
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let metal = match args.next().as_deref() {
        Some("--metal") => true,
        Some("--software") => false,
        _ => panic!("expected --metal or --software, optionally followed by a Nat JSONL file"),
    };
    let input = args.next();
    assert!(args.next().is_none());
    let start = Instant::now();
    let gpu = pollster::block_on(Prober::new(metal));
    let backend = json!({
        "adapter": gpu.info.name, "backend": format!("{:?}", gpu.info.backend),
        "device": format!("{:?}", gpu.info.device_type), "init_ns": start.elapsed().as_nanos()
    });
    println!("{backend}");
    if let Some(path) = input {
        use std::io::Read;
        let mut text = String::new();
        let limit = 32 * 1024 * 1024;
        std::fs::File::open(path)
            .unwrap()
            .take(limit + 1)
            .read_to_string(&mut text)
            .unwrap();
        assert!(text.len() as u64 <= limit);
        let rows: Vec<Question> = text
            .lines()
            .take(262_145)
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        run(&gpu, "input", &rows);
    } else {
        run(&gpu, "controls", &controls());
        for size in [4096, 65536, 262144] {
            let rows: Vec<_> = (0..size).map(generated).collect();
            run(&gpu, "synthetic", &rows);
        }
    }
    println!("{}", json!({"status":"GPU01_PARITY_OK"}));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_boundaries_and_first_witness() {
        let cases = controls();
        assert_eq!(cases.len(), 31);
        assert_eq!(expected(&cases[23]), NONE);
        assert_eq!(expected(&cases[24]), FALLBACK);
        assert_eq!(oracle(&cases[24]), NONE);
        assert_eq!(oracle(&cases[21]), OVERFLOW);
        assert_eq!(oracle(&generated(2)), 2);
        for q in cases.into_iter().chain((0..4096).map(generated)) {
            if expected(&q) != FALLBACK {
                assert_eq!(expected(&q), oracle(&q));
            }
        }
    }
}
