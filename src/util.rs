use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::One;
use std::str::FromStr;

use crate::algorithms;

pub fn parse_number(raw: &str) -> Option<BigUint> {
    match BigUint::from_str(raw) {
        Ok(n) => Some(n),
        Err(_) => {
            eprintln!("error: '{}' is not a valid non-negative integer", raw);
            None
        }
    }
}

pub fn format_factors(factors: &[BigUint]) -> String {
    if factors.is_empty() {
        return "(none)".to_string();
    }

    let mut groups: Vec<(BigUint, usize)> = Vec::new();
    for f in factors {
        match groups.last_mut() {
            Some(last) if last.0 == *f => last.1 += 1,
            _ => groups.push((f.clone(), 1)),
        }
    }

    groups
        .into_iter()
        .map(|(base, exp)| {
            if exp == 1 {
                base.to_string()
            } else {
                format!("{}^{}", base, exp)
            }
        })
        .collect::<Vec<_>>()
        .join(" x ")
}

pub fn is_prime(numbers: &[String], rounds: u32, verbose: bool) {
    for num_str in numbers {
        let Some(n) = parse_number(num_str) else {
            continue;
        };

        let result = algorithms::prime::is_prime(&n, rounds);
        let label = if result { "prime" } else { "composite" };

        if verbose {
            let zero = BigUint::from(0u32);
            let one = BigUint::one();

            if result {
                println!(
                    "{} — {} (Miller-Rabin, {} rounds, false-positive rate ≤ 4^(-{}))",
                    n, label, rounds, rounds
                );
            } else if n == zero {
                println!("{} — {} (zero is neither prime nor composite)", n, label);
            } else if n == one {
                println!("{} — {} (one is not prime by definition)", n, label);
            } else if n.is_even() {
                println!("{} — {} (even, divisible by 2)", n, label);
            } else {
                println!("{} — {} (Miller-Rabin, {} rounds)", n, label, rounds);
            }
        }
    }
}
