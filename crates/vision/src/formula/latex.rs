//! Repairs LaTeX that the formula model wrote: the port of
//! `model/mfr/{post_process,utils}.py`.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};

use pyext::re;
use pyext::re::Captures;

/// What a reading of the model becomes.
pub fn repair(text: &str) -> String {
    let wrapped = re!(r"\\text\s*\{\s*([^}]*?[\x{4e00}-\x{9fff}]+[^}]*?)\s*\}");
    let text = wrapped.sub_with(text, |c| c[1].to_owned()).replace('"', "");
    fix(ftfy::fix_text_curly(&text))
}

/// With these, braces in the source may not be the groups of the result.
const UNCLEAR_GROUPS: [&str; 4] = [r"\verb", "%", "def", "command"];

const DELIMITER_SIGNS: &str = "()[]|/.<>⌊⌋⌈⌉⟨⟩⟮⟯⎰⎱";
const DELIMITER_WORDS: [&str; 39] = [
    "langle",
    "rangle",
    "lang",
    "rang",
    "lfloor",
    "rfloor",
    "lceil",
    "rceil",
    "lvert",
    "rvert",
    "lVert",
    "rVert",
    "vert",
    "Vert",
    "backslash",
    "lbrace",
    "rbrace",
    "lbrack",
    "rbrack",
    "lparen",
    "rparen",
    "lt",
    "gt",
    "uparrow",
    "downarrow",
    "updownarrow",
    "Uparrow",
    "Downarrow",
    "Updownarrow",
    "uarr",
    "uArr",
    "Uarr",
    "darr",
    "dArr",
    "Darr",
    "lgroup",
    "rgroup",
    "lmoustache",
    "rmoustache",
];

const LOWER_GREEK: [&str; 31] = [
    "alpha",
    "beta",
    "gamma",
    "delta",
    "epsilon",
    "varepsilon",
    "zeta",
    "eta",
    "theta",
    "vartheta",
    "iota",
    "kappa",
    "varkappa",
    "lambda",
    "mu",
    "nu",
    "xi",
    "omicron",
    "pi",
    "varpi",
    "rho",
    "varrho",
    "sigma",
    "varsigma",
    "tau",
    "upsilon",
    "phi",
    "varphi",
    "chi",
    "psi",
    "omega",
];
const UPPER_GREEK: [&str; 11] =
    ["Gamma", "Delta", "Theta", "Lambda", "Xi", "Pi", "Sigma", "Upsilon", "Phi", "Psi", "Omega"];

/// Environments that viewers know.
const ENVIRONMENTS: [&str; 12] = [
    "array", "matrix", "pmatrix", "bmatrix", "vmatrix", "Bmatrix", "Vmatrix", "cases", "aligned", "gathered", "align",
    "align*",
];

fn circled(what: &str) -> Option<char> {
    let after = |first: char, n: u32| char::from_u32(first as u32 + n);
    Some(match what {
        "0" => '⓪',
        // the model writes this for a circle with a dot
        "c" => '⊙',
        "<" => '⧀',
        ">" => '⧁',
        "=" => '⊜',
        "+" => '⊕',
        "-" => '⊖',
        _ => match what.as_bytes() {
            [c @ b'A'..=b'Z'] => after('Ⓐ', u32::from(c - b'A'))?,
            [c @ b'a'..=b'z'] => after('ⓐ', u32::from(c - b'a'))?,
            [b'0', ..] => return None,
            _ => after('①', what.parse::<u32>().ok().filter(|n| (1..=20).contains(n))? - 1)?,
        },
    })
}

