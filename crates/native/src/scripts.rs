//! Which characters of a line are raised or lowered: the port of
//! `_script_geometry.py` and `inline/scripts.py`.

use std::collections::{BTreeSet, HashMap};

use docvortex_core::{rule_text, scripts};

use crate::evidence::{compact, ordered};
use crate::geom::{self, BBox, Size};
use crate::model::{Char, Line, Rule};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Body,
    Raised,
    Lowered,
}
use Role::{Body, Lowered, Raised};

/// A raised or lowered part of a line.
#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    /// Start and end in characters of the line's text.
    pub start: usize,
    pub end: usize,
    pub is_raised: bool,
    pub bbox: BBox,
    /// How many letters and digits on the baseline are around it.
    pub body_count: usize,
    pub is_in_formula: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScriptLine {
    pub bbox: BBox,
    /// See [`compact`].
    pub text: String,
    pub scripts: Vec<Script>,
    pub source: i64,
    pub angle: i32,
}

/// A character as seen with its line turned upright.
struct Glyph<'a> {
    char: &'a Char,
    bbox: BBox,
    tight: Option<BBox>,
    origin: Option<[f64; 2]>,
}

fn is_ideograph(c: char) -> bool {
    matches!(u32::from(c), 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x3040..=0x30ff | 0xac00..=0xd7af)
}

/// Characters with GREEK or MATHEMATICAL in their name that are no letters.
fn is_named_mathematical(c: char) -> bool {
    matches!(u32::from(c),
        0x342..=0x345 | 0x375 | 0x37e | 0x384..=0x385 | 0x387 | 0x3f6 | 0x1f88..=0x1f8f | 0x1f98..=0x1f9f
        | 0x1fa8..=0x1faf | 0x1fbc..=0x1fbd | 0x1fbf..=0x1fc1 | 0x1fcc..=0x1fcf | 0x1fdd..=0x1fdf | 0x1fed..=0x1fef
        | 0x1ffc..=0x1ffe | 0x205f | 0x2129 | 0x2719..=0x271a | 0x27cb | 0x27cd | 0x27e6..=0x27ef
        | 0x10140..=0x1018d | 0x101a0 | 0x1d200..=0x1d245 | 0x1d6c1 | 0x1d6db | 0x1d6fb | 0x1d715 | 0x1d735
        | 0x1d74f | 0x1d76f | 0x1d789 | 0x1d7a9 | 0x1d7c3 | 0x1d7ce..=0x1d7ff | 0x1ee00..=0x1ee03
        | 0x1ee05..=0x1ee1f | 0x1ee21..=0x1ee22 | 0x1ee24 | 0x1ee27 | 0x1ee29..=0x1ee32 | 0x1ee34..=0x1ee37
        | 0x1ee39 | 0x1ee3b | 0x1ee42 | 0x1ee47 | 0x1ee49 | 0x1ee4b | 0x1ee4d..=0x1ee4f | 0x1ee51..=0x1ee52
        | 0x1ee54 | 0x1ee57 | 0x1ee59 | 0x1ee5b | 0x1ee5d | 0x1ee5f | 0x1ee61..=0x1ee62 | 0x1ee64
        | 0x1ee67..=0x1ee6a | 0x1ee6c..=0x1ee72 | 0x1ee74..=0x1ee77 | 0x1ee79..=0x1ee7c | 0x1ee7e
        | 0x1ee80..=0x1ee89 | 0x1ee8b..=0x1ee9b | 0x1eea1..=0x1eea3 | 0x1eea5..=0x1eea9 | 0x1eeab..=0x1eebb
        | 0x1eef0..=0x1eef1 | 0x1f7a1..=0x1f7a7 | 0x1fbbb)
}

/// A letter or digit that a formula may have as a name.
fn is_symbol(text: &str) -> bool {
    let mut chars = text.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else { return false };
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    !is_ideograph(c)
        && (matches!(c, '０'..='９' | '∆')
            || is_named_mathematical(c)
            || matches!(pyext::category(c), "Lu" | "Ll" | "Lm"))
}

fn is_connector(text: &str) -> bool {
    matches!(text, "^" | "_" | "ˆ" | "~")
}

