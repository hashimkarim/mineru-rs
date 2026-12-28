//! Numbers and texts as the number format of their cell shows them.

use crate::sheet::dates::{self, Epoch};
use crate::{Result, wrong};
use pyext::re;

/// The formats that every file has, by their numbers.
pub fn builtin(id: u16) -> Option<&'static str> {
    Some(match id {
        1 => "0",
        2 => "0.00",
        3 => "#,##0",
        4 => "#,##0.00",
        9 => "0%",
        10 => "0.00%",
        11 => "0.00E+00",
        12 => "# ?/?",
        13 => "# ??/??",
        14 => "mm-dd-yy",
        15 => "d-mmm-yy",
        16 => "d-mmm",
        17 => "mmm-yy",
        18 => "h:mm AM/PM",
        19 => "h:mm:ss AM/PM",
        20 => "h:mm",
        21 => "h:mm:ss",
        22 => "m/d/yy h:mm",
        37 => "#,##0 ;(#,##0)",
        38 => "#,##0 ;[Red](#,##0)",
        39 => "#,##0.00;(#,##0.00)",
        40 => "#,##0.00;[Red](#,##0.00)",
        45 => "mm:ss",
        46 => "[h]:mm:ss",
        47 => "mmss.0",
        48 => "##0.0E+0",
        49 => "@",
        _ => return None,
    })
}

/// A number without a format.
pub fn general(value: f64) -> String {
    if !value.is_finite() {
        return pyext::float_repr(value);
    }
    if value == 0.0 {
        return "0".into();
    }
    let short = pyext::general_to(value, 15);
    match short.parse::<f64>() {
        Ok(rounded) if rounded.fract() == 0.0 && rounded.abs() < 1e15 => format!("{rounded:.0}"),
        Ok(rounded) => pyext::general_to(rounded, 15),
        Err(_) => short,
    }
}

struct Condition {
    sign: String,
    than: f64,
}

impl Condition {
    fn matches(&self, value: f64) -> bool {
        match self.sign.as_str() {
            "<" => value < self.than,
            "<=" => value <= self.than,
            ">" => value > self.than,
            ">=" => value >= self.than,
            "=" => value == self.than,
            _ => value != self.than,
        }
    }
}

/// One of the up to four parts of a format.
struct Section {
    pattern: String,
    condition: Option<Condition>,
}

/// Cuts a format at its semicolons. `None` if it is wrong.
fn split(code: &str) -> Option<Vec<String>> {
    let mut sections = vec![String::new()];
    let (mut is_quoted, mut is_escaped, mut depth) = (false, false, 0);
    for c in code.chars() {
        let is_plain = !is_quoted && !is_escaped;
        if is_escaped {
            is_escaped = false;
        } else {
            match c {
                '\\' if is_plain => is_escaped = true,
                '"' => is_quoted = !is_quoted,
                '[' if is_plain => depth += 1,
                ']' if is_plain && depth == 0 => return None,
                ']' if is_plain => depth -= 1,
                ';' if is_plain && depth == 0 => {
                    sections.push(String::new());
                    continue;
                }
                _ => {}
            }
        }
        sections.last_mut()?.push(c);
    }
    (!is_quoted && !is_escaped && depth == 0 && sections.len() <= 4).then_some(sections)
}

/// Drops the colors from a pattern, and takes the condition out of it.
fn section(pattern: &str) -> Section {
    let (mut out, mut condition) = (String::new(), None);
    let mut rest = pattern;
    while let Some((before, tail)) = rest.split_once('[') {
        let Some((inner, after)) = tail.split_once(']') else {
            return Section { pattern: pattern.into(), condition };
        };
        out += before;
        rest = after;
        let known = inner.to_lowercase();
        if condition.is_none()
            && let Some(found) = re!(r"^(<=|>=|<>|=|<|>)([-+]?(?:\d+(?:\.\d*)?|\.\d+))\z").captures(inner)
        {
            let part = |i| found.get(i).map_or(String::new(), |found| found.as_str().to_string());
            condition = Some(Condition { sign: part(1), than: pyext::parse_float(&part(2)).unwrap_or(0.0) });
            continue;
        }
        let is_color = ["black", "blue", "cyan", "green", "magenta", "red", "white", "yellow"]
            .contains(&known.as_str())
            || re!(r"^(?i:Color)\d+\z").is_match(inner);
        if is_color {
            continue;
        }
        match inner.strip_prefix('$') {
            Some(currency) => out += currency.split('-').next().unwrap_or_default(),
            None => out += &format!("[{inner}]"),
        }
    }
    Section { pattern: out + rest, condition }
}

