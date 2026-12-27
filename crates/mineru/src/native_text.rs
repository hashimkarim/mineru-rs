//! Puts the characters of the file into the lines that were found on the
//! picture of a page: the port of `backend/analysis/pdf/text/native.py`.
//! What the file does not say is read from the picture afterwards.

use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use docvortex_core::text_assignment::{self, BREAK, PUNCTUATION, SPACE, START, STOP};
use imgops::Rgb;
use native::evidence::{self, has_surplus};
use native::geom::{self, BBox};
use native::model::Char;
use native::text::{PageSource, Run};
use unicode_normalization::UnicodeNormalization;
use vision::shapes::lay_down;
use vision::text;

use crate::lines::{Form, Line, Piece};

/// Pages with more characters are read from their pictures.
pub const MAX_CHARS: usize = 65535;
/// Less contrast than this is no writing.
const MIN_CONTRAST: f64 = 0.17;
/// A reading must be more certain than this.
const MIN_SCORE: f64 = 0.5;
/// This many times as high as the others and as wide, a line is upright.
const UPRIGHT: f64 = 2.3;
/// The middle of a character is this near to that of its line, in heights of
/// the line.
const MAX_SHIFT: f64 = 0.33;
/// Characters in a line of text are not more slanted than this, in degrees.
const MAX_SLANT: f64 = 30.0;

/// Marks that may stand past the end of a line; U+0002 is a hyphen.
const CLOSING: &str = "\u{2}.!?。！？)）\"”'’`:：;；]】}>》」』〉〕〗、,，-—–";
/// Marks that may stand before its beginning.
const OPENING: &str = "(（\"“‘【{《<「『〈〔〖[";

/// What a line still needs from the picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    image: Rgb,
    /// How the text is turned, if the file says so.
    angle: Option<i32>,
    /// Its text by the file, for when it cannot be read.
    fallback: Option<String>,
}

fn is_standard(rotation: f64) -> bool {
    let degrees = rotation.to_degrees();
    [0.0, 90.0, 180.0, 270.0, 360.0].iter().any(|angle| (degrees - angle).abs() < 0.1)
}