/// Commands that viewers do not know, and what to write in their place.
fn command(name: &str) -> &str {
    match name {
        r"\textell" => r"\ell",
        r"\dag" => r"\dagger",
        r"\ddag" => r"\ddagger",
        r"\Tilde" => r"\tilde",
        r"\hdots" => r"\cdots",
        r"\pounds" => "£",
        r"\textcent" => "¢",
        r"\copyright" => "©",
        r"\P" => "¶",
        r"\l" => "ł",
        r"\Bar" => r"\bar",
        r"\Breve" => r"\breve",
        r"\Dot" => r"\dot",
        r"\Chi" => "Χ",
        r"\textmu" => "µ",
        r"\textoneoldstyle" => "1",
        r"\sp" => "^",
        r"\sb" => "_",
        r"\precneq" => "⪱",
        r"\succneq" => "⪲",
        r"\textlangle" => "⟨",
        r"\textrangle" => "⟩",
        r"\textbar" => "|",
        r"\textless" => "<",
        r"\textgreater" => ">",
        r"\llangle" => r"\langle\!\langle",
        r"\rrangle" => r"\rangle\!\rangle",
        r"\textellipsis" => "…",
        r"\textquotedblleft" => "“",
        r"\textquotedblright" => "”",
        r"\slash" => "/",
        r"\eqno" => r"\quad",
        r"\relax" | r"\theequation" => "{}",
        r"\up" | r"\/" => " ",
        r"\operatornamewithlimits" => r"\operatorname*",
        r"\bigtimes" => r"\mathop{\times}",
        r"\em" | r"\normalfont" | r"\displaylimits" | r"\textsc" => "",
        _ => name,
    }
}

/// The usual command for one that starts with `\up` or `\Up`.
fn upright(name: &str) -> String {
    match name {
        r"\uppartial" => return r"\partial".into(),
        r"\upmathfrak" => return r"\mathfrak".into(),
        r"\upint" => return "⨛".into(),
        r"\upmodels" => return "⫫".into(),
        _ => {}
    }
    if let Some(rest) = name.strip_prefix(r"\up") {
        if rest.len() == 1 {
            return format!(r"\mathrm{{{rest}}}");
        }
        if LOWER_GREEK.contains(&rest) || UPPER_GREEK.contains(&rest) {
            return format!(r"\{rest}");
        }
    }
    if let Some(rest) = name.strip_prefix(r"\Up")
        && let Some(greek) = UPPER_GREEK.iter().find(|g| g.to_ascii_lowercase() == rest)
    {
        return format!(r"\{greek}");
    }
    name.into()
}

/// Whether an odd number of backslashes stands before a place.
fn is_escaped(text: &str, at: usize) -> bool {
    text.as_bytes()[..at].iter().rev().take_while(|c| **c == b'\\').count() % 2 == 1
}

fn skip_space(text: &str, at: usize) -> usize {
    at + text.as_bytes()[at..].iter().take_while(|c| b" \t\r\n".contains(c)).count()
}

fn has_script(text: &str, at: usize) -> bool {
    text.as_bytes().get(skip_space(text, at)).is_some_and(|c| b"^_'".contains(c))
}

fn letters(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_alphabetic).count()
}

/// The end of the delimiter after a command, if there is one.
fn delimiter_end(text: &str, at: usize) -> Option<usize> {
    let at = skip_space(text, at);
    let rest = &text[at..];
    let first = rest.chars().next()?;
    if first != '\\' {
        return DELIMITER_SIGNS.contains(first).then(|| at + first.len_utf8());
    }
    let n = letters(&rest[1..]);
    if n > 0 {
        return DELIMITER_WORDS.contains(&&rest[1..=n]).then_some(at + 1 + n);
    }
    rest[1..].starts_with(['{', '}', '|']).then_some(at + 2)
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Middle,
    Right,
}

/// `\left`, `\middle` or `\right`, with its delimiter if it has one.
#[derive(Clone, Copy)]
struct Mark {
    side: Side,
    at: usize,
    end: usize,
    has_sign: bool,
}

impl Mark {
    fn read(text: &str, at: usize) -> Option<Self> {
        let rest = text[at..].strip_prefix('\\')?;
        let n = letters(rest);
        let side = match &rest[..n] {
            "left" => Side::Left,
            "middle" => Side::Middle,
            "right" => Side::Right,
            _ => return None,
        };
        if is_escaped(text, at) {
            return None;
        }
        let sign = delimiter_end(text, at + 1 + n);
        Some(Self { side, at, end: sign.unwrap_or(at + 1 + n), has_sign: sign.is_some() })
    }

    fn all(text: &str) -> Vec<Self> {
        let mut out: Vec<Self> = Vec::new();
        let mut from = 0;
        while let Some(at) = text[from..].find('\\').map(|i| from + i) {
            let mark = Self::read(text, at);
            from = mark.map_or(at + 1, |m| m.end);
            out.extend(mark);
        }
        out
    }

