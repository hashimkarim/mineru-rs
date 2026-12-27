//! What the characters of a line say about its text beyond the letters: bold,
//! underlined and struck out parts, links, and spaces that are missing or too
//! many. The port of `inline/{common,detection,glyph_weight,spacing}.py`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use docvortex_core::{inline_styles, pixels};
use pdfdoc::links::Link;
use pyext::re;

use crate::geom::{self, BBox};
use crate::lanes::ends_with_hyphen;
use crate::model::{Char, FORCE_BOLD, Font, ITALIC, Line, Rule};

/// Styles of text, as bits.
pub const BOLD: u8 = 1;
pub const UNDERLINE: u8 = 2;
pub const STRIKEOUT: u8 = 4;

/// The text without spaces and control characters and with ligatures spelt
/// out, by which lines are found again in the text of a block.
pub fn compact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{2}' => out.push('-'),
            '\u{200b}' | '\u{2060}' | '\u{feff}' | '\u{ad}' => {}
            '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}'..='\u{9f}' => {}
            c if pyext::is_space(c) => {}
            c => match ligature(c) {
                Some(text) => out.push_str(text),
                None => out.push(c),
            },
        }
    }
    out
}

pub fn ligature(c: char) -> Option<&'static str> {
    Some(match c {
        'ﬀ' => "ff",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        'ﬅ' => "ft",
        'ﬆ' => "st",
        _ => return None,
    })
}

/// Bullets that stand for a list, not for emphasis.
pub fn is_bullet(c: char) -> bool {
    "•◦‣⁃▪▫●○■□∙·▶▷►▸▹\u{f0b7}".contains(c)
}

/// A line of the page with something to say about parts of its text.
#[derive(Clone, Debug, PartialEq)]
pub struct Evidence<T> {
    pub bbox: BBox,
    /// See [`compact`].
    pub text: String,
    /// Start and end in characters, and what holds there.
    pub ranges: Vec<(usize, usize, T)>,
    pub source: i64,
}

pub type StyleLine = Evidence<u8>;
pub type LinkLine = Evidence<Arc<str>>;

fn sort<T>(lines: &mut [Evidence<T>]) {
    lines.sort_by(|a, b| a.source.cmp(&b.source).then_with(|| geom::by_top(&a.bbox, &b.bbox)));
}

/// The characters in the order of the file, unless some were put in between.
pub fn ordered(line: &Line) -> Vec<&Arc<Char>> {
    let mut chars: Vec<&Arc<Char>> = line.chars.iter().collect();
    if line.interior_scripts.is_empty() {
        chars.sort_by_key(|c| c.index);
    }
    chars
}

/// A font as far as its weight goes: name, flags and stated weight.
type Face = (String, i32, Option<i32>);

fn face(font: &Font) -> Face {
    let name = re!(r"^[A-Z]{6}\+").sub("", font.name()).into_owned();
    (name, font.flags, (font.weight > 0).then_some(font.weight))
}

fn is_bold(face: &Face) -> bool {
    let (name, flags, weight) = face;
    states_bold(name, *flags, weight.map(f64::from))
}

/// Whether a font is bold and whether it is slanted.
pub fn font_style(font: &Font) -> (bool, bool) {
    let face = face(font);
    let has_name =
        || re!(r"(?i:italic|oblique|slant)|(?:(?<![a-zA-Z])(?i:ital)|(?<=[a-z])Ital)(?![a-z])").is_match(&face.0);
    (is_bold(&face), face.1 & ITALIC != 0 || has_name())
}

/// Whether most of a line is in a bold font.
pub fn is_bold_line(line: &Line) -> bool {
    line.font.as_ref().is_some_and(|font| states_bold(&font.name, font.flags, line.weight))
}

pub fn states_bold(name: &str, flags: i32, weight: Option<f64>) -> bool {
    flags & FORCE_BOLD != 0
        || weight.is_some_and(|w| w >= 600.0)
        || re!(r"(?i)bold|demi|black|heavy|(?:^|[-_,])(?:bd|bi)(?:mt)?$|gbi$|(?:^|[-_,])w[6-9]$").is_match(name)
}

/// The bold, underlined and struck out parts, if there are any.
pub fn styles(lines: &[Line], rules: &[Rule]) -> Vec<StyleLine> {
    let mut known: HashMap<usize, bool> = HashMap::new();
    let mut is_font_bold = |font: &Arc<Font>| *known.entry(font.id).or_insert_with(|| is_bold(&face(font)));
    styles_by(lines, rules, &mut is_font_bold)
}

