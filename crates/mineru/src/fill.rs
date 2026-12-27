//! Fills the regions that the layout model found with the text of the page:
//! the port of `backend/analysis/pdf/flash_layout_fill.py`.

use std::collections::HashSet;
use std::sync::Arc;

use blocks::block::{Block, Content};
use native::evidence::{self, Evidence};
use native::geom::{self, BBox, Size};
use native::model::{Char, Kind};
use native::output::Output;
use native::repair::Candidate;
use native::text::PageText;
use pdfdoc::Document;
use vision::layout::{self, Label};

/// Reads lines from the picture of the page.
pub type Read<'a> = &'a dyn Fn(&[Candidate]) -> Vec<Option<String>>;

pub struct Filled {
    pub blocks: Vec<Block>,
    /// The centres, in shares of the page, of visible characters that no
    /// region holds, if they were asked for.
    pub lost: Option<Vec<[f64; 2]>>,
}

struct Region {
    kind: Kind,
    is_formula_number: bool,
    /// What an image is, where it is no figure.
    sub_type: Option<&'static str>,
    /// In shares of the page.
    unit: BBox,
    /// In points.
    bbox: BBox,
    angle: i32,
    fragments: Vec<Fragment>,
}

/// The part of a line that lies in one region.
struct Fragment {
    bbox: BBox,
    angle: i32,
    text: String,
    chars: Vec<Arc<Char>>,
    row: Option<i64>,
}

/// `None` for formulas in text and whole lists of references.
fn kind_of(label: Label) -> Option<Kind> {
    Some(match label {
        Label::Abstract | Label::Text | Label::VerticalText | Label::FormulaNumber => Kind::Text,
        Label::Algorithm => Kind::Code,
        Label::AsideText => Kind::AsideText,
        Label::Chart => Kind::Chart,
        Label::Content => Kind::Index,
        Label::DisplayFormula => Kind::Equation,
        Label::DocTitle => Kind::DocTitle,
        Label::FigureTitle => Kind::Caption,
        Label::Footer => Kind::Footer,
        Label::Footnote => Kind::PageFootnote,
        Label::Header => Kind::Header,
        Label::Image | Label::HeaderImage | Label::FooterImage | Label::Seal => Kind::Image,
        Label::Number => Kind::PageNumber,
        Label::ParagraphTitle => Kind::ParagraphTitle,
        Label::ReferenceContent => Kind::RefText,
        Label::Table => Kind::Table,
        Label::VisionFootnote => Kind::Footnote,
        Label::InlineFormula | Label::Reference => return None,
    })
}

fn is_image(kind: Kind) -> bool {
    matches!(kind, Kind::Image | Kind::Chart)
}

fn has_text(kind: Kind) -> bool {
    !is_image(kind) && !matches!(kind, Kind::Table | Kind::Equation)
}

impl Region {
    fn new(found: &layout::Region, image: [f64; 2]) -> Option<Self> {
        let kind = kind_of(found.label)?;
        let [x0, y0, x1, y1] = found.bbox.map(|v| v as f64);
        let within = |v: f64, whole: f64| (v / whole).clamp(0.0, 1.0);
        let unit = [within(x0, image[0]), within(y0, image[1]), within(x1, image[0]), within(y1, image[1])];
        let is_special = matches!(found.label, Label::HeaderImage | Label::FooterImage | Label::Seal);
        Some(Self {
            kind,
            is_formula_number: found.label == Label::FormulaNumber,
            sub_type: is_special.then(|| found.label.name()),
            unit: geom::valid(unit)?,
            bbox: unit,
            angle: 0,
            fragments: Vec::new(),
        })
    }

    fn output(&self) -> Output {
        Output {
            kind: self.kind,
            bbox: self.unit,
            angle: self.angle,
            content: Content::default(),
            language: None,
            picture: None,
            math: Vec::new(),
            lines: None,
            starts_reference: None,
            starts_paragraph: false,
            owner: None,
            glyphs: Default::default(),
        }
    }

