//! Repairs formulas: the port of `post_process/equation_*.py`.

use pyext::re;

/// Without the brackets around it.
fn bare(latex: &str) -> &str {
    let latex = pyext::strip(latex);
    let latex = latex.strip_prefix(r"\[").unwrap_or(latex);
    pyext::strip(latex.strip_suffix(r"\]").unwrap_or(latex))
}

macro_rules! delimiters {
    ($side:literal, $brace:literal, $floor:literal, $brack:literal, $angle:literal) => {
        concat!(
            r"\\",
            $side,
            r"(?:\\",
            $brace,
            r"|\\lVert|\\lvert|\\rvert|\\rVert|\\vert|\\Vert|\\",
            $floor,
            r"|\\",
            $brack,
            r"|\\",
            $angle,
            r"|\||\\\||\[|\]|\(|\)|\\\{|\\\}|\.|/)"
        )
    };
}

const LEFT: &str = delimiters!("left", "lbrace", "lfloor", "lbrack", "langle");
const RIGHT: &str = delimiters!("right", "rbrace", "rfloor", "rbrack", "rangle");
const EITHER: &str = concat!(
    delimiters!("left", "lbrace", "lfloor", "lbrack", "langle"),
    "|",
    delimiters!("right", "rbrace", "rfloor", "rbrack", "rangle")
);

/// The delimiter that closes one. Some, such as `\rvert`, close none.
fn partner(left: &str) -> Option<&'static str> {
    Some(match left {
        r"\lbrace" => r"\rbrace",
        r"\lVert" => r"\lVert",
        r"\lvert" => r"\lvert",
        r"\vert" => r"\vert",
        r"\Vert" => r"\Vert",
        r"\lfloor" => r"\rfloor",
        r"\lbrack" => r"\rbrack",
        r"\langle" => r"\rangle",
        "|" => "|",
        r"\|" => r"\|",
        "[" => "]",
        "]" => "[",
        "(" => ")",
        ")" => "(",
        r"\{" => r"\}",
        r"\}" => r"\{",
        "/" => "/",
        _ => return None,
    })
}

fn is_pair(left: &str, right: &str) -> bool {
    let (Some(left), Some(right)) = (left.strip_prefix(r"\left"), right.strip_prefix(r"\right")) else {
        return false;
    };
    match (left, right) {
        (".", ".") => true,
        // Each delimiter that closes another may close an empty one.
        (".", right) => !matches!(right, r"\rvert" | r"\rVert"),
        (left, ".") => partner(left).is_some(),
        (left, right) => partner(left) == Some(right),
    }
}

/// Splits text at the matches of an expression, and keeps these.
fn split_keep<'t>(at: &pyext::re::Re, text: &'t str) -> Vec<&'t str> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(found) = at.find_from(text, from) {
        out.extend([&text[from..found.start], &text[found.clone()]]);
        from = found.end;
    }
    out.push(&text[from..]);
    out
}

struct Array {
    tag: usize,
    from: usize,
    to: usize,
    /// The tags of those inside.
    inner: Vec<usize>,
}

/// The arrays of a formula. `None` if one ends that never began, or the other
/// way round.
fn arrays(nodes: &[&str]) -> Option<Vec<Array>> {
    let mut open = Vec::new();
    let mut found = Vec::new();
    // Python counts on from the tag of the array that ended last, so that two
    // may have the same.
    let mut tag = 0;
    for (at, node) in nodes.iter().enumerate() {
        if node.contains(r"\begin{array}") {
            tag += 1;
            open.push((tag, at));
        } else if *node == r"\end{array}" {
            let (own, from) = open.pop()?;
            tag = own;
            found.push((own, from, at));
        }
    }
    let array = |&(tag, from, to): &(usize, usize, usize)| {
        let inner = found.iter().filter(|other| from < other.1 && to > other.2).map(|other| other.0).collect();
        Array { tag, from, to, inner }
    };
    open.is_empty().then(|| found.iter().map(array).collect())
}

/// The array and the cell in it.
type Place = Option<(usize, usize)>;

