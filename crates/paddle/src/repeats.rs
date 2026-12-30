//! Answers in which the model repeats itself: the port of
//! `truncate_repetitive_content`.

/// The part before a text of at least eight characters that stands at the end
/// at least five times, and how many characters all of them have.
fn repeated_end(text: &[char]) -> Option<(usize, usize)> {
    const TIMES: usize = 5;
    for size in (8..=text.len() / TIMES).rev() {
        let unit = &text[text.len() - size..];
        let count = text.rchunks_exact(size).take_while(|part| *part == unit).count();
        if count >= TIMES {
            return Some((text.len() - count * size, count * size));
        }
    }
    None
}

/// The shortest part that makes up the whole text if it is repeated.
fn repeated_part(text: &[char]) -> Option<usize> {
    let is_part =
        |size: &usize| text.len().is_multiple_of(*size) && text.chunks_exact(*size).all(|part| *part == text[..*size]);
    (1..=text.len() / 2).find(is_part)
}

/// The text without repetitions, if it has at least `least` characters.
pub fn cut(text: String, least: usize) -> String {
    if pyext::len(&text) < least {
        return text;
    }
    let stripped = pyext::strip(&text);
    if stripped.is_empty() {
        return text;
    }
    if !stripped.contains('\n') {
        let chars: Vec<char> = stripped.chars().collect();
        if chars.len() > 100
            && let Some((start, length)) = repeated_end(&chars)
            && length as f64 > chars.len() as f64 * 0.5
        {
            return chars[..start].iter().collect();
        }
        if chars.len() > 10
            && let Some(size) = repeated_part(&chars)
            && chars.len() / size >= 10
        {
            return chars[..size].iter().collect();
        }
    }
    let lines: Vec<&str> = text.split('\n').map(pyext::strip).filter(|line| !line.is_empty()).collect();
    if lines.len() < 10 {
        return text;
    }
    let mut counts = std::collections::HashMap::new();
    lines.iter().for_each(|line| *counts.entry(*line).or_insert(0usize) += 1);
    let common = lines.iter().find(|line| counts[**line] >= 10 && counts[**line] as f64 / lines.len() as f64 >= 0.8);
    common.map(|line| line.to_string()).unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repetitions() {
        let start = "This is how it starts. ";
        let long = format!("{start}{}", "and again ".repeat(20));
        // The largest part that is repeated is " and again" four times.
        assert_eq!(cut(long, 50), "This is how it starts.");
        assert_eq!(cut("ab".repeat(40), 50), "ab");
        assert_eq!(cut("ab".repeat(20), 50), "ab".repeat(20));
        assert_eq!(cut("one line here\n".repeat(12) + "other", 50), "one line here");
        assert_eq!(cut("one line here\n".repeat(8), 50), "one line here\n".repeat(8));
    }
}
