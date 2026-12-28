//! Repairs formulas in text: the port of `post_process/text_*.py`.

use pyext::re;

/// `\[…\]` in text becomes `\(…\)`, unless it holds only numbers, as a
/// citation does.
fn inline(text: &str) -> String {
    let brackets = re!(r"(?s)\\\[(.*?)\\\]");
    let inline = |found: &pyext::re::Captures| {
        if re!(r"\A[–\d\-,\s]+\Z").is_match(&found[1]) { found[0].into() } else { format!(r"\({}\)", &found[1]) }
    };
    brackets.sub_with(text, inline).into_owned()
}

/// `\timesX` becomes `\times X`.
fn part_macros(text: &str) -> String {
    re!(r"(?s)\\\(.*?\\\)")
        .sub_with(text, |found| {
            let mut formula = found[0].to_string();
            for name in [
                re!(r"(\\cong)([a-zA-Z])(?![a-zA-Z])"),
                re!(r"(\\to)([a-zA-Z])(?![a-zA-Z])"),
                re!(r"(\\times)([a-zA-Z])(?![a-zA-Z])"),
                re!(r"(\\subset)([a-zA-Z])(?![a-zA-Z])"),
                re!(r"(\\in)([a-zA-Z])(?![a-zA-Z])"),
            ] {
                let part = |found: &pyext::re::Captures| {
                    if matches!(&found[0], r"\top" | r"\int" | r"\inf") {
                        found[0].into()
                    } else {
                        format!("{} {}", &found[1], &found[2])
                    }
                };
                formula = name.sub_with(&formula, part).into_owned();
            }
            formula
        })
        .into_owned()
}

/// Blanks to fill in, written as underscores, are not part of a formula.
fn free_blanks(text: &str) -> String {
    let free = |found: &pyext::re::Captures| {
        let inner = &found[1];
        let mut parts: Vec<String> = Vec::new();
        let formula = |text: &str, parts: &mut Vec<String>| {
            if !pyext::strip(text).is_empty() {
                parts.push(format!(r"\({text}\)"));
            }
        };
        let mut at = 0;
        while let Some(blank) = re!("_{3,}").find_from(inner, at) {
            formula(&inner[at..blank.start], &mut parts);
            parts.push(inner[blank.clone()].into());
            at = blank.end;
        }
        if at == 0 {
            return found[0].into();
        }
        formula(&inner[at..], &mut parts);
        parts.join(" ")
    };
    re!(r"(?s)\\\((.+?)\\\)").sub_with(text, free).into_owned()
}

pub fn repair(text: &str) -> String {
    free_blanks(&part_macros(&inline(text)))
}

/// Formulas in a table are marked with `<eq>`.
pub fn mark_formulas(html: &str) -> String {
    let mark = |text: &str| {
        let wrap = |found: &pyext::re::Captures| format!("<eq>{}</eq>", pyext::strip(&found[1]));
        let text = re!(r"(?s)\\\((.+?)\\\)").sub_with(text, wrap);
        re!(r"(?s)\\\[(.+?)\\\]").sub_with(&text, wrap).into_owned()
    };
    let mut out = String::with_capacity(html.len());
    let mut at = 0;
    while let Some(marked) = re!(r"(?s)<eq>.*?</eq>").find_from(html, at) {
        out += &mark(&html[at..marked.start]);
        out += &html[marked.clone()];
        at = marked.end;
    }
    out + &mark(&html[at..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_in_text() {
        assert_eq!(repair(r"see \[ 1, 2 \] and \[ x \]"), r"see \[ 1, 2 \] and \( x \)");
        assert_eq!(repair(r"\( a \timesX b \intx \int \top \)"), r"\( a \times X b \intx \int \top \)");
        assert_eq!(repair(r"xxx = \( \sigma ___ = \lambda \)"), r"xxx = \( \sigma \) ___ \( = \lambda \)");
        assert_eq!(mark_formulas(r"\( a \) <eq>\(b\)</eq>"), r"<eq>a</eq> <eq>\(b\)</eq>");
    }
}