fn styles_by(lines: &[Line], rules: &[Rule], is_bold: &mut dyn FnMut(&Arc<Font>) -> bool) -> Vec<StyleLine> {
    let mut chars = Vec::new();
    let mut rows = Vec::new();
    for line in lines.iter().filter(|line| line.is_upright()) {
        let start = chars.len();
        chars.extend(line.chars.iter().map(|c| {
            let fragment = compact(&c.text);
            inline_styles::Character {
                bbox: c.bbox,
                tight: c.tight,
                index: c.index,
                visible: c.is_visible(),
                space: c.is_space(),
                marker: !fragment.is_empty() && fragment.chars().all(is_bullet),
                fragment,
                bold: is_bold(&c.font),
            }
        }));
        let members = (start..chars.len()).collect();
        rows.push(inline_styles::Line { bbox: line.bbox, source: line.source, members });
    }
    let drawings: Vec<inline_styles::Drawing> = (rules.iter().filter(|r| r.is_horizontal))
        .map(|r| inline_styles::Drawing { bbox: r.bbox, width: r.width })
        .collect();
    let limits = [1.8, 0.2, 0.2, 0.2, 0.55, 0.5, 0.15, 0.8];
    let found = inline_styles::detect(&chars, rows, &drawings, limits, 2).unwrap_or_default();
    found.into_iter().map(|(bbox, text, ranges, source)| Evidence { bbox, text, ranges, source }).collect()
}

/// Where the parts of a split line stand in its evidence: the start, the end
/// and the text of each. `None` if the characters do not match.
fn segments(text: &str, whole: &Line, parts: &[&Line]) -> Option<Vec<(usize, usize, String)>> {
    let text: Vec<char> = text.chars().collect();
    let mut spans: Vec<(&Arc<Char>, usize, usize)> = Vec::new();
    let mut joined: Vec<char> = Vec::new();
    for char in ordered(whole) {
        let start = joined.len();
        joined.extend(compact(&char.text).chars());
        if joined.len() > start {
            spans.push((char, start, joined.len()));
        }
    }
    if joined != text {
        return None;
    }
    let mut used: Vec<(usize, usize)> = Vec::new();
    let mut out = Vec::new();
    for part in parts {
        let (mut own, mut own_text): (Vec<(usize, usize)>, Vec<char>) = Default::default();
        for char in ordered(part) {
            let fragment: Vec<char> = compact(&char.text).chars().collect();
            if fragment.is_empty() {
                continue;
            }
            let same = spans.iter().rev().find(|(c, ..)| Arc::ptr_eq(c, char));
            let (_, start, end) = same.or_else(|| {
                let mut like = spans.iter().filter(|(c, ..)| c.index == char.index);
                like.next().filter(|_| like.next().is_none())
            })?;
            if text[*start..*end] != fragment {
                return None;
            }
            own.push((*start, *end));
            own_text.extend(fragment);
        }
        let (start, end) = (own.iter().map(|s| s.0).min()?, own.iter().map(|s| s.1).max()?);
        if own_text.len() != end - start || text[start..end] != own_text {
            return None;
        }
        used.extend(own);
        out.push((start, end, own_text.into_iter().collect()));
    }
    used.sort_unstable();
    used.iter().copied().eq(spans.iter().map(|(_, start, end)| (*start, *end))).then_some(out)
}

/// Follows lines that were moved or split. `boxes` are the boxes of the lines
/// by their source; `parts` gives a split line and its parts from the left.
pub fn follow<'a, T: Clone>(
    evidence: &mut Vec<Evidence<T>>,
    boxes: &HashMap<i64, BBox>,
    parts: impl Fn(i64) -> Option<(&'a Line, Vec<&'a Line>)>,
    keeps_empty: bool,
) {
    let mut out = Vec::with_capacity(evidence.len());
    for mut line in std::mem::take(evidence) {
        let Some((whole, parts)) = parts(line.source) else {
            line.bbox = boxes.get(&line.source).copied().unwrap_or(line.bbox);
            out.push(line);
            continue;
        };
        let Some(segments) = segments(&line.text, whole, &parts) else {
            out.push(line);
            continue;
        };
        for (part, (start, end, text)) in parts.iter().zip(segments) {
            let cut = |(from, to, value): &(usize, usize, T)| {
                let (from, to) = (start.max(*from), end.min(*to));
                (from < to).then(|| (from - start, to - start, value.clone()))
            };
            let ranges: Vec<_> = line.ranges.iter().filter_map(cut).collect();
            if keeps_empty || !ranges.is_empty() {
                out.push(Evidence { bbox: part.bbox, text, ranges, source: part.source });
            }
        }
    }
    *evidence = out;
}