    /// The end of the command without its delimiter.
    fn name_end(&self) -> usize {
        self.at
            + match self.side {
                Side::Left => r"\left".len(),
                Side::Middle => r"\middle".len(),
                Side::Right => r"\right".len(),
            }
    }

    /// Whether its delimiter is the invisible one.
    fn is_empty(&self, text: &str) -> bool {
        self.has_sign && text.as_bytes()[self.end - 1] == b'.'
    }
}

/// Changes to a formula, by places in the text as it was.
struct Edits<'t> {
    text: &'t str,
    removed: Vec<bool>,
    inserted: BTreeMap<usize, Vec<&'t str>>,
    /// Where a script needs an empty base.
    bases: HashSet<usize>,
}

impl<'t> Edits<'t> {
    fn new(text: &'t str) -> Self {
        Self { text, removed: vec![false; text.len()], inserted: BTreeMap::new(), bases: HashSet::new() }
    }

    fn remove(&mut self, from: usize, to: usize) {
        self.removed[from..to].fill(true);
    }

    /// Takes a command away and leaves its delimiter if one can see it.
    fn strip(&mut self, mark: &Mark) {
        self.remove(mark.at, mark.name_end());
        if mark.is_empty(self.text) {
            self.remove(mark.end - 1, mark.end);
            if has_script(self.text, mark.end) {
                self.bases.insert(mark.at);
            }
        }
    }

    fn apply(self) -> String {
        if self.inserted.is_empty() && !self.removed.contains(&true) {
            return self.text.into();
        }
        let mut out = String::with_capacity(self.text.len() + 8);
        let mut is_seam = false;
        for (at, c) in self.text.char_indices() {
            if let Some(parts) = self.inserted.get(&at) {
                out.extend(parts.iter().copied());
                is_seam = true;
            }
            if self.bases.contains(&at) {
                out += "{}";
            }
            if self.removed[at] {
                is_seam = true;
                continue;
            }
            if is_seam && c.is_ascii_alphabetic() {
                let word = out.bytes().rev().take_while(u8::is_ascii_alphabetic).count();
                if word > 0 && is_escaped(&out, out.len() - word) {
                    out.push(' ');
                }
            }
            out.push(c);
            is_seam = false;
        }
        out.extend(self.inserted.get(&self.text.len()).into_iter().flatten().copied());
        out
    }
}

/// Takes `\left` and `\right` away where they do not match.
fn drop_marks(text: &str) -> String {
    let mut edits = Edits::new(text);
    let mut open = 0usize;
    for mark in Mark::all(text) {
        match mark.side {
            Side::Left => open += 1,
            Side::Right => open = open.saturating_sub(1),
            Side::Middle if open == 0 => continue,
            Side::Middle => {}
        }
        let whole = mark.is_empty(text) && !text[mark.at..mark.end].contains('\n');
        if whole && has_script(text, mark.end) {
            edits.bases.insert(mark.at);
        }
        edits.remove(mark.at, if whole { mark.end } else { mark.name_end() });
    }
    edits.apply()
}

fn fix_left_right(text: String) -> String {
    let mut balance = 0;
    for mark in Mark::all(&text) {
        match mark.side {
            Side::Left => balance += 1,
            Side::Right => balance -= 1,
            Side::Middle => continue,
        }
        if balance < 0 && pyext::lstrip(&text).starts_with(r"\begin{") {
            return drop_marks(&text);
        }
    }
    if balance != 0 { drop_marks(&text) } else { pair_marks(&text) }
}

struct Pair {
    left: Mark,
    depth: usize,
    parent: Option<usize>,
    /// The right mark and the depth of the braces there.
    right: Option<(Mark, usize)>,
    middles: Vec<Mark>,
    crosses: bool,
}

/// The brace that closes the group around a place at this depth.
fn group_end(text: &str, from: usize, depth: usize) -> Option<usize> {
    if depth == 0 {
        return None;
    }
    let mut now = depth;
    for (i, c) in text.bytes().enumerate().skip(from) {
        if c == b'{' && !is_escaped(text, i) {
            now += 1;
        } else if c == b'}' && !is_escaped(text, i) {
            now -= 1;
            if now < depth {
                return Some(i);
            }
        }
    }
    None
}