fn sections(code: &str) -> Option<Vec<Section>> {
    let sections: Vec<Section> = split(code)?.iter().map(|part| section(part)).collect();
    (sections.iter().filter(|section| section.condition.is_some()).count() <= 2).then_some(sections)
}

/// The section for a value, the value that it shows, and whether that needs a
/// minus.
fn choose(sections: &[Section], value: f64) -> Option<(&Section, f64, bool)> {
    let numeric = if sections.len() == 4 { &sections[..3] } else { sections };
    if numeric.iter().any(|section| section.condition.is_some()) {
        let is_good = |section: &&Section| section.condition.as_ref().is_none_or(|condition| condition.matches(value));
        return numeric.iter().find(is_good).map(|section| (section, value, true));
    }
    Some(match numeric {
        [one] => (one, value, true),
        [_, negative, ..] if value < 0.0 => (negative, value.abs(), false),
        [_, _, zero] if value <= 0.0 => (zero, value, false),
        [first, ..] => (first, value, false),
        [] => return None,
    })
}

/// The pattern without its quotes and other signs, or only its text without
/// anything that is quoted.
fn unquoted(pattern: &str, is_syntax: bool) -> String {
    let mut out = String::new();
    let mut is_quoted = false;
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        let next = chars.clone().next().filter(|_| !is_quoted);
        match (c, next) {
            ('"', _) => is_quoted = !is_quoted,
            ('\\' | '_' | '*', Some(next)) => {
                chars.next();
                match c {
                    _ if is_syntax => {}
                    '\\' => out.push(next),
                    '_' => out.push(' '),
                    _ => {}
                }
            }
            _ if is_quoted && is_syntax => {}
            _ => out.push(c),
        }
    }
    out
}

/// What a pattern shows of a date.
struct Parts {
    date: bool,
    time: bool,
    elapsed: bool,
}

fn date_parts(pattern: &str) -> Option<Parts> {
    let syntax = unquoted(pattern, true).to_lowercase();
    let elapsed = re!(r"\[(?:h+|m+|s+)\]");
    let is_elapsed = elapsed.is_match(&syntax);
    let rest = elapsed.sub("", &syntax);
    let has_date = rest.contains(['y', 'd']);
    let has_time = rest.contains(['h', 's']) || rest.contains("am/pm") || rest.contains("a/p");
    let has_m = rest.contains('m');
    if !is_elapsed && !has_date && !has_m && !rest.contains(['h', 's']) {
        return None;
    }
    let is_minute = has_m && (has_time || re!(r"m+\s*:\s*s+|h+\s*:\s*m+").is_match(&syntax));
    Some(Parts {
        date: has_date || has_m && !is_minute && !is_elapsed,
        time: has_time || is_minute || is_elapsed,
        elapsed: is_elapsed,
    })
}

/// Divides a number of any length.
fn divide(digits: &str, by: u64) -> (String, u64) {
    let mut rest = 0;
    let mut out = String::new();
    for digit in digits.bytes() {
        rest = rest * 10 + u64::from(digit - b'0');
        out.push(char::from(b'0' + (rest / by) as u8));
        rest %= by;
    }
    let out = out.trim_start_matches('0');
    (if out.is_empty() { "0".into() } else { out.into() }, rest)
}

fn serial(value: f64, epoch: Epoch, parts: &Parts) -> Result<String> {
    if parts.elapsed || !parts.date {
        let days = if parts.elapsed { value.abs() } else { value.rem_euclid(1.0) };
        let seconds = (days * 86_400.0).round_ties_even();
        if !seconds.is_finite() {
            return wrong("a duration is too long");
        }
        if !parts.elapsed {
            let seconds = seconds as u64 % 86_400;
            return Ok(format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60));
        }
        let (hours, rest) = divide(&format!("{seconds:.0}"), 3600);
        let sign = if value < 0.0 { "-" } else { "" };
        return Ok(format!("{sign}{hours}:{:02}:{:02}", rest / 60, rest % 60));
    }
    let is_windows = epoch == Epoch::Windows;
    if is_windows && value.floor() == 60.0 {
        return Ok(general(value));
    }
    // Excel has a 29th of February in 1900.
    let days = if is_windows && value >= 60.0 { value - 1.0 } else { value };
    Ok(match dates::after(days, epoch) {
        Some(date) if parts.time => format!("{} {}", date.day, date.clock),
        Some(date) => date.day,
        None => general(value),
    })
}

