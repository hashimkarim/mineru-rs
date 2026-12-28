//! Puts lines of text into the blocks of a page: the port of
//! `backend/analysis/pdf/text/{lines,content}.py`.

use blocks::block::{Block, Content, Kind};
use native::geom::{self, BBox, Size};

use crate::native_text::Pending;

/// A piece this many times as high as wide has text from top to bottom.
const UPRIGHT_RATIO: f64 = 2.0;
/// The share of such pieces in a block with upright text.
const UPRIGHT_SHARE: f64 = 0.8;
/// Pieces of a line overlap by this share of the lower one.
const SAME_LINE: f64 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Text,
    /// LaTeX without delimiters.
    Formula,
    /// Text that has its formulas in delimiters.
    Mixed,
}

/// A piece of a line, in points.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub bbox: BBox,
    pub text: String,
    pub form: Form,
    /// Its spaces are part of code.
    pub is_code: bool,
    /// It is to be read from the picture.
    pub pending: Option<Box<Pending>>,
}

impl Piece {
    pub fn text(bbox: BBox, text: String) -> Self {
        Self::new(bbox, text, Form::Text)
    }

    pub fn new(bbox: BBox, text: String, form: Form) -> Self {
        Self { bbox, text, form, is_code: false, pending: None }
    }

