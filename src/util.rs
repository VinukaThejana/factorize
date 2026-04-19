use num_bigint::BigUint;
use std::str::FromStr;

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
