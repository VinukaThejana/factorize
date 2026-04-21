# factorize

A fast, arbitrary-precision integer factorization and primality testing toolkit written in Rust.

---

## Features

- Full prime factorization of arbitrarily large integers
- Probabilistic primality testing via Miller-Rabin
- Clean CLI with multiple subcommands
- Extensible algorithm architecture — new algorithms slot in as new subcommands

---

## Installation

```bash
git clone git@github.com:VinukaThejana/factorize.git
cd factorize
cargo build --release
```

The binary will be at `target/release/factorize`.

---

## Usage

```
factorize <COMMAND> [OPTIONS] <NUMBER>...
```

### `pollard` — Factorize integers

Uses Brent's improvement of Pollard's rho algorithm to fully decompose an integer into its prime factors.

```bash
factorize pollard <NUMBER>... [OPTIONS]
```

| Flag | Short | Description |
|---|---|---|
| `--timing` | `-t` | Print how long each factorization took |
| `--verify` | `-v` | Multiply factors back together to confirm correctness |
| `--rounds <N>` | `-r` | Miller-Rabin rounds for internal primality checks (default: 20) |

**Examples:**

```bash
# Basic factorization
factorize pollard 35
# 35 = 5 × 7

# Large number
factorize pollard 600851475143
# 600851475143 = 71 × 839 × 1471 × 6857

# Arbitrarily large input
factorize pollard 2158229341711384814813284831248128418348134834 --timing --verify

# Multiple numbers in one call
factorize pollard 35 100160063 215822934171 --timing --verify

# Increase Miller-Rabin accuracy
factorize pollard 9999999999999937 --rounds 40
```

---

### `is-prime` — Test primality

Runs a Miller-Rabin probabilistic primality test. A composite verdict is always certain. A prime verdict is correct with probability ≥ 1 − 4^(−N).

```bash
factorize is-prime <NUMBER>... [OPTIONS]
```

| Flag | Short | Description |
|---|---|---|
| `--rounds <N>` | `-r` | Number of Miller-Rabin rounds (default: 20, false-positive rate ≤ 10⁻¹²) |
| `--verbose` | `-v` | Print reasoning alongside each verdict |

**Examples:**

```bash
# Single number
factorize is-prime 97
# 97: prime

# Multiple numbers
factorize is-prime 97 100 7919

# With verbose output
factorize is-prime 97 100 --verbose

# Higher accuracy
factorize is-prime 10007 --rounds 40 --verbose
```

---

## Algorithm Details

### Pollard-Brent Rho (current)

Brent's improvement of Pollard's rho algorithm. Two key optimisations over classical Pollard's rho:

- **Brent's cycle detection** — holds a reference point fixed for an exponentially growing number of steps rather than advancing two runners simultaneously. Reduces pseudorandom polynomial evaluations by ~36% on average.
- **Batched GCD computation** — instead of computing `gcd` at every step (expensive), differences are accumulated into a running product modulo `n` and GCD is computed once per batch of up to 128 steps.

| Property | Value |
|---|---|
| Expected runtime | O(n^(1/4)) |
| Best suited for | Numbers with small-to-mid-sized prime factors |
| Handles | Arbitrarily large integers via `BigUint` |
| Primality check | Miller-Rabin (configurable rounds) |

---

## Roadmap

The following algorithms are planned as additional subcommands. Each will follow the same interface — `factorize <algorithm> <number> [options]` — and can be added without touching existing code.

### Trial Division (`trial`)

The simplest factorization algorithm. Divides the input by every integer up to √n. Impractical for large numbers but optimal for small ones (< 10⁶) and useful as a pre-filter before heavier methods.

- **Runtime:** O(√n)
- **Best for:** Small integers, quick pre-screening

### Fermat's Method (`fermat`)

Exploits the identity n = a² − b² = (a+b)(a−b). Starts from ⌈√n⌉ and searches for a perfect square. Extremely fast when the two prime factors are close together, very slow when they are far apart.

- **Runtime:** O((p − q)²/ n) where p, q are the factors
- **Best for:** Semi-primes where p ≈ q (e.g. RSA-like numbers with close factors)

### Lehman's Method (`lehman`)

A deterministic algorithm that improves on trial division by testing values of the form 4kn + a². Bridges the gap between trial division and more advanced methods.

- **Runtime:** O(n^(1/3))
- **Best for:** Numbers in the range 10⁶ – 10¹⁰

### Quadratic Sieve (`qs`)

One of the most powerful general-purpose factorization algorithms for numbers up to ~100 digits. Builds a factor base and sieves for smooth numbers, then uses linear algebra over GF(2) to find a congruence of squares.

- **Runtime:** O(exp(√(ln n · ln ln n)))
- **Best for:** Large numbers with no small factors (roughly 40–100 digits)

### General Number Field Sieve (`gnfs`)

The asymptotically fastest known algorithm for factoring large integers. Used to factor RSA challenge numbers. Extremely complex to implement but unmatched for numbers beyond ~100 digits.

- **Runtime:** O(exp((64/9)^(1/3) · (ln n)^(1/3) · (ln ln n)^(2/3)))
- **Best for:** Very large numbers (100+ digits) with no small factors

---

### Algorithm Selection Guide

| Number size | Recommended algorithm |
|---|---|
| < 10⁶ | `trial` |
| 10⁶ – 10¹⁰ | `lehman` |
| 10¹⁰ – 10²⁰ | `pollard` (current) |
| 10²⁰ – 10⁴⁰ | `pollard` with high `--rounds` |
| 10⁴⁰ – 10¹⁰⁰ | `qs` (planned) |
| > 10¹⁰⁰ | `gnfs` (planned) |

---

## Dependencies

| Crate | Purpose |
|---|---|
| `clap` | CLI parsing |
| `num-bigint` | Arbitrary-precision integers |
| `num-integer` | GCD, integer traits |
| `num-traits` | Numeric trait abstractions |
| `rand` | Random number generation for Pollard-Brent |

---
