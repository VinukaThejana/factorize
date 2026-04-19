use num_bigint::{BigUint, RandBigInt};
use num_integer::Integer;
use num_traits::{One, Zero};

/// Determines if a large integer is probably prime using the Miller-Rabin primality test.
///
/// This is a probabilistic test, so returning `true` means the number is probably prime (the
/// accuracy of this depends on the number of iterations), while returning `false` means the number
/// is definitely composite.
/// refer to `https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test` for more details.
///
/// # Arguments
///
/// * `candidate` - The number to test for primality.
/// * `num_iterations` - The number of testing rounds. Higher values increase the accuracy but take
///   longer to compute. A value between 20 and 40 is typically recommended.
///
/// # Returns
///
/// * `true` if the candidate is probably prime
/// * `false` if the candidate is definitely composite
///
/// # Examples
///
/// ```
/// use num_bigint::BigUint;
/// // Assuming the function is in your crate's root
///
/// let prime_candidate = BigUint::from(17u32);
/// assert!(is_prime(&prime_candidate, 20));
/// ```
pub fn is_prime(candidate: &BigUint, num_iterations: u32) -> bool {
    let zero: BigUint = BigUint::zero();
    let one: BigUint = BigUint::one();
    let two = BigUint::from(2u32);

    if *candidate < two {
        return false;
    }
    if *candidate == two {
        return true;
    }
    if candidate.is_even() {
        return false;
    }

    let small_primes: &[u64] = &[
        3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73,
    ];
    for &p in small_primes {
        if candidate % p == zero {
            return *candidate == BigUint::from(p);
        }
    }

    // write n-1 as 2^s * m
    let n_minus_one = candidate - &one;
    let mut m = n_minus_one.clone();
    let mut s = 0u32;
    while m.is_even() {
        m >>= 1;
        s += 1;
    }

    let mut rng = rand::thread_rng();

    'witness_loop: for _ in 0..num_iterations {
        let a = rng.gen_biguint_range(&two, &n_minus_one);

        let mut x = a.modpow(&m, candidate);
        if x == one || x == n_minus_one {
            continue 'witness_loop;
        }
        for _ in 1..s {
            x = (&x * &x) % candidate;
            if x == n_minus_one {
                continue 'witness_loop;
            }
        }

        return false;
    }

    true
}

pub fn is_prime_u64(candidate: u64, num_iterations: u32) -> bool {
    is_prime(&BigUint::from(candidate), num_iterations)
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_bigint::BigUint;
    use num_traits::One;

    fn biguint(n: u64) -> BigUint {
        BigUint::from(n)
    }
    fn from_str(s: &str) -> BigUint {
        s.parse::<BigUint>().unwrap()
    }

    #[test]
    fn test_small_primes() {
        let primes = [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47];
        for p in primes {
            assert!(is_prime(&biguint(p), 20), "{p} should be prime");
        }
    }

    #[test]
    fn test_small_composites() {
        let composites = [0u64, 1, 4, 6, 8, 9, 10, 15, 21, 25, 49, 77, 100];
        for c in composites {
            assert!(!is_prime(&biguint(c), 20), "{c} should be composite");
        }
    }

    #[test]
    fn test_zero_is_not_prime() {
        assert!(!is_prime(&biguint(0), 20), "0 should not be prime");
    }
    #[test]
    fn test_one_is_not_prime() {
        assert!(!is_prime(&biguint(1), 20), "1 should not be prime");
    }
    #[test]
    fn test_two_is_prime() {
        assert!(is_prime(&biguint(2), 20), "2 should be prime");
    }
    #[test]
    fn test_three_is_prime() {
        assert!(is_prime(&biguint(3), 20), "3 should be prime");
    }

    #[test]
    fn test_carmichael_numbers() {
        let carmichaels = [561u64, 1105, 1729, 2465, 2821, 6601, 8911];
        for c in carmichaels {
            assert!(
                !is_prime(&biguint(c), 20),
                "{c} is a Carmichael number, should be composite"
            );
        }
    }

    #[test]
    fn test_large_primes() {
        let large_primes = [
            "15485863",
            "179424673",
            "999999999999999877",
            "100000000000000003",
            "13407807929942597099574024998205846127479365820592393377723561443721764030073546976801874298166903427690031858186486050853753882811946569946433649006084171",
        ];
        for p in large_primes {
            assert!(is_prime(&from_str(p), 40), "{p} should be prime");
        }
    }

    #[test]
    fn test_large_composites() {
        let large_composites = ["999999999999999999", "100000000000000002", "15485864"];
        for c in large_composites {
            assert!(!is_prime(&from_str(c), 40), "{c} should be composite");
        }
    }

    #[test]
    fn test_powers_of_two() {
        for exp in [4u32, 8, 16, 32, 64, 128] {
            let n = BigUint::from(2u32).pow(exp);
            assert!(!is_prime(&n, 20), "2^{exp} should be composite");
        }
    }

    #[test]
    fn test_mersenne_primes() {
        let mersenne_exponents = [2u32, 3, 5, 7, 13, 17, 19, 31];
        for exp in mersenne_exponents {
            let n = BigUint::from(2u32).pow(exp) - BigUint::one();
            assert!(is_prime(&n, 40), "2^{exp}-1 should be a Mersenne prime");
        }
    }
}
