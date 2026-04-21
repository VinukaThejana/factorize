use std::time::Instant;

use crate::{
    algorithms::factorization::{Algorithm, factorize},
    util::{format_factors, parse_number},
};

use num_bigint::BigUint;
use num_traits::One;

pub fn pollard_rho_brent(numbers: &[String], timing: bool, verify: bool, miller_rabin_rounds: u32) {
    let zero = BigUint::from(0u32);
    let one = BigUint::one();

    for raw in numbers {
        let Some(n) = parse_number(raw) else { continue };

        if n == zero || n == one {
            println!(
                "{} — not factorable ({})",
                n,
                if n == zero { "zero" } else { "one" }
            );
            continue;
        }

        let start = Instant::now();
        let factors = factorize(&n, &Algorithm::PollardRhoBrent, miller_rabin_rounds);
        let elapsed = start.elapsed();

        println!("{} = {}", n, format_factors(&factors));

        if timing {
            println!(
                "  ↳ {} prime factor(s) found in {:.3?}",
                factors.len(),
                elapsed
            );
        }

        if verify {
            let product: BigUint = factors.iter().product();
            if product == n {
                println!("  ✓ verified: product of factors equals input");
            } else {
                eprintln!(
                    "  ✗ verification FAILED: product was {}, expected {}",
                    product, n
                );
            }
        }
    }
}
