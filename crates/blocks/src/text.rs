//! How two lines of text become one, and other small steps on text: the port
//! of `foundation/_text.py`.

use pyext::re;

/// Characters that are written without spaces between words.
fn is_unspaced(c: char) -> bool {
    "，。！？；：、（）【】《》〈〉「」『』〔〕［］｛｝".contains(c)
        || matches!(u32::from(c),
            12288..=12351 | 12352..=12543 | 12784..=12799 | 13312..=19903 | 19968..=40959 | 63744..=64255
            | 65377..=65439 | 110576..=110591 | 110592..=110959 | 131072..=192095 | 194560..=195103
            | 196608..=205743)
}

pub fn ends_with_hyphen(line: &str) -> bool {
    re!(r"[A-Za-z]+[\-\u00ad\u2010\u2011\u2043]\s*$").is_match(line)
}

fn url_goes_on(previous: &str, next: &str) -> bool {
    let whole = format!("{previous}{next}");
    let url = re!(
        r"(?<![A-Za-z0-9])(?:(?:[hH][tT][tT][pP][sS]?|[fF][tT][pP])://|[wW][wW][wW]\.)[A-Za-z0-9._~:/?#\[\]@!$&'()*+,;=%\-]+"
    );
    let mut at = 0;
    while let Some(found) = url.find_from(&whole, at) {
        if found.start < previous.len() && previous.len() < found.end {
            return true;
        }
        at = found.end;
    }
    false
}

/// The first or last character that shows.
fn edge(text: &str, from_end: bool) -> Option<char> {
    let tag = re!(r"(?i)</?(?:sup|sub|b|strong|i|em|u|s|del|strike)\b[^>]*>");
    let text = tag.sub("", text);
    let shows = |c: &char| !pyext::category(*c).starts_with(['M', 'C']);
    let mut chars = pyext::strip(&text).chars();
    if from_end { chars.rfind(shows) } else { chars.find(shows) }
}

/// What the first line becomes and what goes between it and the next.
pub fn boundary<'a>(previous: &'a str, next: &str) -> (&'a str, &'static str) {
    let previous = pyext::rstrip(previous);
    let next = pyext::lstrip(next);
    let Some(first) = next.chars().next().filter(|_| !previous.is_empty()) else { return (previous, "") };
    if url_goes_on(previous, next) {
        let starts = re!(r"^(?:(?:[hH][tT][tT][pP][sS]?|[fF][tT][pP])://|[wW][wW][wW]\.)").is_match(next);
        return (previous, if starts { " " } else { "" });
    }
    if ends_with_hyphen(previous) {
        let word = re!(r"([A-Za-z]+)[-\u00ad\u2010\u2011\u2043]$").captures(previous).and_then(|c| c.get(1));
        let is_kept = word.is_some_and(|word| {
            let lower = word.as_str().to_lowercase();
            let is_prefix = matches!(
                lower.as_str(),
                "open" | "non" | "self" | "cross" | "anti" | "pre" | "post" | "co" | "semi" | "multi" | "quasi"
            );
            let is_link = matches!(lower.as_str(), "of" | "the" | "to" | "and" | "in" | "for" | "on" | "by" | "with");
            let is_acronym = word.as_str().len() > 1 && word.as_str().chars().all(|c| c.is_ascii_uppercase());
            let follows_hyphen = previous[..word.start()].ends_with('-');
            is_acronym || previous.ends_with('-') && (is_prefix || is_link && follows_hyphen)
        });
        if pyext::is_lower(first) && !is_kept {
            let end = previous.char_indices().next_back().map_or(0, |(i, _)| i);
            return (&previous[..end], "");
        }
        return (previous, "");
    }
    if re!(r"\d[-–]$").is_match(previous) && pyext::is_digit(first) {
        return (previous, "");
    }
    let (Some(before), Some(after)) = (edge(previous, true), edge(next, false)) else { return (previous, "") };
    let joins = is_unspaced(before)
        || is_unspaced(after)
        || matches!(pyext::category(before), "Ps" | "Pi")
        || matches!(pyext::category(after), "Pe" | "Pf")
        || ",.;:!?%".contains(after);
    (previous, if joins { "" } else { " " })
}

/// Lines of a paragraph as one.
pub fn lines<'a>(texts: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for text in texts.into_iter().map(pyext::strip).filter(|text| !text.is_empty()) {
        if out.is_empty() {
            out.push_str(text);
            continue;
        }
        let (kept, separator) = boundary(&out, text);
        let length = kept.len();
        out.truncate(length);
        out.push_str(separator);
        out.push_str(text);
    }
    pyext::strip(&out).to_string()
}

/// Letters and digits of full width as those of half width, and with `marks`
/// everything else that has such a form.
pub fn half_width(text: &str, marks: bool) -> String {
    let narrow = |c: char| match c {
        '０'..='９' | 'Ａ'..='Ｚ' | 'ａ'..='ｚ' => true,
        '！'..='～' => marks,
        _ => false,
    };
    text.chars().map(|c| if narrow(c) { char::from_u32(u32::from(c) - 65248).unwrap_or(c) } else { c }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries() {
        assert_eq!(boundary("exam-", "ple"), ("exam", ""));
        assert_eq!(boundary("self-", "made"), ("self-", ""));
        assert_eq!(boundary("one", "two"), ("one", " "));
        assert_eq!(boundary("中", "文"), ("中", ""));
        assert_eq!(boundary("see https://a.b/", "c d"), ("see https://a.b/", ""));
        assert_eq!(boundary("12-", "13"), ("12-", ""));
    }
}