/// A page in shades of gray.
pub struct GrayPage {
    /// Pixels for each point.
    pub scale: f64,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// Text that is bold only by its look: its letters have clearly more ink than
/// those of the main font, and the file says nothing about its weight.
pub fn styles_by_ink(lines: &[Line], render: impl FnOnce() -> Option<GrayPage>) -> Vec<StyleLine> {
    struct Group {
        face: Face,
        count: usize,
        letters: Vec<(char, Vec<BBox>)>,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut known: HashMap<usize, Option<usize>> = HashMap::new();
    for c in lines.iter().filter(|line| line.is_upright()).flat_map(|line| &line.chars) {
        let Some(letter) = c.single().filter(char::is_ascii_alphabetic) else { continue };
        let group = *known.entry(c.font.id).or_insert_with(|| {
            let face = face(&c.font);
            if face.1 & ITALIC != 0 || is_bold(&face) {
                return None;
            }
            Some(groups.iter().position(|g| g.face == face).unwrap_or_else(|| {
                groups.push(Group { face, count: 0, letters: Vec::new() });
                groups.len() - 1
            }))
        });
        let (Some(group), Some(bbox)) = (group, c.tight.and_then(geom::coerce)) else { continue };
        let group = &mut groups[group];
        group.count += 1;
        match group.letters.iter_mut().find(|l| l.0 == letter) {
            Some((_, boxes)) if boxes.len() < 3 => boxes.push(bbox),
            Some(_) => {}
            None => group.letters.push((letter, vec![bbox])),
        }
    }
    groups.retain(|g| g.count >= 20 && g.letters.len() >= 8);
    if groups.len() < 2 {
        return Vec::new();
    }
    let most = groups.iter().map(|g| g.count).max().unwrap_or(0);
    let main = groups.iter().position(|g| g.count == most).unwrap_or(0);
    let shared = |g: &Group| {
        g.letters.iter().filter(|(letter, _)| groups[main].letters.iter().any(|(other, _)| other == letter)).count()
    };
    let candidates: Vec<usize> =
        (0..groups.len()).filter(|i| *i != main && groups[*i].face.2.is_none() && shared(&groups[*i]) >= 8).collect();
    if candidates.is_empty() {
        return Vec::new();
    }
    let Some(page) = render() else { return Vec::new() };
    let ink = |mask: &[u8]| mask.iter().map(|b| b.count_ones()).sum::<u32>();
    let masks = |group: &Group| -> HashMap<char, (Vec<u8>, f64)> {
        let mask = |(letter, boxes): &(char, Vec<BBox>)| {
            let pixels = |b: &BBox| {
                let down = |v: f64| (v * page.scale).floor() as i64;
                let up = |v: f64| (v * page.scale).ceil() as i64;
                [down(b[0]), down(b[1]), up(b[2]), up(b[3])]
            };
            let boxes: Vec<[i64; 4]> = boxes.iter().map(pixels).collect();
            let mut found: Vec<_> =
                pixels::glyph_masks(&page.pixels, page.width, page.height, &boxes).into_iter().flatten().collect();
            found.sort_by_key(|(mask, _)| ink(mask));
            let middle = found.len() / 2;
            (middle < found.len()).then(|| (*letter, found.swap_remove(middle)))
        };
        group.letters.iter().filter_map(mask).collect()
    };
    let normal = masks(&groups[main]);
    let looks_bold = |group: &Group| {
        let mut ratios = Vec::new();
        for (letter, (mask, aspect)) in masks(group) {
            let Some((other, other_aspect)) = normal.get(&letter) else { continue };
            let both =
                |merge: fn(u8, u8) -> u8| ink(&mask.iter().zip(other).map(|(a, b)| merge(*a, *b)).collect::<Vec<_>>());
            let alike = f64::from(both(|a, b| a & b)) / f64::from(both(|a, b| a | b));
            if (0.75..=1.33).contains(&(aspect / other_aspect)) && alike >= 0.4 {
                ratios.push(f64::from(ink(&mask)) / f64::from(ink(other)));
            }
        }
        let heavy = ratios.iter().filter(|r| **r >= 1.3).count();
        ratios.len() >= 8 && geom::median(ratios.iter().copied()) >= 1.4 && heavy as f64 / ratios.len() as f64 >= 0.75
    };
    let bold: HashSet<Face> =
        candidates.iter().filter(|i| looks_bold(&groups[**i])).map(|i| groups[*i].face.clone()).collect();
    if bold.is_empty() {
        return Vec::new();
    }
    let mut known: HashMap<usize, (bool, bool)> = HashMap::new();
    let mut look = |font: &Arc<Font>| {
        *known.entry(font.id).or_insert_with(|| {
            let face = face(font);
            (bold.contains(&face), is_bold(&face))
        })
    };
    let lines: Vec<Line> = lines.iter().filter(|l| l.chars.iter().any(|c| look(&c.font).0)).cloned().collect();
    styles_by(&lines, &[], &mut |font| {
        let (looks, says) = look(font);
        looks || says
    })
}

/// The linked parts of the lines.
pub fn links(lines: &[Line], links: &[Link]) -> Vec<LinkLine> {
    let targets: Vec<Arc<str>> = links.iter().map(|link| link.target.as_str().into()).collect();
    let common =
        |a: &BBox, b: &BBox| (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let hits = |region: &BBox, bbox: &BBox| {
        geom::contains(region, geom::center_x(bbox), geom::center_y(bbox))
            || common(region, bbox) / (geom::width(bbox) * geom::height(bbox)).max(0.01) >= 0.5
    };
    let read = |line: &Line| {
        let bbox = geom::coerce(line.bbox).filter(|_| !links.is_empty())?;
        let near: Vec<usize> =
            (0..links.len()).filter(|i| links[*i].bboxes.iter().any(|region| common(&bbox, region) > 0.0)).collect();
        if near.is_empty() {
            return None;
        }
        let mut text = String::new();
        let mut ranges: Vec<(usize, usize, Arc<str>)> = Vec::new();
        let mut at = 0;
        for c in ordered(line) {
            let fragment = compact(&c.text);
            if fragment.is_empty() {
                continue;
            }
            let mut found = near
                .iter()
                .filter(|i| geom::coerce(c.bbox).is_some_and(|b| links[**i].bboxes.iter().any(|r| hits(r, &b))))
                .map(|i| &targets[*i]);
            let target = found.next().filter(|first| found.all(|other| other == *first));
            let end = at + fragment.chars().count();
            if let Some(target) = target {
                match ranges.last_mut() {
                    Some(last) if last.1 == at && last.2 == *target => last.1 = end,
                    _ => ranges.push((at, end, target.clone())),
                }
            }
            text.push_str(&fragment);
            at = end;
        }
        (!ranges.is_empty()).then_some(Evidence { bbox, text, ranges, source: line.source })
    };
    let mut found: Vec<LinkLine> = lines.iter().filter_map(read).collect();
    sort(&mut found);
    found
}

/// Where a line lacks a space or has one too many, in characters of its text.
#[derive(Clone, Debug, PartialEq)]
pub struct SpacingLine {
    pub bbox: BBox,
    pub text: String,
    pub source: i64,
    pub missing: Vec<usize>,
    pub surplus: Vec<usize>,
}

/// Whether the characters follow each other in the file.
fn is_run(chars: &[Arc<Char>]) -> bool {
    chars.windows(2).all(|w| w[0].index + 1 == w[1].index)
}

/// Whether a character is a space that does not belong there.
pub fn has_surplus(chars: &[Arc<Char>], i: usize) -> bool {
    let c = &chars[i];
    i > 0
        && i + 1 < chars.len()
        && ((c.is_cjk_space && is_run(&chars[i - 1..=i + 1]))
            || (c.ligature > 0 && c.ligature <= i && is_run(&chars[i - c.ligature..=i + 1])))
}

/// The text of characters, with the spaces that belong between them.
pub fn join(chars: &[Arc<Char>]) -> String {
    let mut out = String::new();
    let mut last: Option<&Arc<Char>> = None;
    for (i, c) in chars.iter().enumerate().filter(|(i, _)| !has_surplus(chars, *i)) {
        if c.needs_space && last.is_some_and(|last| last.index + 1 == c.index) {
            out.push(' ');
        }
        out.push_str(&chars[i].text);
        last = Some(c);
    }
    out
}

pub fn spacing(lines: &[Line]) -> Vec<SpacingLine> {
    let mut out: Vec<SpacingLine> = Vec::new();
    for line in lines.iter().filter(|line| !line.only_formula) {
        let chars = &line.chars;
        let lacks = |i: usize| i > 0 && chars[i].needs_space && is_run(&chars[i - 1..=i]);
        let continues = out.last().is_some_and(|last| last.source + 1 == line.source && ends_with_hyphen(&last.text));
        let mut found = SpacingLine {
            bbox: line.bbox,
            text: String::new(),
            source: line.source,
            missing: Vec::new(),
            surplus: Vec::new(),
        };
        let mut at = 0;
        for (i, c) in chars.iter().enumerate() {
            if lacks(i) {
                found.missing.push(at);
            }
            if has_surplus(chars, i) {
                found.surplus.push(at);
            }
            let fragment = compact(&c.text);
            at += fragment.chars().count();
            found.text.push_str(&fragment);
        }
        if continues || !found.missing.is_empty() || !found.surplus.is_empty() {
            out.push(found);
        }
    }
    out
}