/// The pairs of a formula, and whether all its braces are closed.
fn find_pairs(text: &str, are_groups_clear: bool) -> (Vec<Pair>, bool) {
    let mut braces: Vec<usize> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut pairs: Vec<Pair> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let c = text.as_bytes()[i];
        if c == b'\\'
            && let Some(mark) = Mark::read(text, i)
        {
            match mark.side {
                Side::Left => {
                    let parent = open.last().copied();
                    open.push(pairs.len());
                    let depth = braces.len();
                    pairs.push(Pair { left: mark, depth, parent, right: None, middles: vec![], crosses: false });
                }
                Side::Middle => {
                    if let Some(at) = open.last() {
                        pairs[*at].middles.push(mark);
                    }
                }
                Side::Right => {
                    if let Some(at) = open.pop() {
                        let pair = &mut pairs[at];
                        pair.right = Some((mark, braces.len()));
                        // Two groups side by side have the same depth.
                        let is_later = braces.last().is_some_and(|b| *b > pair.left.at);
                        pair.crosses |= are_groups_clear && pair.depth == braces.len() && is_later;
                    }
                }
            }
            i = mark.end;
            continue;
        }
        match c {
            b'{' if !is_escaped(text, i) => braces.push(i),
            b'}' if !braces.is_empty() && !is_escaped(text, i) => {
                braces.pop();
            }
            b'&' if !open.is_empty() && !is_escaped(text, i) => {
                let begin = text[..i].rfind(r"\begin{");
                for at in &open {
                    let pair = &mut pairs[*at];
                    let is_same = pair.depth == braces.len() && begin.is_some_and(|b| b < pair.left.at);
                    pair.crosses |= pair.depth > braces.len() || is_same;
                }
            }
            _ => {}
        }
        i += 1;
    }
    (pairs, braces.is_empty())
}

/// Moves or removes marks whose two sides are in different groups.
fn pair_marks(text: &str) -> String {
    let are_groups_clear = !UNCLEAR_GROUPS.iter().any(|m| text.contains(m));
    let (mut pairs, are_closed) = find_pairs(text, are_groups_clear);
    let mut closes: Vec<Option<usize>> = vec![None; pairs.len()];
    let mut moves: Vec<(usize, usize, usize)> = Vec::new();
    let mut edits = Edits::new(text);
    for i in 0..pairs.len() {
        let Some((right, right_depth)) = pairs[i].right else { continue };
        let inner = &text[pairs[i].left.end..right.at];
        if are_groups_clear && inner.matches(r"\begin{").count() != inner.matches(r"\end{").count() {
            pairs[i].crosses = true;
        }
        let pair = &pairs[i];
        if pair.depth == right_depth && !pair.crosses {
            closes[i] = Some(right.at);
            continue;
        }
        let end = group_end(text, pair.left.at, pair.depth);
        let is_nested = pair.depth == 0 && right_depth > 0 && right.has_sign && are_closed;
        if end.is_none() && !pair.crosses && !is_nested {
            continue;
        }
        let is_script_next = has_script(text, right.end);
        let is_seen = right.has_sign && !right.is_empty(text);
        let mut target = match end {
            Some(end) if !(is_nested || pair.crosses || is_script_next && is_seen) => end,
            _ => {
                edits.strip(&pair.left);
                edits.strip(&right);
                pair.middles.iter().for_each(|m| edits.strip(m));
                continue;
            }
        };
        if is_script_next {
            edits.bases.insert(right.at);
        }
        let mut ancestor = pair.parent;
        while let Some(a) = ancestor {
            for place in closes[a].into_iter().chain(pairs[a].middles.iter().map(|m| m.at)) {
                if pair.left.at < place && place < target {
                    target = place;
                }
            }
            ancestor = pairs[a].parent;
        }
        if target > right.at {
            let later = pairs[i + 1..].iter().take_while(|p| p.left.at < target);
            if let Some(next) = later.into_iter().find(|p| p.left.at > right.at && p.depth == pair.depth) {
                target = next.left.at;
            }
        }
        moves.push((right.at, right.end, target));
        closes[i] = Some(target);
        pair.middles.iter().filter(|m| m.at >= target).for_each(|m| edits.strip(m));
    }
    moves.sort_unstable();
    for (from, to, target) in moves {
        edits.remove(from, to);
        edits.inserted.entry(target).or_default().push(&text[from..to]);
    }
    edits.apply()
}

