//! Numbers as ReportLab writes them into PDF files.

use std::fmt::Write;

/// Up to six digits after the point, fewer for large numbers, and `.5` for 0.5
/// but `-0.5` for -0.5.
pub(crate) fn number(value: f64) -> String {
    let size = value.abs();
    if size <= 1e-7 {
        return "0".into();
    }
    let decimals = if size <= 1.0 { 6 } else { (6 - size.log10() as i32).clamp(0, 6) as usize };
    let mut text = format!("{value:.decimals$}");
    if decimals > 0 {
        text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
    }
    if text.len() > 1 && text.starts_with('0') {
        text.remove(0);
    }
    text
}

/// Numbers with blanks between them.
pub(crate) fn numbers(values: &[f64]) -> String {
    let mut out = String::new();
    for (i, &value) in values.iter().enumerate() {
        let _ = write!(out, "{}{}", if i > 0 { " " } else { "" }, number(value));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_numbers_like_reportlab() {
        let values = [0.5, -0.5, 595.2755905511812, 1e7, 1e-8, 999999.99999, 12345678.9, 1.0, 0.9999999, 10.0];
        assert_eq!(numbers(&values), ".5 -0.5 595.2756 10000000 0 1000000 12345679 1 1 10");
    }
}