fn is_sign(text: &str) -> bool {
    matches!(text, "+" | "-" | "−" | "–" | "⁻" | "⁺")
}

fn is_author_mark(text: &str) -> bool {
    matches!(text, "*" | "†" | "‡" | "∗")
}

fn is_alnum(text: &str) -> bool {
    pyext::all(text, pyext::is_alnum)
}

fn is_blank(text: &str) -> bool {
    pyext::all(text, pyext::is_space)
}

/// What the shared classifier needs to know of a text.
fn flags(text: &str) -> u32 {
    let mut chars = text.chars();
    let single = chars.next().filter(|_| chars.next().is_none());
    let is_local =
        single.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '０'..='９' | 'Ａ'..='Ｚ' | 'ａ'..='ｚ'));
    let bits = [
        is_blank(text),
        matches!(text, "\r" | "\n"),
        is_alnum(text),
        pyext::all(text, pyext::is_decimal),
        is_local,
        matches!(text, "/" | "⁄"),
        matches!(text, "," | "，" | "-" | "–" | "—"),
    ];
    bits.iter().enumerate().map(|(i, bit)| u32::from(*bit) << i).sum()
}

/// The box if it is not empty.
fn solid(b: BBox) -> Option<BBox> {
    (b.iter().all(|v| v.is_finite()) && b[2] > b[0] && b[3] > b[1]).then_some(b)
}

fn turn(point: [f64; 2], size: Size, angle: i32) -> [f64; 2] {
    let ([x, y], [w, h]) = (point, size);
    match angle {
        270 => [h - y, x],
        90 => [y, w - x],
        180 => [w - x, h - y],
        _ => point,
    }
}

/// Characters that stand side by side.
struct Run<'a, 'c>(&'a [Glyph<'c>]);