fn names<'t>(found: Vec<Captures<'t>>, group: usize) -> Vec<&'t str> {
    let mut out: Vec<&str> = found.iter().map(|c| c.get(group).expect("the group is part of it").as_str()).collect();
    out.sort_unstable();
    out
}

/// Adds environments' missing begins and ends at the ends of the formula.
fn fix_environments(mut s: String) -> String {
    if !s.contains(r"\begin{") && !s.contains(r"\end{") {
        return s;
    }
    const ALIGNED: &str = r"\begin{aligned}";
    // The last end may have the name of an inner environment.
    if s.starts_with(ALIGNED)
        && !s.contains(r"\end{aligned}")
        && let Some(end) = re!(r"\\end\{([a-zA-Z*]+)\}(?=[.,;]?\s*$)").captures(&s)
        && ENVIRONMENTS.contains(&&end[1])
    {
        let end = end.get(0).expect("a match has a range").range();
        let inner = s.get(ALIGNED.len()..end.start).unwrap_or_default();
        let begins = names(re!(r"\\begin\{([^{}]+)\}").captures_all(inner), 1);
        if begins == names(re!(r"\\end\{([^{}]+)\}").captures_all(inner), 1) {
            s.replace_range(end, r"\end{aligned}");
        }
    }
    let mut open: Vec<String> = Vec::new();
    let mut unopened: Vec<String> = Vec::new();
    for c in re!(r"\\(begin|end)\{([a-zA-Z*]+)\}").captures_all(&s) {
        if &c[1] == "begin" {
            open.push(c[2].into());
        } else if let Some(last) = open.pop() {
            if last != c[2] {
                return s;
            }
        } else {
            unopened.push(c[2].into());
        }
    }
    if open.iter().chain(&unopened).any(|e| !ENVIRONMENTS.contains(&e.as_str())) {
        return s;
    }
    let mut out = String::new();
    for name in unopened.iter().rev() {
        let begin = format!(r"\begin{{{name}}}");
        let columns = s.split_once(&format!("{begin}{{")).and_then(|(_, rest)| rest.split_once('}'));
        out += &begin;
        match columns {
            Some((columns, _)) => out += &format!("{{{columns}}}"),
            None if name == "array" => out += "{c}",
            None => {}
        }
        out.push(' ');
    }
    out += &s;
    for name in open.iter().rev() {
        out += &format!(r" \end{{{name}}}");
    }
    out
}

fn without_commands(s: &str) -> Cow<'_, str> {
    re!(r"\\.").sub("", s)
}

/// Removes or adds a brace where one is missing in a cell of an alignment,
/// or in a formula without one.
fn fix_braces(s: String) -> String {
    let begins = s.matches(r"\begin{").count();
    if begins > 1 || begins != s.matches(r"\end{").count() || s.contains(r"\substack") {
        return s;
    }
    let plain = without_commands(&s);
    let count = |text: &str, c: char| text.matches(c).count();
    let (opened, closed) = (count(&plain, '{'), count(&plain, '}'));
    if plain.contains('%') {
        return s;
    }
    if begins == 0 && opened == closed {
        if count(&plain, '&') == 1 && !s.contains(r"\begin") {
            let before = plain.split('&').next().unwrap_or_default();
            if count(before, '{') == count(before, '}') {
                return re!(r"(?<!\\)\\(q?quad)\s*&").sub_with(&s, |c| format!(r"\{} ", &c[1])).into_owned();
            }
        }
        return s;
    }
    let found = re!(r"(?s)\\begin\{(array|aligned|align\*?)\}(.*?)\\end\{\1\}").captures(&s);
    let body = if let Some(c) = &found {
        let whole = c.get(0).expect("a match has a range").range();
        if opened == closed && (whole != (0..s.len()) || group_end(&s, 0, 1).is_none()) {
            return s;
        }
        c.get(2).expect("the body is part of it").range()
    } else if begins == 0 && opened.abs_diff(closed) == 1 {
        0..s.len()
    } else {
        return s;
    };
    let mut out = s[..body.start].to_owned();
    let mut from = body.start;
    let cuts = if found.is_some() { re!(r"\\\\|(?<!\\)&").captures_all(&s[body.clone()]) } else { vec![] };
    let cuts = cuts.iter().map(|c| c.get(0).expect("a match has a range").range());
    let the_end = std::iter::once(body.end..body.end);
    for cut in cuts.map(|r| body.start + r.start..body.start + r.end).chain(the_end) {
        out += &fix_cell(&s[from..cut.start]);
        out += &s[cut.clone()];
        from = cut.end;
    }
    out + &s[body.end..]
}

