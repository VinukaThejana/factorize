use num_bigint::BigUint;
use num_traits::One;

use crate::algorithms::prime::is_prime;

pub mod pollard_rho;
pub mod pollard_rho_brent;

pub enum Algorithm {
    PollardRho,
    PollardRhoBrent,
}

pub fn factorize(n: &BigUint, algorithm: &Algorithm, miller_rabin_rounds: u32) -> Vec<BigUint> {
    let one = BigUint::one();
    if *n <= one {
        return vec![];
    }
    if is_prime(n, miller_rabin_rounds) {
        return vec![n.clone()];
    }

    let find_factor = match algorithm {
        Algorithm::PollardRho => pollard_rho::find_factor,
        Algorithm::PollardRhoBrent => pollard_rho_brent::find_factor,
    };

    let factor = find_factor(n).unwrap();
    let cofactor = n / &factor;

    let mut factors = factorize(&factor, algorithm, miller_rabin_rounds);
    factors.extend(factorize(&cofactor, algorithm, miller_rabin_rounds));
    factors.sort();

    factors
}

#[inline]
//  pseudorandom polynomial function: f(x) = (x^2 + c) mod n
fn pseudorandom_polynomial(x: &BigUint, c: &BigUint, n: &BigUint) -> BigUint {
    (x * x + c) % n
}

#[inline]
fn absolute_difference(a: &BigUint, b: &BigUint) -> BigUint {
    if a > b { a - b } else { b - a }
}