impl<'c> Run<'_, 'c> {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn text(&self, i: usize) -> &'c str {
        &self.0[i].char.text
    }

    fn is_symbol(&self, i: usize) -> bool {
        is_symbol(self.text(i))
    }

    /// The baseline.
    fn base(&self, i: usize) -> Option<f64> {
        self.0[i].origin.map(|p| p[1])
    }

    fn height(&self, i: usize) -> f64 {
        self.0[i].tight.map_or(0.0, |b| geom::height(&b).max(0.0))
    }

    fn is_valid(&self, i: usize) -> bool {
        let glyph = &self.0[i];
        !is_blank(&glyph.char.text) && glyph.tight.and_then(solid).is_some() && glyph.origin.is_some()
    }

    fn records(&self, with_fonts: bool) -> Vec<scripts::Record> {
        let mut fonts = HashMap::new();
        let record = |i: usize| {
            let glyph = &self.0[i];
            let font = &glyph.char.font;
            let name = font.signature.as_ref().filter(|_| with_fonts);
            let next = fonts.len() as i64;
            let id = name.map_or(-1, |s| *fonts.entry((s.name.as_str(), font.flags, font.weight)).or_insert(next));
            let bits = flags(&glyph.char.text) | u32::from(self.is_valid(i)) << 8;
            (solid(glyph.bbox).unwrap_or_default(), glyph.tight.and_then(solid), glyph.origin, bits, id)
        };
        (0..self.len()).map(record).collect()
    }

    fn classify(&self) -> Vec<Role> {
        let roles = scripts::classify(self.records(true)).unwrap_or_default();
        let mut roles: Vec<Role> = roles.iter().map(|r| [Body, Raised, Lowered][usize::from(*r)]).collect();
        roles.resize(self.len(), Body);
        roles
    }

    /// Raised digits that cite a note.
    fn raised_numbers(&self, roles: &[Role]) -> BTreeSet<usize> {
        let codes: Vec<u8> = roles.iter().map(|r| *r as u8).collect();
        let found = scripts::numeric_indices(self.records(false), &codes);
        found.into_iter().filter(|i| roles[*i] == Raised).collect()
    }

    /// Pairs of one raised and one lowered character over each other.
    fn pairs(&self, roles: &[Role]) -> HashMap<usize, Role> {
        let visible: Vec<usize> = (0..self.len()).filter(|i| self.0[*i].char.is_visible()).collect();
        let shape = |i: usize| {
            let glyph = &self.0[i];
            let bbox = glyph.tight.and_then(solid)?;
            (self.is_valid(i) && is_alnum(self.text(i))).then_some((bbox, glyph.origin?[1]))
        };
        let mut found = HashMap::new();
        for (at, three) in visible.windows(3).enumerate() {
            let &[base, first, second] = three else { unreachable!() };
            let (Some((body, line)), Some((a, a_line)), Some((b, b_line))) = (shape(base), shape(first), shape(second))
            else {
                continue;
            };
            if roles[base] != Body || !matches!((roles[first], roles[second]), (Raised, Lowered) | (Lowered, Raised)) {
                continue;
            }
            let scale = geom::height(&body);
            if geom::height(&a) > 0.8 * scale || geom::height(&b) > 0.8 * scale {
                continue;
            }
            let common = a[2].min(b[2]) - a[0].max(b[0]);
            if common < 0.5 * geom::width(&a).min(geom::width(&b)) {
                continue;
            }
            let is_apart = |(bbox, y): (BBox, f64)| {
                let gap = bbox[0] - body[2];
                !(-0.15 * scale <= gap && gap <= 0.5 * scale)
                    || (y - line).abs() < 0.15 * scale
                    || (y - line).abs() > scale
            };
            if is_apart((a, a_line)) || is_apart((b, b_line)) || (a_line - line) * (b_line - line) >= 0.0 {
                continue;
            }
            // More small letters after it make it a longer index.
            if let Some((next, next_line)) = visible.get(at + 3).and_then(|i| shape(*i))
                && geom::height(&next) <= 0.8 * scale
                && (next_line - b_line).abs() <= 0.15 * scale
                && (-0.15 * scale..=0.5 * scale).contains(&(next[0] - b[2]))
            {
                continue;
            }
            found.insert(first, roles[first]);
            found.insert(second, roles[second]);
        }
        found
    }

    /// Runs of letters, digits and connectors.
    fn tokens(&self) -> Vec<Vec<usize>> {
        let is_part = |i: &usize| self.is_symbol(*i) || is_connector(self.text(*i));
        let all: Vec<usize> = (0..self.len()).collect();
        all.split(|i| !is_part(i)).filter(|token| !token.is_empty()).map(<[usize]>::to_vec).collect()
    }

    /// Brackets with raised or lowered text in them.
    fn citations(&self, roles: &[Role]) -> BTreeSet<usize> {
        let mut found = BTreeSet::new();
        for start in 0..self.len() {
            let closing = match self.text(start) {
                "[" => "]",
                "［" => "］",
                _ => continue,
            };
            let Some(end) = (start + 1..self.len().min(start + 16)).find(|i| self.text(*i) == closing) else {
                continue;
            };
            if (start + 1..end).any(|i| roles[i] != Body && is_alnum(self.text(i))) {
                found.extend(start..=end);
            }
        }
        found
    }

    fn follows_symbol(&self, i: usize, roles: &[Role]) -> bool {
        if i == 0 || roles[i - 1] != Body || !self.is_symbol(i - 1) {
            return false;
        }
        let (Some(base), Some(script)) = (self.base(i - 1), self.base(i)) else { return false };
        let (Some(a), Some(b)) = (self.0[i - 1].tight, self.0[i].tight) else { return false };
        let height = self.height(i - 1);
        (a[3].min(b[3]) - a[1].max(b[1]) > 0.0 || geom::gap_x(&a, &b) <= (0.5 * height).max(2.0))
            && (script - base).abs() >= (0.08 * height).max(0.35)
    }

    /// Where the name in a token ends and what belongs to it begins.
    fn split(&self, token: &[usize], roles: &[Role]) -> Option<usize> {
        let symbols: Vec<usize> = token.iter().copied().filter(|i| self.is_symbol(*i)).collect();
        let (&first, rest) = symbols.split_first()?;
        let second = *rest.first()?;
        if token.iter().any(|i| *i < first && is_connector(self.text(*i))) {
            return Some(second);
        }
        let scripted = rest.iter().copied().find(|i| roles[*i] != Body).filter(|_| roles[first] == Body);
        if let Some(scripted) = scripted {
            let at = token.iter().position(|i| *i == scripted)?;
            let (name, power) = token.split_at(at);
            if name.len() >= 2
                && name.iter().all(|i| roles[*i] == Body && pyext::all(self.text(*i), pyext::is_alpha))
                && power.iter().all(|i| roles[*i] == Raised && pyext::all(self.text(*i), pyext::is_digit))
            {
                return Some(scripted);
            }
        }
        let limit = (0.06 * self.height(first)).max(0.35);
        let shifts = |i: usize| {
            (first + 1..i).any(|i| is_connector(self.text(i)))
                || matches!((self.base(first), self.base(i)), (Some(a), Some(b)) if (b - a).abs() > limit)
        };
        rest.iter().copied().find(|i| shifts(*i)).or(scripted)
    }

    fn is_level(&self, a: usize, b: usize) -> bool {
        let (Some(first), Some(second)) = (self.base(a), self.base(b)) else { return false };
        let (Some(x), Some(y)) = (self.0[a].tight, self.0[b].tight) else { return false };
        let scale = self.height(a).max(self.height(b)).max(1.0);
        (first - second).abs() <= (0.06 * scale).max(0.35)
            && (geom::center_y(&x) - geom::center_y(&y)).abs() <= (0.3 * scale).max(0.75)
    }

    fn next(&self, i: usize) -> Option<usize> {
        (i + 1..self.len()).find(|i| !is_blank(self.text(*i)))
    }

    fn previous(&self, i: usize) -> Option<usize> {
        (0..i).rev().find(|i| !is_blank(self.text(*i)))
    }

    /// "n + 1" as an index: the operator and what follows it are part of it.
    fn close_operators(&self, roles: &mut [Role]) {
        let before: Vec<Role> = roles.to_vec();
        for (seed, role) in before.into_iter().enumerate() {
            if role == Body || !self.is_symbol(seed) {
                continue;
            }
            let Some(operator) = self.next(seed).filter(|i| i - seed <= 3) else { continue };
            if !matches!(self.text(operator), "+" | "-" | "−" | "–") {
                continue;
            }
            let Some(target) = self.next(operator).filter(|i| i - operator <= 3) else { continue };
            if self.is_symbol(target) && self.is_level(seed, operator) && self.is_level(seed, target) {
                roles[operator] = role;
                roles[target] = role;
            }
        }
    }

    /// "ab-cd" as an index keeps what comes after the hyphen.
    fn close_suffixes(&self, raw: &[Role], roles: &mut [Role]) {
        for joiner in 1..self.len().saturating_sub(1) {
            let seed = joiner - 1;
            let role = roles[seed];
            if !matches!(self.text(joiner), "-" | "−" | "–") || role == Body || !self.is_symbol(seed) {
                continue;
            }
            let mut start = seed;
            while start > 0 && roles[start - 1] == role && self.is_symbol(start - 1) {
                start -= 1;
            }
            if start == seed || start == 0 || roles[start - 1] != Body || !self.is_symbol(start - 1) {
                continue;
            }
            let end = (joiner + 1..self.len()).find(|i| !self.is_symbol(*i)).unwrap_or(self.len());
            if end - joiner - 1 < 2
                || raw[joiner..end].iter().any(|r| *r != role)
                || (joiner..end).any(|i| !self.is_level(seed, i))
            {
                continue;
            }
            roles[joiner..end].fill(role);
        }
    }

    /// Lowered letters that belong to a name before them.
    fn sure_indices(&self, roles: &[Role], tokens: &[Vec<usize>]) -> BTreeSet<usize> {
        let is_index = |i: usize| roles[i] == Lowered && self.is_symbol(i);
        let mut found = BTreeSet::new();
        for token in tokens {
            for (at, &i) in token.iter().enumerate() {
                let has_name = || token[..at].iter().any(|i| roles[*i] == Body && self.is_symbol(*i));
                if is_index(i) && (has_name() || self.follows_symbol(i, roles)) {
                    found.insert(i);
                }
            }
        }
        let is_bridge = |i: usize| {
            let text = self.text(i);
            is_blank(text) || is_connector(text) || is_sign(text) || text == "."
        };
        loop {
            let count = found.len();
            for i in 0..self.len() {
                let joins = |seed: &usize| {
                    let (start, end) = (i.min(*seed), i.max(*seed));
                    end - start <= 5 && self.is_level(*seed, i) && (start + 1..end).all(is_bridge)
                };
                if is_index(i) && !found.contains(&i) && found.iter().any(joins) {
                    found.insert(i);
                }
            }
            if found.len() == count {
                return found;
            }
        }
    }

    /// Mends the roles by what letters, digits and signs mean together.
    fn refine(&self, raw: &[Role], in_formula: bool) -> Vec<Role> {
        let mut roles = raw.to_vec();
        if roles.iter().all(|r| *r == Body) {
            return roles;
        }
        let citations = self.citations(&roles);
        let clear = |roles: &mut [Role]| {
            roles.iter_mut().enumerate().filter(|(i, _)| !citations.contains(i)).for_each(|(_, r)| *r = Body);
        };
        let has_number = (0..self.len()).any(|i| raw[i] == Raised && pyext::all(self.text(i), pyext::is_decimal));
        let numbers = if has_number { self.raised_numbers(raw) } else { BTreeSet::new() };
        let tokens = self.tokens();
        let is_tangled = self.refine_tokens(&tokens, &mut roles, &citations, &numbers);
        self.close_operators(&mut roles);
        if is_tangled && !in_formula {
            clear(&mut roles);
        }
        let scripted: Vec<usize> = (0..self.len()).filter(|i| roles[*i] != Body && is_alnum(self.text(*i))).collect();
        let is_compact_product = |i: usize| {
            self.text(i) == "×"
                && 0 < i
                && i + 1 < self.len()
                && !is_blank(self.text(i - 1))
                && !is_blank(self.text(i + 1))
        };
        if !in_formula
            && scripted.len() >= 2
            && (0..self.len()).any(|i| matches!(self.text(i), "∑" | "∫") || is_compact_product(i))
        {
            clear(&mut roles);
        }
        if !in_formula {
            for operator in (0..self.len()).filter(|i| matches!(self.text(*i), "/" | "⁄")) {
                let near: Vec<usize> = scripted.iter().copied().filter(|i| i.abs_diff(operator) <= 5).collect();
                if near.iter().any(|i| *i < operator) && near.iter().any(|i| *i > operator) {
                    near.iter().filter(|i| !citations.contains(i)).for_each(|i| roles[*i] = Body);
                }
            }
        }
        let sure = self.sure_indices(&roles, &tokens);
        for (i, role) in roles.iter_mut().enumerate() {
            if *role == Lowered && !citations.contains(&i) && !sure.contains(&i) && self.is_symbol(i) {
                *role = Body;
            }
        }
        for i in 0..self.len() {
            if roles[i] != Body && !citations.contains(&i) && !self.keeps_role(i, raw, &roles) {
                roles[i] = Body;
            }
        }
        if !in_formula {
            self.close_suffixes(raw, &mut roles);
        }
        roles
    }

    /// Whether a token has both raised and lowered characters.
    fn refine_tokens(
        &self,
        tokens: &[Vec<usize>],
        roles: &mut [Role],
        citations: &BTreeSet<usize>,
        numbers: &BTreeSet<usize>,
    ) -> bool {
        let symbols_of =
            |token: &[usize]| -> Vec<usize> { token.iter().copied().filter(|i| self.is_symbol(*i)).collect() };
        let splits: Vec<Option<usize>> = tokens.iter().map(|token| self.split(token, roles)).collect();
        // Names that occur with an index elsewhere in the line.
        let mut families: HashMap<&str, (usize, bool)> = HashMap::new();
        for (token, split) in tokens.iter().zip(&splits) {
            let symbols = symbols_of(token);
            if symbols.len() >= 2 {
                let family = families.entry(self.text(symbols[0])).or_default();
                family.0 += 1;
                family.1 |= split.is_some() || token.iter().any(|i| is_connector(self.text(*i)));
            }
        }
        let mut is_tangled = false;
        for (token, split) in tokens.iter().zip(&splits) {
            if token.iter().any(|i| citations.contains(i)) || token.iter().all(|i| numbers.contains(i)) {
                continue;
            }
            let symbols = symbols_of(token);
            if symbols.is_empty() || token.iter().all(|i| roles[*i] == Body) {
                continue;
            }
            is_tangled |= token.iter().any(|i| roles[*i] == Raised) && token.iter().any(|i| roles[*i] == Lowered);
            let [first, rest @ ..] = &symbols[..] else { continue };
            if rest.is_empty() {
                continue;
            }
            if roles[*first] == Raised
                && rest.len() >= 2
                && rest.iter().all(|i| roles[*i] == Body && pyext::all(self.text(*i), pyext::is_alpha))
            {
                continue;
            }
            let is_known = || families.get(self.text(*first)).is_some_and(|(count, sure)| *count >= 3 || *sure);
            let Some(split) = split.or_else(|| is_known().then_some(rest[0])) else {
                if symbols.iter().all(|i| roles[*i] != Body) {
                    token.iter().for_each(|i| roles[*i] = Body);
                }
                continue;
            };
            let name = symbols.iter().copied().filter(|i| *i < split);
            let bases: Vec<f64> = name.clone().filter_map(|i| self.base(i)).collect();
            let height = geom::median(name.map(|i| self.height(i)).filter(|h| *h > 0.0));
            for &i in token {
                if i < split || is_connector(self.text(i)) {
                    roles[i] = Body;
                } else if self.is_symbol(i)
                    && roles[i] == Body
                    && !bases.is_empty()
                    && let Some(base) = self.base(i)
                {
                    let shift = base - geom::median(bases.iter().copied());
                    if shift.abs() >= (0.08 * height).max(0.35) {
                        roles[i] = if shift > 0.0 { Lowered } else { Raised };
                    }
                }
            }
        }
        is_tangled
    }

    /// Whether a character may be raised or lowered between its neighbours.
    fn keeps_role(&self, i: usize, raw: &[Role], roles: &[Role]) -> bool {
        let (text, role) = (self.text(i), roles[i]);
        if is_alnum(text) || is_author_mark(text) {
            return true;
        }
        let is_between = |test: &dyn Fn(&str) -> bool| {
            i > 0 && i + 1 < self.len() && [i - 1, i + 1].iter().all(|n| roles[*n] == role && test(self.text(*n)))
        };
        let is_digit = |text: &str| pyext::all(text, pyext::is_digit);
        if matches!(text, "," | "，") && is_between(&|t| is_alnum(t) || is_author_mark(t)) {
            return true;
        }
        if text == "." && is_between(&is_digit) {
            return true;
        }
        if is_sign(text) {
            let near = [self.previous(i), self.next(i)].into_iter().flatten();
            if near.filter(|n| n.abs_diff(i) <= 3 && roles[*n] == role).any(|n| is_digit(self.text(n))) {
                return true;
            }
        }
        // "1st)" and the like.
        matches!(text, ")" | "）")
            && role == Raised
            && raw[i] == role
            && i >= 2
            && !is_blank(self.text(i - 1))
            && roles[i - 2] == Body
            && pyext::all(self.text(i - 2), pyext::is_alpha)
            && roles[i - 1] == role
            && pyext::all(self.text(i - 1), pyext::is_alpha)
            && self.is_level(i - 1, i)
    }

    /// The scripts that hold even in a cluster of shifted lines.
    fn sure_scripts(&self) -> HashMap<usize, Role> {
        let roles = self.classify();
        let mut sure = self.pairs(&roles);
        sure.extend(self.citations(&roles).into_iter().filter(|i| roles[*i] != Body).map(|i| (i, roles[i])));
        for i in 0..self.len() {
            if roles[i] != Raised || !self.is_symbol(i) {
                continue;
            }
            let base = if i > 0 { self.height(i - 1) } else { 0.0 };
            let ends = self.next(i).is_none_or(|n| !self.is_symbol(n) && !is_connector(self.text(n)));
            if base > 0.0 && self.height(i) <= 0.8 * base && ends && self.follows_symbol(i, &roles) {
                sure.insert(i, Raised);
            }
        }
        sure
    }

    /// The length of a word at the start whose first letter spans lines.
    fn drop_cap(&self) -> usize {
        let is_letter = |c: &Glyph| c.char.text.chars().all(|c| c.is_ascii_alphabetic());
        let count = self.0.iter().take_while(|c| is_letter(c) && !c.char.text.is_empty()).count();
        let is_word = self.text(0).chars().all(|c| c.is_ascii_uppercase())
            && (1..count).all(|i| self.text(i).chars().all(|c| c.is_ascii_lowercase()));
        if !(3..=12).contains(&count) || !is_word {
            return 0;
        }
        let shapes: Option<Vec<_>> = self.0[..count].iter().map(|c| Some((c.tight?, c.origin?[1]))).collect();
        let Some(shapes) = shapes else { return 0 };
        let ((cap, line), rest) = (shapes[0], &shapes[1..]);
        let small = geom::median(rest.iter().map(|(b, _)| geom::height(b)));
        let base = geom::median(rest.iter().map(|(_, y)| *y));
        let height = geom::height(&cap);
        let is_dropped = small > 0.0
            && height >= 3.0 * small
            && cap[1] + 0.25 * height <= base
            && base <= cap[1] + 0.7 * height
            && line - base >= 1.2 * small
            && (-0.1 * small..=1.5 * small).contains(&(rest[0].0[0] - cap[2]))
            && rest.iter().all(|(b, y)| {
                (y - base).abs() <= 0.15 * small
                    && (0.5 * small..=1.5 * small).contains(&geom::height(b))
                    && b[0] >= cap[2] - 0.1 * small
            });
        if is_dropped { count } else { 0 }
    }
}

