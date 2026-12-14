//! Shortest paths within a closed, undirected graph of Nat equalities.
use std::collections::{HashSet, VecDeque};

use super::NatAtom::{Const, Var};
use super::NatBinOp::{Add, Mul};
use super::NatExpr::{self, Atom, Bin, Nested};
use super::{reduce, render};

const LIMIT: usize = 4;

#[derive(serde::Serialize)]
pub(super) struct Edge {
    pub(super) from: NatExpr,
    pub(super) to: NatExpr,
    pub(super) term: String,
}

fn graph() -> Vec<Edge> {
    let mut edges = Vec::new();
    for expr in [
        Bin(Add, Const(0), Var),
        Bin(Add, Var, Const(0)),
        Bin(Mul, Const(1), Var),
        Bin(Mul, Var, Const(1)),
        Bin(Mul, Const(0), Var),
        Bin(Mul, Var, Const(0)),
    ] {
        let (rule, target) = match expr {
            Bin(Mul, Const(0), Var) => ("Nat.zero_mul", Const(0)),
            Bin(Mul, Var, Const(0)) => ("Nat.mul_zero", Const(0)),
            _ => (reduce(expr).expect("fixed neutral rule"), Var),
        };
        edges.push(Edge {
            from: expr,
            to: Atom(target),
            term: format!("{rule} n"),
        });
        let Bin(op, a, b) = expr else {
            unreachable!();
        };
        for (outer, unit, lemma) in [(Add, 0, "Nat.zero_add"), (Mul, 1, "Nat.one_mul")] {
            edges.push(Edge {
                from: Nested(outer, Const(unit), op, a, b),
                to: expr,
                term: format!("{lemma} ({})", render(expr)),
            });
        }
    }
    edges
}

pub(super) fn path(edges: &[Edge], left: NatExpr, right: NatExpr) -> Option<String> {
    let mut seen = HashSet::from([left]);
    let mut queue = VecDeque::from([(left, String::new(), 0)]);
    while let Some((node, proof, depth)) = queue.pop_front() {
        if depth == LIMIT {
            continue;
        }
        for edge in edges {
            let (next, step) = if edge.from == node {
                (edge.to, edge.term.clone())
            } else if edge.to == node {
                (edge.from, format!("Eq.symm ({})", edge.term))
            } else {
                continue;
            };
            if !seen.insert(next) {
                continue;
            }
            let term = if depth == 0 {
                step
            } else {
                format!("Eq.trans ({proof}) ({step})")
            };
            if next == right {
                return Some(format!("exact {term}"));
            }
            queue.push_back((next, term, depth + 1));
        }
    }
    None
}

pub(super) fn script(left: NatExpr, right: NatExpr) -> Option<String> {
    path(&graph(), left, right)
}

// Replay rebuilds the exact line from the same closed catalog. Neither the
// statement nor a stored script supplies identifiers to the term generator.
pub(super) fn matches(statement: &str, line: &str) -> bool {
    let Some((lhs, rhs)) = statement.split_once(" = ") else {
        return false;
    };
    let edges = graph();
    let lookup = |text: &str| {
        edges
            .iter()
            .flat_map(|edge| [edge.from, edge.to])
            .find(|node| render(*node) == text)
    };
    let (Some(left), Some(right)) = (lookup(lhs), lookup(rhs)) else {
        return false;
    };
    path(&edges, left, right).is_some_and(|term| line.strip_prefix("  ") == Some(term.as_str()))
}

#[cfg(test)]
mod tests {
    use super::super::{Order, Question, admitted};
    use super::*;

    #[test]
    fn exact_direction_and_statement_are_required() {
        let direct = "  exact Nat.one_mul n";
        assert!(admitted("1 * n = n", direct));
        assert!(!admitted("n = 1 * n", direct));
        assert!(admitted("n = 1 * n", "  exact Eq.symm (Nat.one_mul n)"));
        assert!(!admitted("1 * n = n", &format!("{direct}\n  sorry")));
        assert!(!admitted("1 * n = n", &format!("{direct} -- extra")));
        assert!(!admitted("1 * n = n", "  exact Nat.one_mul m"));
    }

    #[test]
    fn all_paths_are_bounded_and_round_trip() {
        let nodes: HashSet<_> = graph()
            .iter()
            .flat_map(|edge| [edge.from, edge.to])
            .collect();
        assert_eq!(nodes.len(), 20);
        let mut lengths = [0; LIMIT];
        for &left in &nodes {
            for &right in &nodes {
                let question = Question { left, right };
                let Some(term) = script(left, right) else {
                    let fallback = Order::Compose.fallback(&question);
                    assert_eq!(Order::Chain.fallback(&question), fallback);
                    continue;
                };
                assert_ne!(left, right);
                assert_eq!(Order::Chain.fallback(&question)[0], term);
                let statement = format!("{} = {}", render(left), render(right));
                assert!(matches(&statement, &format!("  {term}")));
                lengths[term.matches("Eq.trans").count()] += 1;
                for n in 0..8 {
                    assert_eq!(left.eval(Some(n)), right.eval(Some(n)));
                }
            }
        }
        assert_eq!(lengths, [36, 50, 56, 56]);
    }
}