    /// The text of its fragments, row by row, and the boxes of the rows.
    fn text(&self, size: Size) -> (String, Vec<BBox>) {
        let is_code = self.kind == Kind::Code;
        // Fragments of one row stand side by side, whatever their fonts are.
        let mut rows: Vec<((i32, i64), Vec<&Fragment>)> = Vec::new();
        for (at, fragment) in (1..).zip(&self.fragments) {
            let key = (fragment.angle, fragment.row.unwrap_or(-at));
            match rows.iter_mut().find(|(k, _)| *k == key) {
                Some((_, row)) => row.push(fragment),
                None => rows.push((key, vec![fragment])),
            }
        }
        let mut rows: Vec<(BBox, BBox, String)> = rows
            .into_iter()
            .map(|(_, mut row)| {
                let left = |f: &Fragment| geom::upright(&f.bbox, size, self.angle)[0];
                row.sort_by(|a, b| geom::order(left(a), left(b)));
                let bbox = row.iter().map(|f| f.bbox).reduce(|a, b| geom::union(&a, &b)).unwrap_or_default();
                (geom::upright(&bbox, size, self.angle), bbox, join(&row, size, self.angle, is_code))
            })
            .collect();
        rows.sort_by(|a, b| geom::by_top(&a.0, &b.0));
        let texts = rows.iter().map(|(.., text)| text.as_str());
        let text = if is_code || self.kind == Kind::Index {
            texts.collect::<Vec<_>>().join("\n")
        } else {
            blocks::text::lines(texts)
        };
        let [x0, y0, x1, y1] = self.bbox;
        let place = |(_, b, _): &(BBox, BBox, String)| {
            let b = geom::valid([b[0].max(x0), b[1].max(y0), b[2].min(x1), b[3].min(y1)])?;
            geom::valid([b[0] / size[0], b[1] / size[1], b[2] / size[0], b[3] / size[1]])
        };
        (text, rows.iter().filter_map(place).collect())
    }
}

/// The text of the fragments of a row, with the spaces between them.
fn join(row: &[&Fragment], size: Size, angle: i32, is_code: bool) -> String {
    let mut out = row[0].text.clone();
    for pair in row.windows(2) {
        let (left, right) = (&pair[0].chars, &pair[1].chars);
        let end = left.iter().rposition(|c| !c.is_space()).unwrap_or(0);
        let start = right.iter().position(|c| !c.is_space()).unwrap_or(0);
        let boundary: Vec<Arc<Char>> = left[end..].iter().chain(&right[..=start]).cloned().collect();
        let (left, right) = (&left[end], &right[start]);
        let text = if is_code { raw(&boundary) } else { evidence::join(&boundary) };
        let gap = text.strip_prefix(&*left.text).and_then(|t| t.strip_suffix(&*right.text)).unwrap_or("");
        let is_apart = || {
            let (a, b) = (geom::upright(&left.bbox, size, angle), geom::upright(&right.bbox, size, angle));
            b[0] - a[2] > (0.25 * geom::width(&a).min(geom::width(&b))).max(0.5)
        };
        let is_break = boundary.len() == 2 && gap.is_empty() && right.index != left.index + 1 && is_apart();
        match gap {
            "" if is_break => out.push(' '),
            "" => {}
            gap if is_code => out.push_str(gap),
            _ => out.push(' '),
        }
        out.push_str(&pair[1].text);
    }
    out
}

fn raw(chars: &[Arc<Char>]) -> String {
    chars.iter().map(|c| c.text.as_str()).collect()
}

fn is_private(c: char) -> bool {
    matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}')
}

fn fragment(line: &native::model::Line, chars: Vec<Arc<Char>>, is_code: bool) -> Option<Fragment> {
    let is_whole = chars.len() == line.chars.len();
    let text = match (is_code, is_whole) {
        (true, _) => raw(&chars),
        (false, true) => line.text.clone(),
        (false, false) => evidence::join(&chars),
    };
    let clean = |c: char| match c {
        '\u{2}' => Some('-'),
        '\r' | '\n' => None,
        c if is_private(c) => Some(' '),
        c => Some(c),
    };
    let text: String = text.chars().filter_map(clean).collect();
    let text = if is_code { pyext::rstrip(&text) } else { pyext::strip(&text) };
    if pyext::strip(text).is_empty() {
        return None;
    }
    let boxes = chars.iter().filter(|c| !is_whole && c.has_text()).filter_map(|c| c.ink_or_box());
    let bbox = boxes.reduce(|a, b| geom::union(&a, &b)).unwrap_or(line.bbox);
    Some(Fragment { bbox, angle: line.angle, text: text.to_string(), chars, row: line.row })
}