/// The small characters that one raised and one lowered line give to a
/// letter: the places of both, if there is only one such pair.
pub fn paired(chars: &[&Char]) -> Vec<usize> {
    let glyphs: Vec<Glyph> =
        chars.iter().map(|c| Glyph { char: c, bbox: c.bbox, tight: c.tight, origin: c.origin }).collect();
    let run = Run(&glyphs);
    run.pairs(&run.classify()).into_keys().collect()
}

/// What is known of one character of a line.
#[derive(Clone, Copy)]
struct Reading {
    role: Role,
    body_count: usize,
    is_in_formula: bool,
}

fn classify_runs(glyphs: &[Glyph], regions: &[Option<usize>]) -> Vec<Reading> {
    let mut readings = Vec::with_capacity(glyphs.len());
    for part in regions.chunk_by(|a, b| a == b) {
        let run = Run(&glyphs[readings.len()..][..part.len()]);
        let is_in_formula = part[0].is_some();
        let mut roles = run.refine(&run.classify(), is_in_formula);
        if !is_in_formula && roles.iter().any(|r| *r != Body) {
            roles[..run.drop_cap()].fill(Body);
        }
        let visible: Vec<usize> = (0..run.len()).filter(|i| run.0[*i].char.is_visible()).collect();
        let body_count = visible.iter().filter(|i| roles[**i] == Body && is_alnum(run.text(**i))).count();
        if is_in_formula {
            let height = |is_body: bool| {
                let chosen = visible.iter().filter(|i| (roles[**i] == Body) == is_body);
                geom::largest(chosen.filter_map(|i| run.0[*i].tight).map(|b| geom::height(&b)))
            };
            let is_stable = body_count > 0
                && height(true).is_some_and(|body| height(false).is_none_or(|script| body >= 1.1 * script));
            if !is_stable || visible.iter().all(|i| roles[*i] != Body) {
                roles.fill(Body);
            }
        }
        readings.extend(roles.into_iter().map(|role| Reading { role, body_count, is_in_formula }));
    }
    readings
}