/// A decimal number: `digits` divided by a power of ten.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Decimal {
    digits: u128,
    places: usize,
}

/// The most digits that Python's decimals have.
const PRECISION: usize = 28;

impl Decimal {
    /// `value` with 15 digits, rounded to some places, halves up. `None` if
    /// that has too many digits.
    fn round(value: f64, places: usize) -> Option<Self> {
        let text = format!("{value:.14e}");
        let (mantissa, power) = text.split_once('e')?;
        let digits: u128 = mantissa.replace('.', "").parse().ok()?;
        if digits == 0 {
            return Some(Self { digits, places });
        }
        let shift = power.parse::<i64>().ok()? - 14 + places as i64;
        let digits = if shift >= 0 {
            digits.checked_mul(10_u128.checked_pow(shift as u32)?)?
        } else {
            let by = 10_u128.checked_pow(-shift as u32);
            by.map_or(0, |by| digits / by + u128::from(digits % by >= by.div_ceil(2)))
        };
        (digits < 10_u128.pow(PRECISION as u32)).then_some(Self { digits, places })
    }

    /// The number with as many places, halves to the even one.
    fn show(self, places: usize) -> String {
        let mut digits = self.digits;
        if self.places > places {
            let by = 10_u128.checked_pow((self.places - places) as u32);
            digits = by.map_or(0, |by| {
                let (whole, rest) = (digits / by, digits % by);
                whole + u128::from(rest > by / 2 || rest == by / 2 && whole % 2 == 1)
            });
        }
        let text = format!("{digits:0>width$}", width = places + 1);
        let (whole, part) = text.split_at(text.len() - places);
        if places == 0 { whole.into() } else { format!("{whole}.{part}") }
    }
}

/// The pattern up to its number, the number in it, and the rest.
fn number_span(pattern: &str) -> [String; 3] {
    let text = unquoted(pattern, false);
    if let Some(found) = re!(r"(?i)general").find(&text) {
        return [&text[..found.start], &text[found.clone()], &text[found.end..]].map(String::from);
    }
    let is_place = |c: char| matches!(c, '0' | '#' | '?' | '@');
    let (Some(first), Some(last)) = (text.find(is_place), text.rfind(is_place)) else {
        return [text, String::new(), String::new()];
    };
    let is_syntax = |c: char| "0123456789#?.,%Ee+-/".contains(c);
    let start = text[..first].trim_end_matches(is_syntax).len();
    let end = text.len() - text[last + 1..].trim_start_matches(is_syntax).len();
    [&text[..start], &text[start..end], &text[end..]].map(String::from)
}

/// `10**power` as Python has it: exact for positive powers.
fn power_of_ten(power: i64) -> Option<f64> {
    let out: f64 = if power >= 0 { format!("1e{power}").parse().ok()? } else { 10_f64.powf(power as f64) };
    (out.is_finite() && out != 0.0).then_some(out)
}

fn scientific(value: f64, pattern: &str) -> Option<String> {
    let pattern = re!(r"([0#?]+)(?:\.([0#?]+))?[Ee]([+-])([0#?]+)").captures(pattern);
    let Some(found) = pattern else { return Some(general(value)) };
    let count = |i| found.get(i).map_or(0, |part| part.as_str().len());
    let step = count(1) as i64;
    let (mut exponent, mut mantissa) = (0, 0.0);
    if value != 0.0 {
        exponent = (value.log10().floor() / step as f64).floor() as i64 * step;
        mantissa = value / power_of_ten(exponent)?;
    }
    let mut rounded = Decimal::round(mantissa, count(2))?;
    let limit = 10_u128.checked_pow((step + rounded.places as i64) as u32);
    if limit.is_some_and(|limit| rounded.digits >= limit) {
        exponent += step;
        rounded.places += step as usize;
    }
    let sign = match exponent {
        ..0 => "-",
        _ if found.get(3).is_some_and(|sign| sign.as_str() == "-") => "",
        _ => "+",
    };
    Some(format!("{}E{sign}{:0>width$}", rounded.show(count(2)), exponent.abs(), width = count(4)))
}