/// The parts of the lines that each region holds, in the order of the lines.
/// `lost` receives the characters that none holds.
fn fragments(text: &PageText, regions: &[Region], mut lost: Option<&mut Vec<[f64; 2]>>) -> Vec<(usize, Fragment)> {
    // A character in several regions belongs to the smallest.
    let mut order: Vec<usize> = (0..regions.len()).collect();
    let area = |i: usize| geom::width(&regions[i].bbox) * geom::height(&regions[i].bbox);
    order.sort_by(|a, b| geom::order(area(*a), area(*b)));
    let mut out = Vec::new();
    for line in &text.lines {
        let near: Vec<usize> =
            order.iter().copied().filter(|i| geom::intersects(&regions[*i].bbox, &line.bbox)).collect();
        let mut members: Vec<(usize, Vec<Arc<Char>>)> = Vec::new();
        // The place among the members of the character before.
        let mut last: Option<usize> = None;
        for c in &line.chars {
            if c.is_hidden() {
                last = None;
                continue;
            }
            let Some(ink) = c.ink_or_box() else {
                // A space without width belongs to the character before it.
                if let Some(last) = last.filter(|_| c.is_space()) {
                    members[last].1.push(c.clone());
                }
                continue;
            };
            let (x, y) = (geom::center_x(&ink), geom::center_y(&ink));
            last = near.iter().find(|i| geom::contains(&regions[**i].bbox, x, y)).map(|&region| {
                let place = members.iter().position(|(r, _)| *r == region).unwrap_or_else(|| {
                    members.push((region, Vec::new()));
                    members.len() - 1
                });
                members[place].1.push(c.clone());
                place
            });
            if let Some(lost) = lost.as_deref_mut().filter(|_| last.is_none()) {
                let count = c.text.chars().filter(|c| !pyext::is_space(*c)).count();
                lost.extend(std::iter::repeat_n([x / text.size[0], y / text.size[1]], count));
            }
        }
        for (region, chars) in members {
            let kind = regions[region].kind;
            if !is_image(kind) {
                out.extend(fragment(line, chars, kind == Kind::Code).map(|f| (region, f)));
            }
        }
    }
    out
}

/// Whether a picture of `bbox` would show images or characters of others.
fn shows_others(bbox: &BBox, own: usize, owned: &[(usize, Fragment)], regions: &[Region]) -> bool {
    let touches = |i: usize| i != own && geom::share_of_smaller(bbox, &regions[i].bbox) > 0.0;
    let is_inside = |c: &Arc<Char>| {
        c.has_text() && c.ink_or_box().is_some_and(|b| geom::contains(bbox, geom::center_x(&b), geom::center_y(&b)))
    };
    (0..regions.len()).any(|i| is_image(regions[i].kind) && touches(i))
        || owned.iter().any(|(i, f)| touches(*i) && f.chars.iter().any(is_inside))
}

/// The evidence for a fragment, if there is any. `Err` if it cannot follow a
/// new text, because it does not hold for the whole of it.
fn whole<T>(lines: &[Evidence<T>], bbox: &BBox, text: &str) -> Result<Option<usize>, ()> {
    let mut near = (0..lines.len()).filter(|i| geom::share_of_smaller(bbox, &lines[*i].bbox) > 0.0);
    let Some(at) = near.next() else { return Ok(None) };
    let is_whole = matches!(&lines[at].ranges[..], [(0, end, _)] if *end == pyext::len(&lines[at].text));
    if near.next().is_none() && is_whole && lines[at].text == text { Ok(Some(at)) } else { Err(()) }
}

fn rewrite<T>(line: &mut Evidence<T>, text: &str) {
    line.text = text.into();
    line.ranges[0].1 = pyext::len(text);
}

/// Reads fragments whose characters the file does not name.
fn repair(owned: &mut [(usize, Fragment)], regions: &[Region], text: &mut PageText, read: Read) {
    let unmapped: HashSet<usize> = text.unmapped.iter().copied().collect();
    let mut candidates = Vec::new();
    let mut targets = Vec::new();
    for (at, (region, line)) in owned.iter().enumerate() {
        let lacks = line.chars.iter().any(|c| unmapped.contains(&c.index) && c.has_text());
        if !has_text(regions[*region].kind) || !lacks || shows_others(&line.bbox, *region, owned, regions) {
            continue;
        }
        let compact: String = pyext::split_ws(&line.text).collect();
        let link = whole(&text.evidence.links, &line.bbox, &compact);
        let style = whole(&text.evidence.styles, &line.bbox, &compact);
        if let (Ok(link), Ok(style)) = (link, style) {
            candidates.push(Candidate { bbox: line.bbox, angle: line.angle });
            targets.push((at, link, style));
        }
    }
    if candidates.is_empty() {
        return;
    }
    for ((at, link, style), new) in targets.into_iter().zip(read(&candidates)) {
        let Some(new) = new else { continue };
        let (region, line) = &mut owned[at];
        let compact: String = pyext::split_ws(&new).collect();
        if regions[*region].kind == Kind::Code {
            // The indent of code is in the file, not in what is read.
            let indent = line.text.len() - pyext::lstrip(&line.text).len();
            line.text.replace_range(indent.., &new);
        } else {
            line.text = new;
        }
        if let Some(link) = link {
            rewrite(&mut text.evidence.links[link], &compact);
        }
        if let Some(style) = style {
            rewrite(&mut text.evidence.styles[style], &compact);
        }
    }
}

