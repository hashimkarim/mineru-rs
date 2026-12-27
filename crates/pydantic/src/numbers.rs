//! Numbers written as text, with the freedoms that pydantic allows.

use num_bigint::BigInt;
use py::{Val, big};

/// More digits than this are refused, as CPython does.
const MOST_DIGITS: usize = 4300;

/// An integer as JSON writes it.
fn plain(s: &str) -> Result<Val, &'static str> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || digits.len() > 1 && digits.starts_with('0') {
        return Err("int_parsing");
    }
    if digits.len() > MOST_DIGITS {
        return Err("int_parsing_size");
    }
    match s.parse::<i64>() {
        Ok(n) => Ok(Val::Int(n)),
        Err(_) => s.parse::<BigInt>().map(big).map_err(|_| "int_parsing"),
    }
}

fn without_underscores(s: &str) -> Option<String> {
    let bad = s.starts_with('_') || s.ends_with('_') || !s.contains('_') || s.contains("__");
    (!bad).then(|| s.replace('_', ""))
}

/// Drops zeros at the start but keeps the last one before a dot or the end.
fn without_zeros(s: &str) -> Option<&str> {
    match s.chars().next()? {
        '0' => {}
        '1'..='9' | '-' => return Some(s),
        _ => return None,
    }
    for (i, c) in s.char_indices().skip(1) {
        match c {
            '0' | '_' => {}
            '1'..='9' | '-' => return Some(&s[i..]),
            '.' => return Some(&s[i - 1..]),
            _ => return None,
        }
    }
    Some(&s[s.len() - 1..])
}

fn cleaned(text: &str) -> Option<String> {
    let mut s = text.trim();
    if let Some(rest) = s.strip_prefix('+') {
        if rest.starts_with('-') {
            return None;
        }
        s = rest;
    }
    let mut sign = "";
    if let Some(rest) = s.strip_prefix('-') {
        if rest.starts_with(['-', '+']) {
            return None;
        }
        (sign, s) = ("-", rest);
    }
    s = without_zeros(s)?;
    if let Some((whole, fraction)) = s.split_once('.')
        && !fraction.is_empty()
        && fraction.bytes().all(|b| b == b'0')
    {
        s = whole;
    }
    let s = without_underscores(s).unwrap_or_else(|| s.into());
    Some(format!("{sign}{s}"))
}

/// The number, or the type of the error.
pub fn int(s: &str) -> Result<Val, &'static str> {
    match plain(s) {
        Err("int_parsing") => plain(&cleaned(s).ok_or("int_parsing")?).map_err(|_| "int_parsing"),
        r => r,
    }
}

pub fn float(s: &str) -> Option<f64> {
    s.trim().parse().ok().or_else(|| without_underscores(s)?.parse().ok())
}