    /// How it stands in the text.
    fn shown(&self) -> String {
        match (pyext::strip(&self.text), self.form) {
            ("", _) => String::new(),
            (latex, Form::Formula) => format!(r"\({latex}\)"),
            (text, _) => text.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub bbox: BBox,
    pub pieces: Vec<Piece>,
    pub is_vertical: bool,
}

/// What an area on the picture of a page covers in points. Areas within the
/// first pixel count as shares of the page, as in Python.
pub fn in_points(b: BBox, size: Size, scale: f64) -> Option<BBox> {
    if b.iter().all(|v| (0.0..=1.0).contains(v)) {
        return geom::clip([b[0] * size[0], b[1] * size[1], b[2] * size[0], b[3] * size[1]], size);
    }
    geom::clip(b.map(|v| v / scale), size)
}

/// In shares of the page with three digits.
pub fn in_shares(b: &BBox, size: Size) -> Option<BBox> {
    let share = |v: f64, whole: f64| pyext::round_n((v / whole).clamp(0.0, 1.0), 3);
    let b = geom::valid(*b)?;
    geom::valid([share(b[0], size[0]), share(b[1], size[1]), share(b[2], size[0]), share(b[3], size[1])])
}

fn has_vertical_pieces(pieces: &[Piece]) -> bool {
    let sizes = pieces.iter().map(|p| (geom::width(&p.bbox), geom::height(&p.bbox)));
    let sizes: Vec<_> = sizes.filter(|(w, h)| *w > 0.0 && *h > 0.0).collect();
    let count = sizes.iter().filter(|(w, h)| h / w > UPRIGHT_RATIO).count();
    !sizes.is_empty() && count as f64 / sizes.len() as f64 > UPRIGHT_SHARE
}

/// Whether short pieces stand below each other in a narrow block.
fn is_column(pieces: &[Piece], block: &BBox) -> bool {
    if pieces.len() < 2 || geom::height(block) <= UPRIGHT_RATIO * geom::width(block) {
        return false;
    }
    let (mut left, mut right) = (block[0], block[2]);
    for piece in pieces {
        if piece.form != Form::Text || geom::height(&piece.bbox) < geom::width(&piece.bbox) {
            return false;
        }
        (left, right) = (left.max(piece.bbox[0]), right.min(piece.bbox[2]));
    }
    left < right
}

/// The lines that the pieces of a block form. `upright` is the block if the
/// layout model says that its text runs from top to bottom.
pub fn group(mut pieces: Vec<Piece>, upright: Option<&BBox>) -> Vec<Line> {
    let is_vertical = has_vertical_pieces(&pieces) || upright.is_some_and(|block| is_column(&pieces, block));
    // Lines follow from the top down, columns from right to left.
    let (across, along) = if is_vertical { (2, 1) } else { (1, 0) };
    pieces.sort_by(|a, b| {
        let order = geom::order(a.bbox[across], b.bbox[across]);
        if is_vertical { order.reverse() } else { order }
    });
    let overlap = if is_vertical { geom::overlap_x } else { geom::overlap_y };
    let rows = pieces.chunk_by_mut(|a, b| overlap(&b.bbox, &a.bbox) > SAME_LINE);
    rows.map(|row| {
        row.sort_by(|a, b| geom::order(a.bbox[along], b.bbox[along]));
        let bbox = geom::hull(row.iter().map(|p| &p.bbox)).unwrap_or_default();
        Line { bbox, pieces: row.iter_mut().map(std::mem::take).collect(), is_vertical }
    })
    .collect()
}

impl Default for Piece {
    fn default() -> Self {
        Self::text(BBox::default(), String::new())
    }
}

/// Code with its indents and empty lines, by the widths of the characters.
fn code(lines: &[Line]) -> String {
    let shown = |line: &Line| -> Vec<(String, Form, BBox)> {
        let pieces = line.pieces.iter().map(|p| (p.shown(), p.form, p.bbox));
        pieces.filter(|(text, ..)| !text.is_empty()).collect()
    };
    let rows: Vec<_> = lines.iter().map(shown).filter(|row| !row.is_empty()).collect();
    let items = || rows.iter().flatten();
    if items().next().is_none() {
        return String::new();
    }
    if lines.iter().any(|line| line.is_vertical) || items().any(|(.., b)| geom::valid(*b).is_none()) {
        let row = |row: &Vec<(String, Form, BBox)>| row.iter().map(|(text, ..)| &**text).collect::<Vec<_>>().join(" ");
        return rows.iter().map(row).collect::<Vec<_>>().join("\n");
    }
    let has_text = items().any(|(_, form, _)| *form == Form::Text);
    let measured = items().filter(|(_, form, _)| !has_text || *form == Form::Text);
    let width = geom::median(measured.map(|(text, _, b)| geom::width(b) / pyext::len(text) as f64)).max(0.1);
    let height = geom::median(items().map(|(.., b)| geom::height(b))).max(0.1);
    let left = items().map(|(.., b)| b[0]).fold(f64::INFINITY, f64::min);
    let mut out: Vec<String> = Vec::new();
    let mut bottom: Option<f64> = None;
    for mut row in rows.iter().cloned() {
        let top = row.iter().map(|(.., b)| b[1]).fold(f64::INFINITY, f64::min);
        if let Some(gap) = bottom.map(|bottom| top - bottom).filter(|gap| *gap > 1.25 * height) {
            let count = (pyext::round0(gap / height) - 1.0).max(1.0) as usize;
            out.extend(std::iter::repeat_n(String::new(), count));
        }
        bottom = row.iter().map(|(.., b)| b[3]).reduce(f64::max);
        row.sort_by(|a, b| geom::order(a.2[0], b.2[0]));
        let mut line = String::new();
        for (text, _, bbox) in row {
            let least = pyext::len(&line) + usize::from(!line.is_empty() && !line.ends_with(' '));
            let column = (pyext::round0((bbox[0] - left) / width) as usize).max(least);
            line.extend(std::iter::repeat_n(' ', column - pyext::len(&line)));
            line.push_str(&text);
        }
        out.push(pyext::rstrip(&line).into());
    }
    let indents =
        out.iter().filter(|line| !line.is_empty()).map(|line| line.len() - line.trim_start_matches(' ').len());
    let indent = indents.min().unwrap_or(0);
    out.iter().map(|line| line.get(indent..).unwrap_or("")).collect::<Vec<_>>().join("\n")
}

fn content(lines: &[Line], kind: Kind) -> String {
    if matches!(kind, Kind::Code | Kind::Algorithm) {
        return code(lines);
    }
    let shown = |line: &Line| {
        let pieces: Vec<String> = line.pieces.iter().map(Piece::shown).filter(|text| !text.is_empty()).collect();
        pieces.join(" ")
    };
    let rows: Vec<String> = lines.iter().map(shown).filter(|row| !row.is_empty()).collect();
    if kind == Kind::Index {
        return pyext::strip(&rows.join("\n")).into();
    }
    blocks::text::lines(rows.iter().map(String::as_str))
}

/// Kinds whose text is read line by line.
pub fn has_text(kind: Kind) -> bool {
    use Kind::*;
    matches!(
        kind,
        Text | Code
            | AsideText
            | Index
            | DocTitle
            | Caption
            | Footer
            | PageFootnote
            | Header
            | PageNumber
            | ParagraphTitle
            | RefText
            | Footnote
    )
}

/// Which lines each block holds, by its place on the page. A piece belongs to
/// the first block that holds most of it.
pub fn assign(
    blocks: &[Block],
    pieces: Vec<Piece>,
    size: Size,
    has_text: impl Fn(Kind) -> bool,
) -> Vec<(usize, Vec<Line>)> {
    let mut left: Vec<Option<Piece>> = pieces.into_iter().map(Some).collect();
    let mut out = Vec::new();
    for (at, block) in blocks.iter().enumerate().filter(|(_, b)| has_text(b.kind)) {
        let bbox = block.bbox.map(|b| [b[0] * size[0], b[1] * size[1], b[2] * size[0], b[3] * size[1]]);
        let Some(bbox) = bbox.and_then(geom::valid) else {
            out.push((at, Vec::new()));
            continue;
        };
        let is_own = |p: &mut Option<Piece>| p.as_ref().is_some_and(|p| geom::share_in(&p.bbox, &bbox) > 0.5);
        let own = left.iter_mut().filter_map(|p| if is_own(p) { p.take() } else { None }).collect();
        out.push((at, group(own, block.hints.is_vertical.then_some(&bbox))));
    }
    out
}

/// Writes the text of their lines into blocks that have none, and where the
/// lines are.
pub fn write(blocks: &mut [Block], lines: &[(usize, Vec<Line>)], size: Size) {
    use Kind::*;
    let has_places = |kind| matches!(kind, Text | RefText | DocTitle | ParagraphTitle | Caption | Footnote);
    for block in blocks.iter_mut() {
        block.hints.lines = has_places(block.kind).then(Vec::new);
    }
    for (at, lines) in lines {
        let block = &mut blocks[*at];
        if pyext::strip(&block.plain()).is_empty() {
            block.content = Content::Plain(content(lines, block.kind));
        }
        if has_places(block.kind) {
            block.hints.lines = Some(lines.iter().filter_map(|line| in_shares(&line.bbox, size)).collect());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(bbox: BBox, text: &str) -> Piece {
        Piece::text(bbox, text.into())
    }

    #[test]
    fn code_keeps_its_indent() {
        let pieces = vec![
            piece([10.0, 0.0, 60.0, 10.0], "if a and b"),
            piece([30.0, 12.0, 55.0, 22.0], "go():"),
            piece([10.0, 46.0, 35.0, 56.0], "end()"),
        ];
        assert_eq!(code(&group(pieces, None)), "if a and b\n    go():\n\nend()");
    }

    #[test]
    fn columns_go_from_right_to_left() {
        let pieces = vec![piece([0.0, 0.0, 10.0, 50.0], "b"), piece([20.0, 0.0, 30.0, 50.0], "a")];
        let lines = group(pieces, None);
        assert_eq!(lines.iter().map(|l| &*l.pieces[0].text).collect::<Vec<_>>(), ["a", "b"]);
        assert!(lines[0].is_vertical);
    }
}
