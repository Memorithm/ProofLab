use std::fs;
use std::io::Read;
use std::path::Path;

use prooflab_core::{Claim, ConjectureCandidate, FormalStatement, ProofObligation};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::{Checked, Fault, VerifyArgs, err_string, integrity};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Bundle {
    pub claim: Claim,
    pub conjecture: ConjectureCandidate,
    pub formal: FormalStatement,
    pub obligation: ProofObligation,
    pub source: String,
    pub theorem: String,
    pub revision: String,
    pub timeout_ms: u64,
}

pub(super) fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let metadata = path.symlink_metadata().map_err(err_string)?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err("expected a bounded regular file".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(err_string)?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(err_string)?;
    if bytes.len() as u64 > limit {
        return Err("input grew past its limit".into());
    }
    Ok(bytes)
}

fn read_object<T: DeserializeOwned>(path: &Path) -> Checked<T> {
    let bytes = read_bounded(path, 256 * 1024).map_err(integrity)?;
    serde_json::from_slice(&bytes).map_err(integrity)
}

fn unsupported(detail: &str) -> Fault {
    ("unsupported_source", detail.to_owned())
}

// The reviewed statement is a single expression. Exclude command syntax,
// comments, quoted identifiers, strings and line breaks in this first profile.
fn expression(value: &str) -> bool {
    !value.trim().is_empty()
        && !["--", "/-", "-/", ":="]
            .iter()
            .any(|token| value.contains(token))
        && value
            .chars()
            .all(|c| c.is_alphanumeric() || " _'().,:=+*/-<>^%∧∨¬→↔∀∃≤≥≠".contains(c))
}

impl Bundle {
    pub fn load(args: &VerifyArgs) -> Checked<Self> {
        let root = &args.bundle;
        Ok(Self {
            claim: read_object(&root.join("claim.json"))?,
            conjecture: read_object(&root.join("conjecture.json"))?,
            formal: read_object(&root.join("formal.json"))?,
            obligation: read_object(&root.join("obligation.json"))?,
            source: String::from_utf8(
                read_bounded(&root.join("Proof.lean"), 256 * 1024).map_err(integrity)?,
            )
            .map_err(integrity)?,
            theorem: args.theorem.clone(),
            revision: args.revision.clone(),
            timeout_ms: args.timeout_ms,
        })
    }

    pub fn validate(&self) -> Checked<()> {
        if !(1..=120_000).contains(&self.timeout_ms)
            || self.revision.len() != 40
            || !self.revision.bytes().all(|b| b.is_ascii_hexdigit())
            || self.theorem.is_empty()
            || self.theorem.len() > 256
        {
            return Err(integrity("invalid timeout, revision or theorem name"));
        }
        let claim = &self.claim;
        let mut assumptions = claim.body.assumptions.clone();
        assumptions.sort();
        assumptions.dedup();
        if Claim::new(claim.body.clone()) != *claim
            || !self.conjecture.check_id()
            || !self.formal.check_id()
            || !self.obligation.check_id()
            || self.conjecture.claim_id != claim.id
            || self.obligation.claim_id != claim.id
            || self.formal.claim_id != claim.id
            || self.obligation.conjecture_id != self.conjecture.id
            || self.obligation.formal_statement_id != self.formal.id
            || assumptions != self.conjecture.assumptions
        {
            return Err(integrity(
                "claim, assumptions, conjecture, formal or obligation mismatch",
            ));
        }
        if !self.formal.matches_source(self.source.as_bytes()) {
            return Err((
                "source_mismatch",
                "Lean bytes differ from the formal statement".into(),
            ));
        }
        self.validate_declaration()
    }

    fn validate_declaration(&self) -> Checked<()> {
        let body = if self.formal.imports.is_empty() {
            super::fep::approved_body(&self.theorem, &self.source).unwrap_or(&self.source)
        } else {
            &self.source
        };
        let mut lines = body.lines();
        match self.formal.imports.as_slice() {
            [] => {}
            [name]
                if name == "Mathlib.Data.Nat.Basic"
                    && lines.next() == Some("import Mathlib.Data.Nat.Basic") => {}
            _ => return Err(unsupported("undeclared or unsupported import")),
        }
        let body = &self.claim.body;
        if !expression(&body.statement) || !body.assumptions.iter().all(|s| expression(s)) {
            return Err(unsupported("expected single-line Lean expressions"));
        }
        let mut header = format!("theorem {}", self.theorem);
        for binder in &body.assumptions {
            header.push_str(" (");
            header.push_str(binder);
            header.push(')');
        }
        header.push_str(" : ");
        header.push_str(&body.statement);
        header.push_str(" := by");
        if lines.next() != Some(&header) {
            return Err((
                "declaration_mismatch",
                "theorem, binders or conclusion differ".into(),
            ));
        }
        // PL-3.4 admits one line from the finite lemma grammar in this profile.
        if self.theorem == "pl34Goal"
            && self.formal.imports.is_empty()
            && body.assumptions == ["n : Nat"]
            && lines
                .clone()
                .next()
                .is_some_and(|line| super::search::admitted(&body.statement, line))
            && lines.clone().nth(1).is_none()
        {
            return Ok(());
        }
        // Only fixed tactics. Never accept extra declarations or a script
        // capable of emitting a substitute for the kernel's axiom report.
        let mut count = 0;
        for line in lines {
            if !matches!(
                line,
                "  rfl"
                    | "  decide"
                    | "  trivial"
                    | "  simp"
                    | "  assumption"
                    | "  constructor"
                    | "  intro"
                    | "  sorry"
            ) {
                return Err(unsupported(
                    "expected a single theorem with supported tactics",
                ));
            }
            count += 1;
        }
        if !(1..=64).contains(&count) {
            return Err(unsupported("expected 1..64 tactic lines"));
        }
        Ok(())
    }
}
