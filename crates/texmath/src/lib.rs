//! LaTeX formulas as MathML and as Office Math, for output as EPUB and Word.
//! The rules are those of latex2mathml and mathml2omml, with the repairs that
//! DocVortex makes around them.

mod build;
mod commands;
mod labels;
mod office;
mod read;

pub use office::Math;

/// The formula has something that these formats or their rules cannot express.
/// The caller then shows the LaTeX or a picture.
#[derive(Debug, PartialEq, Eq)]
pub struct Unsupported;

pub(crate) type Result<T> = std::result::Result<T, Unsupported>;

/// How deep parts of a formula may lie in one another. Python stops at its
/// recursion limit.
const MAX_DEPTH: usize = 240;

/// The formula as MathML.
pub fn mathml(latex: &str, is_block: bool) -> Result<String> {
    let math = build::formula(&source(latex)?, is_block)?;
    // Characters stand as references in the tree, and as text after this.
    let markup = soup::unescape(&math.to_string());
    if markup.contains('\\') { Err(Unsupported) } else { Ok(markup) }
}

/// The formula as MathML with the changes that ziamath makes before it draws.
/// Characters stand as references in it.
pub fn drawable(latex: &str, is_block: bool) -> Result<String> {
    let latex = source(latex)?;
    let latex = pyext::re!(r"\\binom\{(.+?)\}\{(.+?)\}")
        .sub_with(&latex, |found| format!(r"\left( {} \atop {} \right)", &found[1], &found[2]));
    let latex =
        pyext::re!(r"\\mathrm\{(.+?)\}").sub_with(&latex, |found| format!(r"\mathrm {{{}}}", &found[1])).into_owned();
    let latex = latex.replace("||", "‖").replace(r"\begin{aligned}", r"\begin{align*}");
    let latex = latex.replace(r"\end{aligned}", r"\end{align*}");
    let math = build::formula(&latex, is_block)?.to_string();
    let markup = math.replace("&gt;", ">").replace("&lt;", "<").replace("&amp;", "&");
    // ziamath knows one function more.
    let markup = markup.replace(r">\arg<", ">arg<");
    if markup.contains('\\') {
        return Err(Unsupported);
    }
    const CHANGES: [(&str, &str); 8] = [
        (">&#x02191;", " stretchy=\"false\">&#x02191;"),
        (">&#x02193;", " stretchy=\"false\">&#x02193;"),
        ("<mi>&#x027E8;", "<mi stretchy=\"false\">&#x027E8;"),
        ("<mi>&#x027E9;", "<mi stretchy=\"false\">&#x027E9;"),
        ("<mo stretchy=\"false\">&#x0005E;", "<mo stretchy=\"false\">&#710;"),
        ("<mo>&#x0005E;", "<mo>&#x00302;"),
        ("<mo>&#x0007E;", "<mo>&#x00303;"),
        ("columnspacing=\"0em 2em\"", "columnspacing=\"0em 0.3em\""),
    ];
    Ok(CHANGES.iter().fold(markup, |markup, (old, new)| markup.replace(old, new)))
}

/// The formula without its labels, and with `eqnarray` as an array.
fn source(latex: &str) -> Result<String> {
    if pyext::re!(r"\\(?:newcommand|def|DeclareMathOperator|newenvironment)(?![A-Za-z])").is_match(latex) {
        return Err(Unsupported);
    }
    let unlabeled = if latex.contains(r"\label") { labels::without(latex)? } else { latex.to_owned() };
    Ok(as_array(&unlabeled).unwrap_or(unlabeled))
}

/// `eqnarray` as an array of three columns.
fn as_array(latex: &str) -> Option<String> {
    ["eqnarray", "eqnarray*"].iter().find_map(|name| {
        let begin = format!("\\begin{{{name}}}");
        let inner = latex.strip_prefix(&begin)?;
        let body = inner.strip_suffix(&format!("\\end{{{name}}}"))?;
        (!inner.contains(&begin)).then(|| format!("\\begin{{array}}{{rcl}}{body}\\end{{array}}"))
    })
}

/// The formula as Office Math: an `m:oMath`.
pub fn omml(latex: &str, is_block: bool) -> Result<Math> {
    let latex = with_matrices(latex);
    let latex = pyext::re!(r"(?:_\s*\{\s*\}|\^\s*\{\s*\})").sub("", &latex).into_owned();
    office::convert(&mathml(&latex, is_block)?)
}