/// The angle between two directions, in degrees.
fn distance(a: f64, b: f64) -> f64 {
    let (a, b) = (a.to_degrees().rem_euclid(360.0), b.to_degrees().rem_euclid(360.0));
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

fn is_break(c: &Char) -> bool {
    matches!(&*c.text, "\r" | "\n")
}

/// Whether the characters of an object stand on one straight line, level or
/// upright. It takes three places to show this.
fn has_straight_baseline(chars: &[&Arc<Char>]) -> bool {
    let mut axis = None;
    let mut last: Option<[f64; 2]> = None;
    let mut steps = 0;
    for c in chars.iter().filter(|c| !c.is_space() && !c.is_generated) {
        let Some(origin) = c.origin.filter(|o| o.iter().all(|v| v.is_finite())) else { return false };
        if geom::valid(c.bbox).is_none() || !c.direction.is_finite() {
            return false;
        }
        let axis = *axis.get_or_insert_with(|| pyext::round0(c.direction.rem_euclid(TAU) / FRAC_PI_2) * FRAC_PI_2);
        if distance(c.direction, axis) >= 0.1 {
            return false;
        }
        if let Some(last) = last {
            let (dx, dy) = (origin[0] - last[0], origin[1] - last[1]);
            if pyext::hypot(dx, dy) <= 0.001 {
                continue;
            }
            if distance(dy.atan2(dx), axis) >= 0.1 {
                return false;
            }
            steps += 1;
        }
        last = Some(origin);
    }
    steps >= 2
}

/// The slanted characters that belong to text, by their places. Others are
/// parts of watermarks.
fn slanted(chars: &[Arc<Char>], runs: &[Run]) -> HashSet<usize> {
    let mut out = HashSet::new();
    let is_text = |c: &Arc<Char>| c.has_text() && geom::valid(c.bbox).is_some() && is_standard(c.rotation);
    for run in runs.iter().filter(|run| is_standard(run.rotation) && run.chars.iter().any(is_text)) {
        let is_near = |c: &&Arc<Char>| !is_standard(c.rotation) && distance(c.rotation, run.rotation) <= MAX_SLANT;
        out.extend(run.chars.iter().filter(is_near).map(|c| c.index));
    }
    let has_break = |c: &Char| c.text.contains(['\r', '\n']);
    for object in chars.chunk_by(|a, b| a.object == b.object && !has_break(a) && !has_break(b)) {
        let members: Vec<&Arc<Char>> = object.iter().filter(|c| !c.text.is_empty() && !c.is_transparent).collect();
        let is_slanted = object[0].object.is_some()
            && !has_break(&object[0])
            && members.iter().any(|c| !is_standard(c.rotation))
            && has_straight_baseline(&members);
        if is_slanted {
            let nearest =
                |c: &Char| (0..4).map(|i| distance(c.rotation, f64::from(i) * FRAC_PI_2)).fold(f64::INFINITY, f64::min);
            out.extend(members.iter().filter(|c| nearest(c) <= MAX_SLANT).map(|c| c.index));
        }
    }
    out
}

/// The mark that is put on the letter before or after it.
fn combining(mark: &str) -> Option<char> {
    Some(match mark {
        "`" => '\u{300}',
        "^" | "ˆ" => '\u{302}',
        "¨" => '\u{308}',
        "¯" => '\u{304}',
        "´" => '\u{301}',
        "¸" => '\u{327}',
        "ˇ" => '\u{30c}',
        "˘" => '\u{306}',
        "˙" => '\u{307}',
        "˚" => '\u{30a}',
        "˛" => '\u{328}',
        "˜" => '\u{303}',
        "˝" => '\u{30b}',
        _ => return None,
    })
}

/// The letter with a mark that is drawn over it.
fn marked(base: &Char, mark: &Char) -> Option<String> {
    let letter = base.single().filter(|c| pyext::category(*c).starts_with('L'))?;
    let is_over = geom::overlap_x(&base.bbox, &mark.bbox) >= 0.5 && geom::overlap_y(&base.bbox, &mark.bbox) >= 0.5;
    let composed: String = [letter, combining(&mark.text)?].into_iter().filter(|_| is_over).nfc().collect();
    (pyext::len(&composed) == 1 && composed != base.text).then_some(composed)
}

/// The text of the characters of a line.
fn content(mut chars: Vec<Arc<Char>>, keeps_spacing: bool) -> String {
    if chars.is_empty() {
        return String::new();
    }
    chars.sort_by_key(|c| c.index);
    let mut bases: Vec<Arc<Char>> = Vec::with_capacity(chars.len());
    let mut texts: Vec<String> = Vec::with_capacity(chars.len());
    let mut rest = &chars[..];
    while let [first, others @ ..] = rest {
        rest = others;
        if let [second, others @ ..] = others {
            let (base, mark) = if combining(&first.text).is_some() { (second, first) } else { (first, second) };
            if let Some(composed) = marked(base, mark) {
                bases.push(base.clone());
                texts.push(composed);
                rest = others;
                continue;
            }
        }
        bases.push(first.clone());
        texts.push(first.text.to_string());
    }
    let widths: Vec<f64> = bases.iter().map(|c| c.bbox[2] - c.bbox[0]).collect();
    let gap = pyext::median(&widths) * 0.25;
    let mut out = String::new();
    for (i, text) in texts.iter().enumerate() {
        if matches!(&**text, "\r" | "\n") || !keeps_spacing && has_surplus(&bases, i) {
            continue;
        }
        out.push_str(text);
        let Some(next) = bases.get(i + 1) else { continue };
        let is_apart = next.bbox[0] - bases[i].bbox[2] > gap
            || !keeps_spacing && next.needs_space && bases[i].index + 1 == next.index;
        if is_apart && text != " " && texts[i + 1] != " " {
            out.push(' ');
        }
    }
    let mut clean = String::with_capacity(out.len());
    for c in out.replace("\r\n", "").chars() {
        match evidence::ligature(c) {
            Some(letters) => clean.push_str(letters),
            None => clean.push(if c == '\u{2}' { '-' } else { c }),
        }
    }
    pyext::strip(&clean).to_string()
}

fn is_private(c: char) -> bool {
    matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}')
}

/// Whether so many characters are of no public meaning that the font cannot
/// be trusted.
fn is_private_text(chars: &[Arc<Char>]) -> bool {
    let (mut count, mut private, mut run, mut longest) = (0, 0, 0, 0);
    for c in chars.iter().flat_map(|c| c.text.chars()) {
        if pyext::is_space(c) {
            run = 0;
            continue;
        }
        count += 1;
        run = if is_private(c) { run + 1 } else { 0 };
        private += usize::from(is_private(c));
        longest = longest.max(run);
    }
    private >= 2 && (longest >= 2 || private as f64 / count as f64 >= 0.05)
}