fn fix_cell(cell: &str) -> Cow<'_, str> {
    let mut depth = 0usize;
    let mut extra = Vec::new();
    for c in re!(r"\\.|[{}]").captures_all(cell) {
        match &c[0] {
            "{" => depth += 1,
            "}" if depth > 0 => depth -= 1,
            "}" => extra.push(c.get(0).expect("a match has a range").start()),
            _ => {}
        }
    }
    match (depth, &extra[..]) {
        (1, []) => format!("{cell}}}").into(),
        (0, [at]) => format!("{}{}", &cell[..*at], &cell[at + 1..]).into(),
        _ => cell.into(),
    }
}

/// An argument of a command that takes two, as far as it can be told.
macro_rules! script {
    () => {
        r"\s*(?:[A-Za-z0-9|]|\\[A-Za-z]+|\{(?:[^{}]|\{[^{}]*\})*\})\s*"
    };
}

/// `fix_pp_formulanet_latex`
fn fix(mut s: String) -> String {
    if s.contains(r"\verb") {
        return s;
    }
    // `s = re.sub(...)`; most expressions do not match most formulas
    macro_rules! sub {
        ($pattern:expr, $new:expr) => {
            if let Cow::Owned(new) = re!($pattern).sub_with(&s, $new) {
                s = new;
            }
        };
    }
    sub!(r"\\\\|\\(?:text)?circled\s*\{\s*([0-9]{1,2}|[A-Za-z<>=+-])\s*\}", |c| {
        let sign = c.get(1).and_then(|what| circled(what.as_str()));
        sign.map_or_else(|| c[0].to_owned(), String::from)
    });
    sub!(r"\\\\|\\(?:text)?circled(?=\s*\{)", |c| if &c[0] == r"\\" { r"\\".into() } else { String::new() });
    sub!(r"\\\\|\\[A-Za-z]+|\\/", |c| command(&c[0]).into());
    // variables that stick to a command
    sub!(r"(?<!\\)\\(q?quad|in|to|sup|inf|partial)(?=[A-Z]+(?![A-Za-z]))", |c| format!(r"\{} ", &c[1]));
    sub!(r"(?<!\\)\\(pi|rangle|q?quad|otimes|Rightarrow)(?=[a-z]{2}(?![A-Za-z]))", |c| format!(r"\{} ", &c[1]));
    sub!(r"(?<!\\)\\(left|right)\\((?:left|right)arrows)(?![A-Za-z])", |c| format!(r"\{}{}", &c[1], &c[2]));
    if s.contains(r"\aftergroup") {
        sub!(r"(?<!\\)\\(?:mathclose\s*\\bgroup|tgroup)(?=\s*(?:\\left\b|[+-]))", |_| " ".into());
        sub!(r"(?<!\\)\\aftergroup(?:\s*\\egroup(?=\s*\\right\b)|(?=\s*[+-]))", |_| " ".into());
    }
    if s.contains(r"\begin{array}") {
        sub!(r"\\hline(?=[a-zA-Z][(_^&\s])", |_| r"\hline ".into());
    }
    sub!(r"(?<!\\)\\(?=[\x{4e00}-\x{9fff}\x{fffd}])", |_| String::new());
    let are_groups_clear = !UNCLEAR_GROUPS.iter().any(|m| s.contains(m));
    if are_groups_clear {
        sub!(r"(?<![\\A-Za-z])\\([Bw])(?=\s*[}(])", |c| c[1].into());
        sub!(r"(?<!\\)\\\^(?=\s*\{[^{}]*\}\s*_\s*\{)", |_| "^".into());
    }
    sub!(r"(?<!\\)\\xleftrightarrow(?=\s*\{)", |_| r"\mathop{\longleftrightarrow}\limits^".into());
    sub!(r"(?<!\\)\\textsuperscript\s*(\{[^{}]*\})", |c| format!("{{{{}}^{}}}", &c[1]));
    sub!(r"(?<!\\)\\(?:kern\s*[-+]?\s*\\nulldelimiterspace(?![A-Za-z])|hspace\*\s*(?=\\text\b))", |_| " ".into());
    sub!(r"(?<!\\)\\big\s+\\(wedge|vee|cup|cap)(?![a-zA-Z])", |c| format!(r"\big{}", &c[1]));
    if s.matches(r"\atop").count() > 1 {
        sub!(r"(?<!\\)(\\bigl\s*[\[(])(\s*\w+\s*\\atop\s+\w+\s*)(\\bigr\s*[\])])", |c| {
            format!("{}{{{}}}{}", &c[1], &c[2], &c[3])
        });
    }
    sub!(r"(?<!\\)(\\text(?:rm|tt|it)?\s*\{[^{}$\\]*)\\acute\s*\{\s*([A-Za-z])\s*\}", |c| {
        format!(r"{}\'{{{}}}", &c[1], &c[2])
    });
    sub!(r"(?<!\\)\\text(rm|tt|it|bf)(?=\s*\{(?:\s*(?:\\tiny\s*)?\\[A-Za-z]+\s*\}|[^{}$\\]*[_^]\s*\{))", |c| format!(
        r"\math{}",
        &c[1]
    ));
    sub!(
        r"(?<!\\)\\text\s*(\{[\s()\d.+-]*\\(?:[A-Za-z]+\s*=|times\b)[\s()\d.+-]*(?:\^\s*\{\s*[+-]?\d+\s*\})?\s*\})",
        |c| c[1].into()
    );
    sub!(r"(?<!\\)([_^]|\\[bB]igg?)\s+\1(?![A-Za-z])", |c| c[1].into());
    // two scripts of one kind: the second gets an empty base
    sub!(
        concat!(r"(?<!\\)([_^])(", script!(), r"(?:(?!\1)[_^]", script!(), r")?(?:\\sf\s*)?)(?=\1", script!(), ")"),
        |c| format!("{}{}{{}}", &c[1], &c[2])
    );
    // brackets after a line break that are no distance
    sub!(r"(?<!\\)\\\\(?=\[[^\[\]\n()_^=;]*[()_^=;][^\[\]\n]*\])", |_| r"\\{}".into());
    sub!(r"(?<!\\)\\\\(?=\[\s*(?:[a-zA-Z]\s*\]\s*(?:,?\s*&|[_^])|[+-]?\d+\s*,\s*[+-]?\d+\s*\]))", |_| r"\\{}".into());
    s = fix_braces(s);
    if are_groups_clear && (s.contains("frac") || s.contains(r"\stackrel")) {
        let plain = without_commands(&s);
        if plain.matches('{').count() == plain.matches('}').count() {
            // a fraction with one argument is just that
            let whole = &s;
            let new = re!(r"(?<!\\)\\(?:[dt]?frac|stackrel)\s*\{").sub_with(whole, |c| {
                let at = c.get(0).expect("a match has a range").end();
                let Some(end) = group_end(whole, at, 1) else { return c[0].into() };
                let next = whole.as_bytes().get(skip_space(whole, end + 1));
                if next.is_none_or(|c| *c == b'}') { "{".into() } else { c[0].into() }
            });
            if let Cow::Owned(new) = new {
                s = new;
            }
        }
    }
    s = fix_environments(fix_left_right(s));
    sub!(r"\\mathring(?!\s*\{)\s*(\\mathrm\s*\{[^{}]*\})", |c| format!(r"\mathring{{{}}}", &c[1]));
    if s.contains(r"\up") || s.contains(r"\Up") {
        sub!(r"\\\\|\\[uU]p[A-Za-z]+", |c| upright(&c[0]));
    }
    sub!(
        r"\\(?:lefteqn|boldmath|ensuremath|centering|textsubscript|sides|textsl|emph|protect|null)(?![a-zA-Z])",
        |_| String::new()
    );
    s
}