/// In which cell each node is. Without arrays only the first node has one.
fn places(nodes: &[&str], arrays: &[Array]) -> Vec<Place> {
    if arrays.is_empty() {
        return vec![None];
    }
    let mut out = vec![None; nodes.len()];
    for array in arrays {
        let mut is_seen: Vec<bool> = (0..nodes.len()).map(|at| (array.from..=array.to).contains(&at)).collect();
        for tag in &array.inner {
            // Of two with one tag, the last counts.
            if let Some(inner) = arrays.iter().rfind(|a| a.tag == *tag) {
                is_seen[inner.from..=inner.to].fill(false);
            }
        }
        let mut cell = 0;
        for (at, node) in nodes.iter().enumerate().filter(|(at, _)| is_seen[*at]) {
            if matches!(*node, "&" | r"\\") {
                cell += 1;
            } else if out[at].is_none() {
                out[at] = Some((array.tag, cell));
            }
        }
    }
    out
}

/// Gives delimiters without a partner an empty one, within their cell.
fn pair_up(nodes: &[String]) -> Vec<String> {
    let mut parts: Vec<Vec<String>> = nodes
        .iter()
        .map(|node| split_keep(re!(EITHER), node).into_iter().filter(|p| !pyext::strip(p).is_empty()))
        .map(|parts| parts.map(String::from).collect())
        .collect();
    let mut open: Vec<(usize, usize)> = Vec::new();
    for at in 0..parts.len() {
        for part in 0..parts[at].len() {
            let text = &parts[at][part];
            if re!(EITHER).find(text) != Some(0..text.len()) {
                continue;
            }
            if open.last().is_some_and(|last| is_pair(&parts[last.0][last.1], text)) {
                open.pop();
            } else {
                open.push((at, part));
            }
        }
    }
    for (at, part) in open {
        let text = &mut parts[at][part];
        if text.contains(r"\left") {
            text.push_str(r" \right.");
        } else {
            text.insert_str(0, r"\left. ");
        }
    }
    parts.into_iter().map(|parts| parts.concat()).collect()
}

/// Adds the missing halves of pairs of `\left` and `\right`.
fn pair_delimiters(latex: &str) -> String {
    let count = |latex: &str| (re!(LEFT).count(latex), re!(RIGHT).count(latex));
    let (left, right) = count(latex);
    if left == right || latex.matches(r"\begin{array}").count() != latex.matches(r"\end{array}").count() {
        return latex.into();
    }
    // Those that are not known, or are written with a space, are not missing.
    for word in re!(r"\\(?:left|right)(?![a-zA-Z])").captures_all(latex) {
        let at = word.get(0).map_or(0, |m| m.start());
        if re!(EITHER).find_from(latex, at).is_none_or(|found| found.start != at) {
            return latex.into();
        }
    }
    let cuts = re!(r"&|\\\\|\\begin\{array\}\s*\{[a-zA-Z\s]*\}|\\end\{array\}");
    let nodes: Vec<&str> =
        split_keep(cuts, pyext::strip(latex)).into_iter().filter(|node| !node.is_empty()).map(pyext::strip).collect();
    let Some(mut arrays) = arrays(&nodes) else { return latex.into() };
    arrays.sort_by_key(|array| std::cmp::Reverse(array.inner.len()));
    let places = places(&nodes, &arrays);
    let has_text =
        |node: &str| !matches!(node, "&" | r"\\") && !node.contains(r"\begin{array}") && !node.contains(r"\end{array}");
    let mut out: Vec<String> = nodes.iter().map(|node| node.to_string()).collect();
    let mut done: Vec<Place> = Vec::new();
    for (at, place) in places.iter().enumerate().filter(|(at, _)| has_text(nodes[*at])) {
        if done.contains(place) {
            continue;
        }
        done.push(*place);
        let own: Vec<usize> = (at..places.len()).filter(|i| places[*i] == *place && has_text(nodes[*i])).collect();
        let counts = own.iter().map(|i| count(nodes[*i])).fold((0, 0), |sum, n| (sum.0 + n.0, sum.1 + n.1));
        if counts.0 != counts.1 {
            let texts: Vec<String> = own.iter().map(|i| out[*i].clone()).collect();
            for (i, text) in own.into_iter().zip(pair_up(&texts)) {
                out[i] = text;
            }
        }
    }
    out.concat()
}

