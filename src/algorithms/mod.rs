use crate::algorithms::pollard_brent::pollard_rho_brent;
use num_bigint::BigUint;

pub mod factorization;
pub mod factorize;
pub mod pollard_brent;
pub mod prime;

#[inline]
//  pseudorandom polynomial function: f(x) = (x^2 + c) mod n
fn pseudorandom_polynomial(x: &BigUint, c: &BigUint, n: &BigUint) -> BigUint {
    (x * x + c) % n
}

#[inline]
fn absolute_difference(a: &BigUint, b: &BigUint) -> BigUint {
    if a > b { a - b } else { b - a }
}
