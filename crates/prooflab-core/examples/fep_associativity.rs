//! Public regression fixture, FEP at modulus four. No producer authentication.
use std::io::{self, Read};

use prooflab_core::FalsifyError;
use prooflab_core::finite_associativity::{Operation, Report};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Equal parities select the first input, different parities the second.
    // See docs/PL33_ASSOCIATIVITE.md for the pinned source.
    let cells = (0_u8..4)
        .flat_map(|x| (0_u8..4).map(move |y| if x % 2 == y % 2 { x } else { y }))
        .collect();
    let op = Operation::new(4, cells)?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let report: Report = match args.as_slice() {
        [] => op.search(64),
        [flag] if flag == "--replay" => {
            let mut input = Vec::new();
            io::stdin().take(65_537).read_to_end(&mut input)?;
            if input.len() > 65_536 {
                return Err("report larger than 64 KiB".into());
            }
            serde_json::from_slice(&input)?
        }
        _ => return Err("usage: fep_associativity [--replay]".into()),
    };
    match op.allow_proof_search(&report, 64) {
        Err(FalsifyError::ProofSearchBlocked) => {
            eprintln!("FEP mod 4: verified counterexample, proof search blocked");
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        Err(e) => Err(e.into()),
        Ok(()) => Err("expected a counterexample for the public control".into()),
    }
}