/// `Fraction(value).limit_denominator(limit)` of a value from 0 up to 1.
fn nearest(value: f64, limit: u128) -> (u128, u128) {
    let bits = value.to_bits();
    let mantissa = u128::from(bits & ((1 << 52) - 1) | 1 << 52);
    let shift = 1075 - (bits >> 52) as u32;
    // Anything this small is nearest to 0.
    if value == 0.0 || shift >= 116 {
        return (0, 1);
    }
    let zeros = mantissa.trailing_zeros().min(shift);
    let (own, whole) = (mantissa >> zeros, 1_u128 << (shift - zeros));
    if whole <= limit {
        return (own, whole);
    }
    let [mut p0, mut q0, mut p1, mut q1] = [0, 1, 1, 0];
    let (mut n, mut d) = (own, whole);
    loop {
        let a = n / d;
        let q2 = q0 + a * q1;
        if q2 > limit {
            break;
        }
        [p0, q0, p1, q1] = [p1, q1, p0 + a * p1, q2];
        (n, d) = (d, n - a * d);
    }
    let k = (limit - q0) / q1;
    if 2 * d * (q0 + k * q1) <= whole { (p1, q1) } else { (p0 + k * p1, q0 + k * q1) }
}

fn fraction(value: f64, pattern: &str) -> Option<String> {
    let pattern = re!(r"([#0?]*)\s*([0#?]+)/([0-9#?]+)").captures(pattern);
    let Some(found) = pattern else { return Some(general(value)) };
    let part = |i| found.get(i).map_or(String::new(), |part| part.as_str().to_string());
    let [integers, above, below] = [1, 2, 3].map(part);
    let has_whole = !integers.is_empty();
    let mut whole = value.floor();
    let rest = value - whole;
    let fixed = below.parse::<u128>().ok().filter(|below| *below > 0);
    if fixed.is_none() && !below.contains(['#', '?']) && below.contains(|c: char| c != '0') {
        return None;
    }
    let (mut numerator, denominator) = match fixed {
        Some(fixed) => {
            let rest = if has_whole { rest } else { value };
            (Decimal::round(rest * fixed as f64, 0)?.digits, fixed)
        }
        None => {
            let (above, below) = nearest(rest, 10_u128.pow(below.len().min(12) as u32) - 1);
            // Larger numbers have no fraction.
            (if has_whole { above } else { whole as u128 * below + above }, below)
        }
    };
    let whole_text = |whole: f64| if has_whole && whole != 0.0 { format!("{whole:.0}") } else { String::new() };
    if numerator == 0 {
        return Some(Some(whole_text(whole)).filter(|text| !text.is_empty()).unwrap_or_else(|| general(value)));
    }
    if numerator >= denominator && has_whole {
        whole += (numerator / denominator) as f64;
        numerator %= denominator;
    }
    let pad = |number: u128, pattern: &str| {
        let width = pattern.len();
        if pattern.contains('?') { format!("{number:>width$}") } else { format!("{number:0>width$}") }
    };
    let text = format!("{}/{}", pad(numerator, &above), pad(denominator, &below));
    let whole = whole_text(whole);
    Some(if whole.is_empty() { text } else { format!("{whole} {text}") })
}