/// The characters above and below the bars of fractions, by their number.
pub fn fraction_members(chars: &[&Char], rules: &[Rule], size: Size, angle: i32) -> BTreeSet<usize> {
    if chars.is_empty() || rules.is_empty() {
        return BTreeSet::new();
    }
    let bars: Vec<BBox> = rules.iter().filter_map(|r| solid(r.bbox)).map(|b| geom::upright(&b, size, angle)).collect();
    let shown =
        chars.iter().filter(|c| c.is_visible()).filter_map(|c| Some((*c, geom::upright(&c.tight?, size, angle))));
    let (indices, records): (Vec<usize>, Vec<_>) = shown.map(|(c, b)| (c.index, (b, is_alnum(&c.text)))).unzip();
    let heights: Vec<f64> = records.iter().map(|(b, _)| geom::height(b)).filter(|h| *h > 0.0).collect();
    let scale = if heights.is_empty() { 8.0 } else { geom::median(heights) };
    rule_text::fraction_members(&records, &bars, scale).into_iter().map(|i| indices[i]).collect()
}

/// The characters of a line with what is known of each.
fn readings<'a>(line: &'a Line, size: Size, fractions: &BTreeSet<usize>) -> Vec<(&'a Char, Reading)> {
    let chars = ordered(line);
    let glyphs: Vec<Glyph> = (chars.iter())
        .map(|c| Glyph {
            char: c,
            bbox: solid(c.bbox).map_or(c.bbox, |b| geom::upright(&b, size, line.angle)),
            tight: c.tight.map(|b| geom::upright(&b, size, line.angle)),
            origin: c.origin.map(|p| turn(p, size, line.angle)),
        })
        .collect();
    let regions: Vec<BBox> = line.inline_math.iter().copied().filter_map(solid).collect();
    let region = |c: &Char| {
        let tight = c.tight?;
        regions.iter().position(|r| geom::contains(r, geom::center_x(&tight), geom::center_y(&tight)))
    };
    let memberships: Vec<Option<usize>> = chars.iter().map(|c| region(c)).collect();
    let mut readings = classify_runs(&glyphs, &memberships);
    if line.is_compact_formula || (line.has_restored_scripts && !regions.is_empty()) {
        let sure = Run(&glyphs).sure_scripts();
        for (i, reading) in readings.iter_mut().enumerate() {
            reading.role = sure.get(&i).copied().unwrap_or(Body);
        }
    }
    for (c, reading) in chars.iter().zip(&mut readings) {
        if let Some((_, is_lowered)) = line.interior_scripts.iter().rfind(|(index, _)| *index == c.index) {
            reading.role = if *is_lowered { Lowered } else { Raised };
        }
        if fractions.contains(&c.index) {
            reading.role = Body;
        }
    }
    chars.into_iter().map(|c| &**c).zip(readings).collect()
}

