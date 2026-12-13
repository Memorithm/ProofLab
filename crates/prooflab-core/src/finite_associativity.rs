//! PL-3.3: bounded falsification of associativity for a finite binary operation.
//! Only a checked counterexample blocks proof search. Exhaustion is not a proof.

use serde::{Deserialize, Serialize};

use crate::{Claim, ClaimBody, ClaimId, FalsifyError};

/// Total operation on 0..order, with a row-major table bound to its claim.
/// Construct through `new` only. Untrusted reports cannot supply this reference.
#[derive(Debug, Clone)]
pub struct Operation {
    order: u16,
    cells: Vec<u8>,
    claim: Claim,
}

/// Both explicit parenthesizations at a single point of the domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Witness {
    pub triple: [u8; 3],
    pub left: u8,
    pub right: u8,
}

/// Data received from an untrusted proposer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Counterexample(Witness),
    Exhausted,
    Inconclusive,
}

/// Version 1 enumerates triples in lexicographic order, without randomness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: String,
    pub claim_id: ClaimId,
    pub order: u16,
    pub cells: Vec<u8>,
    pub budget: u32,
    pub checked: u32,
    pub outcome: Outcome,
}

const SCHEMA: &str = "prooflab.finite-associativity.v1";

impl Operation {
    /// Build a total operation over one to 256 elements.
    ///
    /// # Errors
    /// Rejects empty, oversized, non-square or non-closed tables.
    pub fn new(order: u16, cells: Vec<u8>) -> Result<Self, FalsifyError> {
        if !(1..=256).contains(&order)
            || cells.len() != usize::from(order).pow(2)
            || cells.iter().any(|&v| u16::from(v) >= order)
        {
            return Err(FalsifyError::ShapeMismatch);
        }
        let entries = cells
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let claim = Claim::new(ClaimBody {
            statement: "forall x y z in D, op(op(x,y),z) = op(x,op(y,z))".into(),
            assumptions: vec![
                format!("D = {{0,...,{}}}", order - 1),
                format!("op(i,j) = [{entries}][i*{order}+j] (zero-based)"),
            ],
            parents: vec![],
        });
        Ok(Self {
            order,
            cells,
            claim,
        })
    }

    #[must_use]
    pub fn claim(&self) -> &Claim {
        &self.claim
    }

    /// Check at most `budget` triples. The last coordinate changes fastest.
    #[must_use]
    pub fn search(&self, budget: u32) -> Report {
        let n = usize::from(self.order);
        let mut report = Report {
            schema: SCHEMA.into(),
            claim_id: self.claim.id,
            order: self.order,
            cells: self.cells.clone(),
            budget,
            checked: 0,
            outcome: Outcome::Inconclusive,
        };
        let product = |a: u8, b: u8| self.cells[usize::from(a) * n + usize::from(b)];
        let domain = (0..=u8::MAX).take(n);
        for x in domain.clone() {
            for y in domain.clone() {
                let xy = product(x, y);
                for z in domain.clone() {
                    if report.checked == budget {
                        return report;
                    }
                    report.checked += 1;
                    let left = product(xy, z);
                    let right = product(x, product(y, z));
                    if left != right {
                        report.outcome = Outcome::Counterexample(Witness {
                            triple: [x, y, z],
                            left,
                            right,
                        });
                        return report;
                    }
                }
            }
        }
        report.outcome = Outcome::Exhausted;
        report
    }

    // Independent lookup via rows, including explicit checks on external coordinates.
    fn sides(&self, [x, y, z]: [u8; 3]) -> Result<(u8, u8), FalsifyError> {
        if [x, y, z].iter().any(|&v| u16::from(v) >= self.order) {
            return Err(FalsifyError::ShapeMismatch);
        }
        let n = usize::from(self.order);
        let row = |a: u8| &self.cells[usize::from(a) * n..][..n];
        let xy = row(x)[usize::from(y)];
        let yz = row(y)[usize::from(z)];
        Ok((row(xy)[usize::from(z)], row(x)[usize::from(yz)]))
    }

    /// Verify any proposed witness in constant time, without running the search.
    ///
    /// # Errors
    /// Rejects a different claim, invalid coordinates, equal sides or incorrect values.
    pub fn verify(&self, claim: ClaimId, witness: Witness) -> Result<(), FalsifyError> {
        if claim != self.claim.id {
            return Err(FalsifyError::ClaimIdentityMismatch);
        }
        let (left, right) = self.sides(witness.triple)?;
        if left == right || (left, right) != (witness.left, witness.right) {
            return Err(FalsifyError::WitnessDoesNotFalsify);
        }
        Ok(())
    }

    /// Recompute the exact prefix independently, using the operator's budget.
    ///
    /// # Errors
    /// Rejects substitution of the table, claim, budget, first witness or coverage.
    pub fn replay(&self, report: &Report, budget: u32) -> Result<Outcome, FalsifyError> {
        if report.claim_id != self.claim.id
            || report.order != self.order
            || report.cells != self.cells
        {
            return Err(FalsifyError::ClaimIdentityMismatch);
        }
        let n = u32::from(self.order);
        let total = n.pow(3);
        if report.schema != SCHEMA || report.budget != budget || report.checked > budget.min(total)
        {
            return Err(FalsifyError::ShapeMismatch);
        }
        for i in 0..report.checked {
            let coordinate = |v| u8::try_from(v).map_err(|_| FalsifyError::ShapeMismatch);
            let triple = [
                coordinate(i / (n * n))?,
                coordinate((i / n) % n)?,
                coordinate(i % n)?,
            ];
            let (left, right) = self.sides(triple)?;
            if left != right {
                let expected = Outcome::Counterexample(Witness {
                    triple,
                    left,
                    right,
                });
                if i + 1 != report.checked || report.outcome != expected {
                    return Err(FalsifyError::WitnessDoesNotFalsify);
                }
                return Ok(expected);
            }
        }
        let expected = if budget >= total {
            Outcome::Exhausted
        } else {
            Outcome::Inconclusive
        };
        if report.checked != budget.min(total) || report.outcome != expected {
            return Err(FalsifyError::ShapeMismatch);
        }
        Ok(expected)
    }

    /// A valid counterexample vetoes promotion. Other outcomes confer no proof status.
    ///
    /// # Errors
    /// Rejects invalid reports and blocks proof search for a verified refutation.
    pub fn allow_proof_search(&self, report: &Report, budget: u32) -> Result<(), FalsifyError> {
        if matches!(self.replay(report, budget)?, Outcome::Counterexample(_)) {
            return Err(FalsifyError::ProofSearchBlocked);
        }
        Ok(())
    }
}