/// The angle that most fragments have; the first such one.
fn common_angle(fragments: &[Fragment]) -> Option<i32> {
    let count = |angle: i32| fragments.iter().filter(|f| f.angle == angle).count();
    let mut best: Option<(i32, usize)> = None;
    for fragment in fragments {
        let n = count(fragment.angle);
        if best.is_none_or(|(_, most)| n > most) {
            best = Some((fragment.angle, n));
        }
    }
    best.map(|(angle, _)| angle)
}

/// Joins the number of a formula with the formula before or after it. One
/// without a formula is text.
fn join_numbers(regions: &[Region], blocks: Vec<Output>) -> Vec<(Output, Option<&'static str>)> {
    let is_number = |i: usize| regions.get(i).is_some_and(|r| r.is_formula_number);
    let is_formula = |i: usize| regions.get(i).is_some_and(|r| r.kind == Kind::Equation);
    let mut boxes: Vec<BBox> = blocks.iter().map(|b| b.bbox).collect();
    let mut keeps = vec![true; blocks.len()];
    for at in (0..blocks.len()).filter(|i| is_number(*i)) {
        let owner = if at > 0 && is_formula(at - 1) {
            at - 1
        } else if is_formula(at + 1) && !is_number(at + 2) {
            at + 1
        } else {
            continue;
        };
        boxes[owner] = geom::union(&boxes[owner], &boxes[at]);
        keeps[at] = false;
    }
    let all = blocks.into_iter().zip(boxes).zip(regions).zip(keeps);
    all.filter(|(_, keeps)| *keeps).map(|(((b, bbox), r), _)| (Output { bbox, ..b }, r.sub_type)).collect()
}

/// The blocks of a page for the regions found in its picture, which has
/// `image` pixels.
pub fn fill(
    document: &Document,
    index: usize,
    found: &[layout::Region],
    image: [usize; 2],
    wants_lost: bool,
    read: Option<Read>,
) -> pdfium::Result<Filled> {
    let mut regions: Vec<Region> = found.iter().filter_map(|r| Region::new(r, image.map(|v| v as f64))).collect();
    if regions.is_empty() || !wants_lost && regions.iter().all(|r| is_image(r.kind)) {
        let blocks = regions.iter().map(|r| finished(r.output(), r.sub_type)).collect();
        return Ok(Filled { blocks, lost: None });
    }
    let size = document.page_size(index)?;
    for region in &mut regions {
        let [x0, y0, x1, y1] = region.unit;
        region.bbox = [x0 * size[0], y0 * size[1], x1 * size[0], y1 * size[1]];
    }
    let tables: Vec<BBox> = regions.iter().filter(|r| r.kind == Kind::Table).map(|r| r.bbox).collect();
    let mut text = PageText::read(document, index, &tables)?;
    let mut lost = (wants_lost && !text.lines.is_empty()).then(Vec::new);
    let mut owned = fragments(&text, &regions, lost.as_mut());
    if let Some(read) = read.filter(|_| !text.unmapped.is_empty()) {
        repair(&mut owned, &regions, &mut text, read);
    }
    for (region, fragment) in owned {
        regions[region].fragments.push(fragment);
    }
    let mut blocks = Vec::new();
    for region in &mut regions {
        region.angle = common_angle(&region.fragments).unwrap_or(0);
        let mut block = region.output();
        if region.kind == Kind::Table {
            block.content = Content::Plain(text.table(region.bbox, region.angle));
        } else if has_text(region.kind) {
            let (content, lines) = region.text(size);
            block.content = Content::Plain(content);
            use Kind::*;
            let has_lines = matches!(region.kind, Text | RefText | DocTitle | ParagraphTitle | Caption | Footnote);
            block.lines = has_lines.then_some(lines);
        }
        blocks.push(block);
    }
    let (mut blocks, sub_types): (Vec<Output>, Vec<_>) = join_numbers(&regions, blocks).into_iter().unzip();
    text.apply(&mut blocks);
    let blocks = blocks.into_iter().zip(sub_types).map(|(block, sub_type)| finished(block, sub_type)).collect();
    Ok(Filled { blocks, lost })
}

fn finished(block: Output, sub_type: Option<&'static str>) -> Block {
    let mut block = Block::from(block);
    block.sub_type = sub_type.map(Into::into);
    block
}
