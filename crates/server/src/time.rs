//! Times and names.

use std::time::{SystemTime, UNIX_EPOCH};

use pyext::date::Time;

/// Seconds since 1970.
pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()
}

/// The time as the answers give it.
pub fn stamp() -> String {
    Time::now().to_string()
}

/// Letters that nobody can guess, twice as many as `bytes`.
pub fn token(bytes: usize) -> String {
    let mut data = vec![0; bytes];
    getrandom::fill(&mut data).expect("the system has random numbers");
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}