/// The direction that most of the characters have, if one has.
fn common_angle(chars: &[Arc<Char>]) -> Option<i32> {
    let mut counts = [0usize; 4];
    for c in chars.iter().filter(|c| c.has_text() && is_standard(c.rotation)) {
        counts[pyext::round0(c.rotation.to_degrees() / 90.0) as usize % 4] += 1;
    }
    let most = *counts.iter().max()?;
    let mut best = (0..4).filter(|i| counts[*i] == most && most > 0);
    best.next().filter(|_| best.next().is_none()).map(|i| i as i32 * 90)
}

/// Finds out what the lines say.
struct Filler<'a> {
    source: &'a PageSource,
    unmapped: HashSet<usize>,
    chars: Vec<Arc<Char>>,
}

/// What is to be read from the picture instead.
struct Doubt {
    piece: usize,
    angle: Option<i32>,
    fallback: Option<String>,
}

impl Filler<'_> {
    fn lacks(&self, chars: &[Arc<Char>]) -> bool {
        chars.iter().any(|c| self.unmapped.contains(&c.index) && c.has_text())
    }

    /// Puts whole runs of the file into upright lines.
    fn fill_upright(&self, pieces: &mut [Piece], upright: &[usize], runs: &[Run]) -> Vec<Doubt> {
        let is_blank = |c: &&Arc<Char>| c.text == " ";
        let spaces: HashMap<usize, &Arc<Char>> = self.chars.iter().filter(is_blank).map(|c| (c.index, c)).collect();
        // A space between two parts of one column is a run without width.
        let space_between = |left: &Char, right: &Char| {
            let space = spaces.get(&(left.index + 1))?;
            let is_near = left.index + 2 == right.index
                && left.rotation == right.rotation
                && left.has_text()
                && right.has_text()
                && (left.origin?[0] - right.origin?[0]).abs() <= 0.1;
            is_near.then(|| Arc::clone(space))
        };
        let mut open: Vec<Vec<Arc<Char>>> = vec![Vec::new(); upright.len()];
        let mut members: Vec<Vec<Arc<Char>>> = vec![Vec::new(); upright.len()];
        for run in runs.iter().filter(|run| is_standard(run.rotation)) {
            let Some(at) = upright.iter().position(|i| geom::share_in(&run.bbox, &pieces[*i].bbox) > 0.5) else {
                continue;
            };
            let piece = &mut pieces[upright[at]];
            if let Some(last) = open[at].last() {
                match run.chars.first().and_then(|first| space_between(last, first)) {
                    Some(space) => open[at].push(space),
                    None => piece.text.push_str(&evidence::join(&std::mem::take(&mut open[at]))),
                }
            }
            if piece.is_code {
                piece.text.push_str(&run.text);
            } else {
                open[at].extend(run.chars.iter().cloned());
            }
            members[at].extend(run.chars.iter().cloned());
        }
        let mut doubts = Vec::new();
        for ((&at, open), members) in upright.iter().zip(open).zip(members) {
            let piece = &mut pieces[at];
            piece.text.push_str(&evidence::join(&open));
            if !piece.text.is_empty() && self.lacks(&members) {
                doubts.push(Doubt { piece: at, angle: common_angle(&members), fallback: Some(piece.text.clone()) });
            }
        }
        doubts
    }

    /// Gives each character to the line in which it stands.
    fn fill_level(&self, pieces: &mut [Piece], mut level: Vec<usize>, height: f64) -> Vec<Doubt> {
        level.sort_by(|a, b| geom::order(pieces[*a].bbox[1], pieces[*b].bbox[1]));
        let boxes: Vec<BBox> = level.iter().map(|i| pieces[*i].bbox).collect();
        let character = |c: &Arc<Char>| {
            let single = c.single();
            let is_in = |marks: &str| single.is_some_and(|c| marks.contains(c));
            let flags = [
                (c.is_space(), SPACE),
                (single.is_some_and(|c| pyext::category(c).starts_with('P')), PUNCTUATION),
                (is_break(c), BREAK),
                (is_in(CLOSING), STOP),
                (is_in(OPENING), START),
            ];
            let flags = flags.iter().filter(|(holds, _)| *holds).fold(0, |all, (_, flag)| all | flag);
            text_assignment::Character { bbox: c.bbox, tight: c.tight, flags }
        };
        let characters: Vec<_> = self.chars.iter().map(character).collect();
        let mut members: Vec<Vec<Arc<Char>>> = vec![Vec::new(); level.len()];
        let owners = text_assignment::assign(&characters, &boxes, height, MAX_SHIFT);
        for (c, owner) in self.chars.iter().zip(owners) {
            if let Some(owner) = owner {
                members[owner].push(c.clone());
            }
        }
        let mut doubts = Vec::new();
        for (at, members) in level.into_iter().zip(members) {
            let is_private = is_private_text(&members);
            let lacks = self.lacks(&members);
            let angle = if lacks { common_angle(&members) } else { None };
            let piece = &mut pieces[at];
            piece.text = content(members, piece.is_code);
            let (w, h) = (geom::width(&piece.bbox), geom::height(&piece.bbox));
            if (is_private || lacks) && !piece.text.is_empty() {
                doubts.push(Doubt { piece: at, angle, fallback: Some(piece.text.clone()) });
            } else if pyext::len(&piece.text) as f64 * h < w * 0.5 {
                doubts.push(Doubt { piece: at, angle: None, fallback: None });
            }
        }
        doubts
    }
}

