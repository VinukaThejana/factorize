use crate::algorithms::{absolute_difference, prime::is_prime, pseudorandom_polynomial};
use num_bigint::{BigUint, RandBigInt};
use num_integer::Integer;
use num_traits::One;

/// Attempts to find a non-trivial factor of `n` using Brent's improvement of Pollard's rho algorithm.
///
/// Brent's variant improves on the classical Pollard's rho in two key ways:
///
/// **1. Brent's cycle detection (replacing Floyd's):**
/// Instead of moving both runners every step, a `reference_x` is held fixed for
/// an exponentially growing number of steps (`phase_length` doubles each phase).
/// The moving runner `x` is compared against this fixed reference. This reduces
/// the number of calls to the pseudorandom polynomial by ~36% on average.
///
/// **2. Batched GCD computation:**
/// Computing `gcd` is expensive. Rather than calling it every step, differences
/// `|reference_x - x|` are accumulated into `batched_diff_product` via
/// multiplication modulo `n`, and GCD is only computed once per batch of up to
/// 128 steps. If the batch GCD signals a factor, we fall back step-by-step from
/// `batch_start_x` to pinpoint it precisely.
///
/// The expected running time is O(n^(1/4)), the same asymptotic complexity as
/// classical Pollard's rho, but with a meaningfully smaller constant factor.
///
/// # Arguments
/// * `n` - The number to factor.
///
/// # Returns
/// * `Some(factor)` — a non-trivial factor of `n` (i.e. `1 < factor < n`).
/// * `None` — if `n` is prime or `n <= 1` (no non-trivial factors exist).
///
/// # Example
/// ```
/// use num_bigint::BigUint;
///
/// let n = BigUint::from(35u32); // 35 = 5 × 7
/// let factor = pollard_rho_brent(&n);
/// assert!(factor == Some(BigUint::from(5u32)) || factor == Some(BigUint::from(7u32)));
/// ```
pub fn pollard_rho_brent(n: &BigUint) -> Option<BigUint> {
    let one: BigUint = BigUint::one();
    let two = BigUint::from(2u32);

    if *n <= one {
        return None;
    }
    if n.is_even() {
        return Some(two);
    }
    if is_prime(n, 20) {
        return None;
    }

    let mut rng = rand::thread_rng();

    loop {
        let mut x = rng.gen_biguint_range(&one, n);
        let constant = rng.gen_biguint_range(&one, n);

        let mut possible_factor;
        let mut reference_x;
        let mut batch_start_x;

        let mut phase_length = 1u64;
        let mut batched_diff_product = one.clone();

        let max_batch_size = 128u64;

        'brent: loop {
            reference_x = x.clone();

            for _ in 0..phase_length {
                x = pseudorandom_polynomial(&x, &constant, n);
            }

            let mut steps_taken = 0u64;

            while steps_taken < phase_length {
                batch_start_x = x.clone();

                let current_batch_size = max_batch_size.min(phase_length - steps_taken);

                for _ in 0..current_batch_size {
                    x = pseudorandom_polynomial(&x, &constant, n);

                    batched_diff_product =
                        (batched_diff_product * absolute_difference(&reference_x, &x)) % n;
                }

                possible_factor = batched_diff_product.gcd(n);
                steps_taken += current_batch_size;

                if possible_factor > one {
                    break 'brent;
                }
            }

            phase_length *= 2;
        }

        if possible_factor == *n {
            loop {
                batch_start_x = pseudorandom_polynomial(&batch_start_x, &constant, n);

                let absolute_difference = if reference_x > batch_start_x {
                    &reference_x - &batch_start_x
                } else {
                    &batch_start_x - &reference_x
                };

                possible_factor = absolute_difference.gcd(n);

                if possible_factor > one {
                    break;
                }
            }
        }

        if possible_factor > one && possible_factor < *n {
            return Some(possible_factor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_bigint::BigUint;
    use num_integer::Integer;
    use std::str::FromStr;

    fn is_valid_factor(n: &BigUint, factor: &BigUint) -> bool {
        let one = BigUint::one();
        factor > &one && factor < n && n.is_multiple_of(factor)
    }

    #[test]
    fn test_edge_cases() {
        assert_eq!(pollard_rho_brent(&BigUint::from(0u32)), None);
        assert_eq!(pollard_rho_brent(&BigUint::from(1u32)), None);
    }

    #[test]
    fn test_even_numbers() {
        let two = BigUint::from(2u32);

        assert_eq!(pollard_rho_brent(&BigUint::from(4u32)), Some(two.clone()));
        assert_eq!(pollard_rho_brent(&BigUint::from(100u32)), Some(two.clone()));

        assert_eq!(pollard_rho_brent(&BigUint::from(2u32)), Some(two));
    }

    #[test]
    fn test_prime_numbers() {
        let primes = [3u32, 5, 7, 13, 17, 97, 101, 10007];

        for p in primes {
            let n = BigUint::from(p);
            assert_eq!(pollard_rho_brent(&n), None, "Failed for prime: {}", p);
        }
    }

    #[test]
    fn test_small_composites() {
        let composites = [15u32, 21, 35, 91, 323];

        for c in composites {
            let n = BigUint::from(c);
            let result =
                pollard_rho_brent(&n).unwrap_or_else(|| panic!("Failed to find factor for {}", c));
            assert!(
                is_valid_factor(&n, &result),
                "Invalid factor {} for {}",
                result,
                c
            );
        }
    }

    #[test]
    fn test_large_composites() {
        let n1 = BigUint::from(10403u32);
        let res1 = pollard_rho_brent(&n1).unwrap();
        assert!(is_valid_factor(&n1, &res1));

        let n2 = BigUint::from(100160063u32);
        let res2 = pollard_rho_brent(&n2).unwrap();
        assert!(is_valid_factor(&n2, &res2));

        let n3 = BigUint::from_str("215822934171").unwrap();
        let res3 = pollard_rho_brent(&n3).unwrap();
        assert!(is_valid_factor(&n3, &res3));
    }
}