/// The characters of a line, each raised, lowered or neither.
pub fn roles<'a>(line: &'a Line, size: Size, fractions: &BTreeSet<usize>) -> Vec<(&'a Char, Role)> {
    readings(line, size, fractions).into_iter().map(|(c, reading)| (c, reading.role)).collect()
}

fn read(line: &Line, size: Size, fractions: &BTreeSet<usize>) -> Option<ScriptLine> {
    let mut out = ScriptLine {
        bbox: line.bbox,
        text: String::new(),
        scripts: Vec::new(),
        source: line.source,
        angle: line.angle,
    };
    let mut at = 0;
    let mut parts: Vec<(Role, Script, Option<BBox>)> = Vec::new();
    for (c, reading) in readings(line, size, fractions) {
        let fragment = compact(&c.text);
        if fragment.is_empty() {
            continue;
        }
        let end = at + fragment.chars().count();
        if parts.last().is_none_or(|(role, ..)| *role != reading.role) {
            let is_raised = reading.role == Raised;
            let bbox = BBox::default();
            let script = Script { start: at, end, is_raised, bbox, body_count: 0, is_in_formula: false };
            parts.push((reading.role, script, None));
        }
        if let Some((_, script, hull)) = parts.last_mut() {
            script.end = end;
            script.body_count = script.body_count.max(reading.body_count);
            script.is_in_formula |= reading.is_in_formula;
            *hull = geom::hull(hull.iter().chain(&c.tight));
        }
        out.text.push_str(&fragment);
        at = end;
    }
    let script = |(role, script, hull): (Role, Script, Option<BBox>)| {
        hull.filter(|_| role != Body).map(|bbox| Script { bbox, ..script })
    };
    out.scripts = parts.into_iter().filter_map(script).collect();
    (!out.text.is_empty()).then_some(out)
}

/// The text of each line with its raised and lowered parts.
pub fn find(lines: &[&Line], chars: &[&Char], rules: &[Rule], size: Size) -> Vec<ScriptLine> {
    let mut fractions: HashMap<i32, BTreeSet<usize>> = HashMap::new();
    let read = |line: &&Line| {
        let members = fractions.entry(line.angle).or_insert_with(|| fraction_members(chars, rules, size, line.angle));
        read(line, size, members)
    };
    lines.iter().filter_map(read).collect()
}