/// Fills lines that were only found with the characters of the file. Those
/// that need to be read keep a cutout of `page`, which has `scale` pixels per
/// point.
pub fn fill(mut pieces: Vec<Piece>, source: &PageSource, page: &Rgb, scale: f64) -> Vec<Piece> {
    let texts: Vec<usize> = (0..pieces.len()).filter(|i| pieces[*i].form == Form::Text).collect();
    if texts.is_empty() {
        return pieces;
    }
    let mut doubts = Vec::new();
    let mut is_gone = vec![false; pieces.len()];
    if source.raw_count > MAX_CHARS {
        doubts.extend(texts.iter().map(|&piece| Doubt { piece, angle: None, fallback: None }));
    } else {
        let is_level = source.chars.iter().all(|c| is_standard(c.rotation));
        let height = pyext::median(&texts.iter().map(|i| geom::height(&pieces[*i].bbox)).collect::<Vec<_>>());
        let is_upright = |i: &usize| {
            let (w, h) = (geom::width(&pieces[*i].bbox), geom::height(&pieces[*i].bbox));
            h > height * UPRIGHT && h > w * UPRIGHT
        };
        let (upright, level): (Vec<usize>, Vec<usize>) = texts.iter().partition(|i| is_upright(i));
        let runs = if is_level && upright.is_empty() { Vec::new() } else { source.runs() };
        let mut chars = source.chars.clone();
        if !is_level {
            let slanted = slanted(&chars, &runs);
            chars.retain(|c| is_standard(c.rotation) || slanted.contains(&c.index));
        }
        let filler = Filler { source, unmapped: source.unmapped.iter().copied().collect(), chars };
        let upright_doubts = filler.fill_upright(&mut pieces, &upright, &runs);
        upright.iter().for_each(|i| is_gone[*i] = pieces[*i].text.is_empty());
        doubts = filler.fill_level(&mut pieces, level, height);
        doubts.extend(upright_doubts);
        // The characters know the page as it is before it is turned.
        let turn = filler.source.rotation;
        doubts.iter_mut().for_each(|d| d.angle = d.angle.map(|angle| (angle + turn).rem_euclid(360)));
    }
    for Doubt { piece: at, angle, fallback } in doubts {
        let piece = &mut pieces[at];
        let place = vision::shapes::whole(&piece.bbox.map(|v| v * scale), None);
        let image = place.map(|[x0, y0, x1, y1]| page.crop_padded(x0, y0, x1, y1, [0; 3]));
        match image.filter(|image| text::contrast(image) >= MIN_CONTRAST) {
            Some(image) => {
                piece.text.clear();
                piece.pending = Some(Box::new(Pending { image, angle, fallback }));
            }
            None => is_gone[at] = fallback.is_none(),
        }
    }
    let mut is_gone = is_gone.into_iter();
    pieces.retain(|_| is_gone.next() == Some(false));
    pieces
}

