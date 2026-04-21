use num_bigint::BigUint;
use num_traits::One;

use crate::algorithms::prime::is_prime;

pub mod pollard_rho;
pub mod pollard_rho_brent;

pub fn pollard_rho_brent(n: &BigUint, miller_rabin_rounds: u32) -> Vec<BigUint> {
    let one = BigUint::one();
    if *n <= one {
        return vec![];
    }
    if is_prime(n, miller_rabin_rounds) {
        return vec![n.clone()];
    }

    let factor = pollard_rho_brent::find_factor(n).unwrap();
    let cofactor = n / &factor;

    let mut factors = pollard_rho_brent(&factor, miller_rabin_rounds);
    factors.extend(pollard_rho_brent(&cofactor, miller_rabin_rounds));
    factors.sort();

    factors
}
