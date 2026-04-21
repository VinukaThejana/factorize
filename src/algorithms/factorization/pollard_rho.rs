use crate::algorithms::{factorization::absolute_difference, prime::is_prime};

use num_bigint::{BigUint, RandBigInt};
use num_integer::Integer;
use num_traits::One;

/// Attempts to find a non-trivial factor of `n` using Pollard's rho algorithm.
///
/// Pollard's rho works by generating a pseudorandom sequence modulo `n` and
/// detecting cycles in it using Floyd's two-runner (tortoise and hare) method.
/// Because the sequence is computed modulo `n`, but collisions tend to appear
/// modulo a *prime factor* of `n` much sooner, the GCD of the difference
/// between the two runners and `n` will surface a non-trivial factor.
///
/// The expected running time is O(n^(1/4)), making it significantly faster than
/// trial division for large composites.
///
/// # Arguments
/// * `n` - The number to factor.
///
/// # Returns
/// * `Some(factor)` — a non-trivial factor of `n` (i.e. `1 < factor < n`).
/// * `None` — if `n` is prime, or `n <= 1` (no non-trivial factors exist).
///
/// # Example
/// ```
/// use num_bigint::BigUint;
///
/// let n = BigUint::from(35u32); // 35 = 5 × 7
/// let factor = find_factor(&n);
/// assert!(factor == Some(BigUint::from(5u32)) || factor == Some(BigUint::from(7u32)));
/// ```
pub fn find_factor(n: &BigUint) -> Option<BigUint> {
    let one = BigUint::one();
    let two = BigUint::from(2u32);

    if *n <= one {
        return None;
    }
    // every even number shares the factor 2
    if n.is_even() {
        return Some(two);
    }
    // a prime number has no non-trivial factors; nothing to find
    if is_prime(n, 20) {
        return None;
    }

    // Floyd's cycle-detection works by advancing two "runners" through the same
    // pseudorandom sequence at different speeds: tortoise moves one step at a
    // time, hare moves two. When they meet, we've found a cycle.
    let pseudorandom_step = |x: &BigUint, c: &BigUint| (x * x + c) % n;

    let mut rng = rand::thread_rng();

    // retry with a new random starting point if this attempt yields a trivial result (factor == n)
    loop {
        let mut tortoise = rng.gen_biguint_range(&one, n);
        let c = rng.gen_biguint_range(&one, n);

        let mut hare = tortoise.clone();
        let mut factor;

        loop {
            tortoise = pseudorandom_step(&tortoise, &c);
            hare = pseudorandom_step(&pseudorandom_step(&hare, &c), &c);

            // gcd(|tortoise - hare|, n) surfaces a shared factor once the two
            // runners land on values that are equal mod some prime divisor of n
            factor = absolute_difference(&tortoise, &hare).gcd(n);

            if factor > one {
                break;
            }
        }

        // factor == n means we only found the trivial factor; restart with new random values
        if factor > one && factor < *n {
            return Some(factor);
        }
    }
}