/// Reads what the file does not say. All lines of a window are given at once,
/// as the batches of the model depend on all of them.
pub fn read_pending(model: &text::Model, pieces: Vec<&mut Piece>) -> vision::Result<()> {
    let mut wanting = Vec::new();
    let mut images = Vec::new();
    for piece in pieces {
        let Some(pending) = piece.pending.take() else { continue };
        let Pending { image, angle, fallback } = *pending;
        images.push(match angle {
            None => lay_down(image, false),
            Some(0) => image,
            Some(angle) => image.rot90(angle / 90),
        });
        wanting.push((piece, fallback));
    }
    if images.is_empty() {
        return Ok(());
    }
    for ((piece, fallback), reading) in wanting.into_iter().zip(model.read(&images, false)?) {
        let is_good = reading.score > MIN_SCORE && (fallback.is_none() || !pyext::strip(&reading.text).is_empty());
        piece.text = if is_good { reading.text } else { fallback.unwrap_or_default() };
    }
    Ok(())
}

/// Characters without a public meaning say nothing to a reader.
pub fn drop_private(lines: &mut [(usize, Vec<Line>)]) {
    let pieces = lines.iter_mut().flat_map(|(_, lines)| lines).flat_map(|line| &mut line.pieces);
    for piece in pieces.filter(|p| p.form == Form::Text && p.text.contains(is_private)) {
        piece.text = piece.text.replace(is_private, " ");
    }
}

/// Finds the large first letters of texts, which stand in no line. `bodies`
/// are the boxes of the blocks with body text by their numbers, and `others`
/// hold what is no such letter.
pub fn add_initials(
    lines: &mut [(usize, Vec<Line>)],
    bodies: &HashMap<usize, BBox>,
    chars: &[Arc<Char>],
    others: &[BBox],
) {
    let mut all: Vec<BBox> =
        lines.iter().flat_map(|(_, lines)| lines).flat_map(|line| &line.pieces).map(|p| p.bbox).collect();
    let height = |b: BBox| b[3] - b[1];
    let candidate = |pair: &[Arc<Char>]| {
        let (cap, next) = (pair[0].tight?, pair[1].tight?);
        (height(next) > 0.0 && height(cap) >= 1.8 * height(next)).then(|| (pair[0].clone(), pair[1].clone(), cap, next))
    };
    let candidates: Vec<_> = chars.windows(2).filter_map(candidate).collect();
    if candidates.is_empty() {
        return;
    }
    let mut taken = HashSet::new();
    for (at, lines) in lines {
        let (Some(body), Some(line)) = (bodies.get(at), lines.first_mut()) else { continue };
        let Some(piece) = line.pieces.first_mut().filter(|p| p.form == Form::Text) else { continue };
        let Some(first) = piece.text.chars().next().filter(|_| piece.pending.is_none() && !piece.is_code) else {
            continue;
        };
        let is_initial = |(cap, next, b, n): &&(Arc<Char>, Arc<Char>, BBox, BBox)| {
            let h = height(*n);
            let is_level = |c: &Char| c.direction.is_finite() && c.direction.to_degrees().abs() <= 0.1;
            let (x, y) = (geom::center_x(b), geom::center_y(b));
            let holds = |boxes: &[BBox]| boxes.iter().any(|b| geom::contains(b, x, y));
            next.single() == Some(first)
                && cap.single().is_some_and(|c| c.is_ascii_alphabetic())
                && next.index == cap.index + 1
                && !taken.contains(&cap.index)
                && cap.mode != Some(3)
                && b.iter().chain(n).all(|v| v.is_finite())
                && is_level(cap)
                && is_level(next)
                && (b[1] - n[1]).abs() <= 0.25 * h
                && (0.0..=0.5 * h).contains(&(n[0] - b[2]))
                && (0.0..=0.5 * h).contains(&(n[0] - piece.bbox[0]))
                && (piece.bbox[1]..=piece.bbox[3]).contains(&geom::center_y(n))
                && body[0] <= b[0]
                && b[0] < b[2]
                && b[2] <= body[2]
                && body[1] <= b[1]
                && b[1] < b[3]
                && b[3] <= body[3]
                && !holds(others)
                && !holds(&all)
        };
        if let Some((cap, _, bbox, _)) = candidates.iter().find(is_initial) {
            taken.insert(cap.index);
            piece.text.insert_str(0, &cap.text);
            piece.bbox = geom::union(&piece.bbox, bbox);
            line.bbox = geom::union(&line.bbox, bbox);
            all.push(piece.bbox);
        }
    }
}