/// `\big{(}` becomes `\big(`.
fn unwrap_sizes(latex: &str) -> String {
    let wrapped = re!(r"\\([bB]ig{1,2}[lmr]?) ?\{(\\rangle|\\langle|\\\{|\\\}|\\\||[()|\[\]])\}");
    let latex = wrapped.sub_with(latex, |found| {
        let (size, delimiter) = (&found[1], &found[2]);
        // As in Python, where one size was forgotten and some brackets keep
        // a backslash.
        match delimiter {
            r"\{" | r"\}" | r"\rangle" | r"\langle" if size == "Biggm" => found[0].into(),
            r"\rangle" | r"\langle" => format!(r"\{size}{delimiter} "),
            "[" | "]" if matches!(&size[1..], "iggm" | "iggl") => format!(r"\{size}\{delimiter}"),
            _ => format!(r"\{size}{delimiter}"),
        }
    });
    latex.replace(r"\bigtimes", r"\times")
}

/// Removes braces without a partner.
fn balance_braces(latex: &str) -> String {
    let mut open = Vec::new();
    let mut odd = Vec::new();
    let mut slashes = 0;
    for (at, c) in latex.char_indices() {
        match c {
            '\\' => {
                slashes += 1;
                continue;
            }
            '{' if slashes % 2 == 0 => open.push(at),
            '}' if slashes % 2 == 0 && open.pop().is_none() => odd.push(at),
            _ => {}
        }
        slashes = 0;
    }
    odd.extend(open);
    latex.char_indices().filter(|(at, _)| !odd.contains(at)).map(|(_, c)| c).collect()
}

pub fn repair(latex: &str) -> String {
    let latex = pair_delimiters(bare(latex));
    let twice = re!(r"_\s*\{([^{}]|\{[^{}]*\})*\}\s*_\s*\{([^{}]|\{[^{}]*\})*\}");
    let latex = twice.sub("", &latex).replace(r"\eqqcolon", "=:").replace(r"\coloneqq", ":=");
    balance_braces(&unwrap_sizes(&latex).replace('<', "< "))
}

pub fn add_brackets(latex: &str) -> String {
    let latex = pyext::strip(latex);
    let start = if latex.starts_with(r"\[") { "" } else { "\\[\n" };
    let whole = format!("{start}{latex}");
    if whole.ends_with(r"\]") { whole } else { whole + "\n\\]" }
}

/// One formula of several lines.
pub fn stack(lines: &[&str]) -> String {
    let tags: usize = lines.iter().map(|line| re!(r"\\tag\s*\{[^}]*\}").count(line)).sum();
    let mut out = String::from(r"\begin{array}{l} ");
    for line in lines {
        // A formula can only have one tag.
        if tags > 1 {
            out += &re!(r"\\tag\s*\{([^}]*)\}").sub_with(line, |tag| format!("({})", &tag[1]));
        } else {
            out += line;
        }
        out += r" \\ ";
    }
    out + r"\end{array}"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_halves() {
        assert_eq!(repair(r"\[ \left( a + b \]"), r"\left( \right. a + b");
        assert_eq!(repair(r"\left( a \right) \left[ b"), r"\left( a \right)\left[ \right. b");
        assert_eq!(
            repair(r"\begin{array}{l} \left\{ a \\ b \end{array}"),
            r"\begin{array}{l}\left\{ \right. a\\b\end{array}"
        );
        assert_eq!(repair(r"\left ( a"), r"\left ( a");
    }

    #[test]
    fn small_repairs() {
        assert_eq!(repair(r"\Big{(} x \biggl{[}"), r"\Big( x \biggl\[");
        assert_eq!(repair(r"x _{a} _{b} < {y}}"), r"x  <  {y}");
        assert_eq!(add_brackets("a"), "\\[\na\n\\]");
        assert_eq!(stack(&[r"a \tag{1}", r"b \tag{2}"]), r"\begin{array}{l} a (1) \\ b (2) \\ \end{array}");
    }
}
