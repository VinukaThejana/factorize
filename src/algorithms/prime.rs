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
    let three = BigUint::from(3u32);

    if *candidate < two {
        return false;
    }
<<<<<<< Updated upstream
    if *n == two || *n == three {
=======
    if *candidate == two {
>>>>>>> Stashed changes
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