/// A formula and the text of the `\tag{…}` at its end.
pub fn split_tag(content: &str) -> (&str, Option<&str>) {
    let whole = pyext::rstrip(content);
    if !whole.ends_with('}') {
        return (content, None);
    }
    let mut end = whole.len();
    while let Some(at) = content[..end].rfind(r"\tag") {
        end = at;
        if is_escaped(content, at) {
            continue;
        }
        let after = &whole[at + r"\tag".len()..];
        let open = whole.len() - pyext::lstrip(after).len();
        if whole[open..].starts_with('{') && closing_brace(whole, open) == Some(whole.len() - 1) {
            return (pyext::rstrip(&content[..at]), Some(pyext::strip(&whole[open + 1..whole.len() - 1])));
        }
    }
    (content, None)
}

/// Fractions without a line and without brackets as matrices of two rows.
fn with_matrices(content: &str) -> String {
    const COMMAND: &str = r"\genfrac";
    let (mut out, mut kept, mut at) = (String::new(), 0, 0);
    while let Some(start) = content[at..].find(COMMAND).map(|found| at + found) {
        at = start + COMMAND.len();
        if is_escaped(content, start) {
            continue;
        }
        let Some((arguments, end)) = arguments(content, at) else { continue };
        at = end;
        let [left, right, thickness, style, above, below] = arguments;
        if [left, right, style].iter().any(|part| !pyext::strip(part).is_empty()) || pyext::strip(thickness) != "0pt" {
            continue;
        }
        let (above, below) = (with_matrices(above), with_matrices(below));
        out += &content[kept..start];
        out += &format!("\\begin{{matrix}}{{{above}}}\\\\{{{below}}}\\end{{matrix}}");
        kept = end;
    }
    out + &content[kept..]
}

/// The six arguments in braces that start at `at`, and their end.
fn arguments(content: &str, mut at: usize) -> Option<([&str; 6], usize)> {
    let mut found = [""; 6];
    for argument in &mut found {
        at = content.len() - pyext::lstrip(&content[at..]).len();
        if !content[at..].starts_with('{') {
            return None;
        }
        let end = closing_brace(content, at)?;
        *argument = &content[at + 1..end];
        at = end + 1;
    }
    Some((found, at))
}

fn is_escaped(content: &str, at: usize) -> bool {
    content[..at].bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1
}

fn closing_brace(content: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    for (at, b) in content.bytes().enumerate().skip(open) {
        if matches!(b, b'{' | b'}') && !is_escaped(content, at) {
            depth += if b == b'{' { 1 } else { -1 };
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags() {
        assert_eq!(split_tag(r"a \tag{1} "), ("a", Some("1")));
        assert_eq!(split_tag(r"a \tag {x_{1}}"), ("a", Some("x_{1}")));
        assert_eq!(split_tag(r"a \\tag{1}"), (r"a \\tag{1}", None));
        assert_eq!(split_tag(r"\tag{1} b"), (r"\tag{1} b", None));
    }

    #[test]
    fn formulas() {
        let math = |latex| mathml(latex, false).unwrap_or_default();
        let start = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow>"#;
        assert_eq!(math("x^2"), format!("{start}<msup><mi>x</mi><mn>2</mn></msup></mrow></math>"));
        assert_eq!(math(r"\label{a}x"), format!("{start}<mi>x</mi></mrow></math>"));
        assert_eq!(math(r"\unknown"), "");
        assert_eq!(math(r"\frac"), "");
        let office = omml(r"\left(\frac{a}{b}\right)", false).unwrap().to_string();
        assert!(office.contains(r#"<m:begChr m:val="("/><m:endChr m:val=")"/>"#), "{office}");
        assert!(omml("a<b", false).is_ok());
        assert!(omml(r"\text{a<b}", false).is_err());
        assert!(omml(&"{".repeat(100_000), false).is_err());
    }

    #[test]
    fn fractions_without_a_line() {
        assert_eq!(with_matrices(r"a\genfrac{}{}{0pt}{}{b}{c}d"), r"a\begin{matrix}{b}\\{c}\end{matrix}d");
        assert_eq!(with_matrices(r"\genfrac{(}{)}{0pt}{}{b}{c}"), r"\genfrac{(}{)}{0pt}{}{b}{c}");
    }
}