/// Digits with a comma after every three.
fn grouped(digits: &str) -> String {
    let digits = digits.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn decimal(value: f64, pattern: &str) -> Option<String> {
    let percents = pattern.matches('%').count();
    let is_place = |c: char| matches!(c, '0' | '#' | '?');
    let mut core = pattern.replace('%', "");
    // Commas at the end divide by a thousand.
    let mut thousands = 0;
    if let Some(last) = core.rfind(is_place) {
        let rest = &core[last + 1..];
        if rest.chars().all(|c| matches!(c, ',' | ' ')) {
            thousands = rest.matches(',').count();
        }
        if thousands > 0 {
            core = core[..=last].to_string() + &core[last + 1..].replace(',', "");
        }
    }
    let (integers, places) = core.split_once('.').unwrap_or((&core, ""));
    let shown: Vec<char> = integers.chars().filter(|c| is_place(*c)).collect();
    let places: Vec<char> = places.chars().filter(|c| is_place(*c)).collect();
    let scaled = value * power_of_ten(2 * percents as i64)? / power_of_ten(3 * thousands as i64)?;
    let rounded = Decimal::round(Some(scaled).filter(|scaled| scaled.is_finite())?, places.len())?;
    let text = rounded.show(places.len());
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let required = shown.iter().filter(|c| **c == '0').count();
    let mut whole = format!("{whole:0>required$}");
    if rounded.digits == 0 && required == 0 && !shown.is_empty() {
        whole.clear();
    }
    if integers.contains(',') && !whole.is_empty() {
        whole = grouped(&whole);
    }
    if shown.first() == Some(&'?') && !whole.is_empty() {
        whole = format!("{whole:>width$}", width = shown.len());
    }
    // Zeros at the end only show where the pattern asks for them.
    let is_dropped = |(place, digit): &(&char, char)| **place != '0' && *digit == '0';
    let dropped = places.iter().rev().zip(part.chars().rev()).take_while(is_dropped);
    let blanks: String = dropped.clone().filter(|(place, _)| **place == '?').map(|_| ' ').collect();
    let part = part[..part.len() - dropped.count()].to_string() + &blanks;
    let mut out = whole;
    if core.contains('.') && (!part.is_empty() || places.is_empty()) {
        out.push('.');
        out += &part;
    }
    Some(out + &"%".repeat(percents))
}

/// `None` if Python cannot show the number this way.
fn render(pattern: &str, value: f64, has_minus: bool) -> Option<String> {
    if pattern.is_empty() {
        return Some(String::new());
    }
    let [before, core, after] = number_span(pattern);
    if core.eq_ignore_ascii_case("general") {
        return Some(before + &general(if has_minus { value } else { value.abs() }) + &after);
    }
    if !core.contains(['0', '#', '?']) {
        return Some(before + &after);
    }
    let size = value.abs();
    let mut body = if re!(r"[Ee][+-][0#?]").is_match(&core) {
        scientific(size, &core)?
    } else if core.contains('/') {
        fraction(size, &core)?
    } else {
        decimal(size, &core)?
    };
    if has_minus && value < 0.0 {
        body.insert(0, '-');
    }
    Some(before + &body + &after)
}

/// A number as its format shows it. Dates always look the same.
pub fn number(value: f64, format: Option<&str>, epoch: Epoch) -> Result<String> {
    let Some(sections) = format.filter(|_| value.is_finite()).and_then(sections) else { return Ok(general(value)) };
    let Some((chosen, shown, has_minus)) = choose(&sections, value) else { return Ok(general(value)) };
    let pattern = section(&chosen.pattern).pattern;
    if let Some(parts) = date_parts(&pattern) {
        return serial(shown, epoch, &parts);
    }
    Ok(render(&pattern, shown, has_minus).unwrap_or_else(|| general(value)))
}

/// A text as its format shows it.
pub fn text(text: &str, format: Option<&str>) -> String {
    let sections = format.and_then(sections).unwrap_or_default();
    match &sections[..] {
        [_, _, _, last] => unquoted(&last.pattern, false).replace('@', text),
        [only] if only.pattern.contains('@') => unquoted(&only.pattern, false).replace('@', text),
        _ => text.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let show = |value, format| number(value, Some(format), Epoch::Windows).unwrap();
        assert_eq!(show(1234.5, "#,##0.00"), "1,234.50");
        assert_eq!(show(-1234.5, "#,##0 ;[Red](#,##0)"), "(1,235)");
        assert_eq!(show(0.125, "0.0%"), "12.5%");
        assert_eq!(show(1.5, "# ?/?"), "1 1/2");
        assert_eq!(show(12345.0, "0.00E+00"), "1.23E+04");
        assert_eq!(show(45_000.5, "d/m/yy h:mm"), "2023-03-15 12:00:00");
        assert_eq!(show(1.5, "[h]:mm"), "36:00:00");
        assert_eq!(show(5.0, "\"No. \"0"), "No. 5");
        assert_eq!(general(0.1 + 0.2), "0.3");
        assert_eq!(text("a", Some("0;0;0;\"<\"@\">\"")), "<a>");
    }
}
