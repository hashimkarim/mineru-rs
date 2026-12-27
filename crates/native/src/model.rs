//! What the analysis works on: characters, lines of text and the drawings of
//! a page.

use std::collections::{BTreeSet, HashSet};
use std::hash::{Hash, Hasher};
use std::ops::{Deref, Index, IndexMut};
use std::sync::Arc;

use docvortex_core::text_spacing;
use pyext::re;
use smol_str::SmolStr;

use crate::geom::{self, BBox, Size};
use crate::glyphs::Glyphs;

/// What a line or a block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    DocTitle,
    ParagraphTitle,
    RefText,
    Header,
    Footer,
    PageNumber,
    Caption,
    ImageCaption,
    Footnote,
    PageFootnote,
    AsideText,
    Index,
    Table,
    Image,
    Chart,
    Equation,
    Code,
    List,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::DocTitle => "doc_title",
            Self::ParagraphTitle => "paragraph_title",
            Self::RefText => "ref_text",
            Self::Header => "header",
            Self::Footer => "footer",
            Self::PageNumber => "page_number",
            Self::Caption => "caption",
            Self::ImageCaption => "image_caption",
            Self::Footnote => "footnote",
            Self::PageFootnote => "page_footnote",
            Self::AsideText => "aside_text",
            Self::Index => "index",
            Self::Table => "table",
            Self::Image => "image",
            Self::Chart => "chart",
            Self::Equation => "equation",
            Self::Code => "code",
            Self::List => "list",
        }
    }
}

pub const ITALIC: i32 = 1 << 6;
pub const FORCE_BOLD: i32 = 1 << 18;

/// A font by its name in the file and its flags.
#[derive(Clone, Debug)]
pub struct Signature(Arc<SignatureParts>);

#[derive(Debug)]
pub struct SignatureParts {
    pub name: String,
    pub flags: i32,
    /// The name without the subset's tag, spaces and case; may be empty.
    pub family: String,
    /// The family without the names of weights and slants at its end.
    pub root: String,
}

impl Signature {
    pub fn new(name: &str, flags: i32) -> Self {
        let family = re!(r"^[A-Z]{6}\+").sub("", name);
        let family = pyext::casefold(&re!(r"[\s_-]+").sub("", &family));
        let style = re!(r"(?:semibold|demibold|regular|regu|roman|bold|light|medium|italic|ital|oblique)+$");
        let root = style.sub("", &family).into_owned();
        Self(Arc::new(SignatureParts { name: name.to_string(), flags, family, root }))
    }
}

impl Deref for Signature {
    type Target = SignatureParts;
    fn deref(&self) -> &SignatureParts {
        &self.0
    }
}

impl PartialEq for Signature {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || (self.flags == other.flags && self.name == other.name)
    }
}
impl Eq for Signature {}
impl Ord for Signature {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.name, self.flags).cmp(&(&other.name, other.flags))
    }
}
impl PartialOrd for Signature {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Hash for Signature {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.flags.hash(state);
    }
}

#[derive(Debug)]
pub struct Font {
    /// Its number in the page.
    pub id: usize,
    /// `None` if it has no name.
    pub signature: Option<Signature>,
    pub flags: i32,
    pub size: f64,
    pub weight: i32,
}

impl Font {
    pub fn name(&self) -> &str {
        self.signature.as_ref().map_or("", |s| &s.name)
    }
}

/// A character, or several that one glyph stands for.
#[derive(Clone, Debug)]
pub struct Char {
    pub text: SmolStr,
    pub bbox: BBox,
    pub tight: Option<BBox>,
    pub loose: Option<BBox>,
    pub origin: Option<[f64; 2]>,
    /// In radians.
    pub rotation: f64,
    /// Where the writing runs, in radians.
    pub direction: f64,
    pub font: Arc<Font>,
    /// Its place in PDFium's text page.
    pub index: usize,
    /// All places whose characters it stands for.
    pub sources: Box<[usize]>,
    /// PDFium made it up, such as a space between words.
    pub is_generated: bool,
    /// The text rendering mode.
    pub mode: Option<i32>,
    /// Its colour lets nothing of it be seen.
    pub is_transparent: bool,
    /// A space belongs between the character before it and this one.
    pub needs_space: bool,
    /// A space that PDFium made up between ideographs.
    pub is_cjk_space: bool,
    /// For a space that comes from a ligature: how many characters before it
    /// show this; otherwise 0.
    pub ligature: usize,
    /// The number of the text object that it is drawn by.
    pub object: Option<usize>,
}

impl Char {
    /// Has something other than space in it.
    pub fn has_text(&self) -> bool {
        self.text.chars().any(|c| !pyext::is_space(c))
    }

    pub fn is_space(&self) -> bool {
        !self.text.is_empty() && !self.has_text()
    }

    /// `text.isprintable() and not text.isspace()`
    pub fn is_visible(&self) -> bool {
        self.text.chars().all(pyext::is_printable) && !self.is_space()
    }

    /// Written so that it cannot be seen, or only used to clip.
    pub fn is_hidden(&self) -> bool {
        self.is_transparent || matches!(self.mode, Some(3 | 7))
    }

    /// The box of its ink, or else the one it is set in.
    pub fn ink_or_box(&self) -> Option<BBox> {
        self.tight.and_then(geom::valid).or_else(|| geom::valid(self.bbox))
    }

    /// The only character, if it is one.
    pub fn single(&self) -> Option<char> {
        let mut chars = self.text.chars();
        chars.next().filter(|_| chars.next().is_none())
    }
}

/// The characters of a page, cleaned up.
pub fn chars_of(text: pdfdoc::text::TextSnapshot) -> Vec<Arc<Char>> {
    let font = |(id, f): (usize, pdfdoc::text::Font)| {
        let signature = (!f.name.is_empty()).then(|| Signature::new(&f.name, f.flags));
        Arc::new(Font { id, signature, flags: f.flags, size: f.size, weight: f.weight })
    };
    let spacing = spacing(&text);
    let fonts: Vec<Arc<Font>> = text.fonts.into_iter().enumerate().map(font).collect();
    let char = |(c, (needs_space, is_cjk_space, ligature)): (pdfdoc::text::Character, _)| {
        Arc::new(Char {
            text: c.text.into(),
            bbox: c.bbox,
            tight: c.tight,
            loose: c.loose,
            origin: c.origin,
            rotation: c.rotation,
            direction: c.writing_angle,
            font: fonts[c.font].clone(),
            index: c.index,
            sources: c.sources.into(),
            is_generated: c.generated.unwrap_or(false),
            mode: c.mode,
            is_transparent: c.visible == Some(false),
            needs_space,
            is_cjk_space,
            ligature,
            object: c.object,
        })
    };
    text.chars.into_iter().zip(spacing).map(char).collect()
}

/// What each character says about the spaces around it: whether one belongs
/// before it, and [`Char::is_cjk_space`] and [`Char::ligature`].
pub fn spacing(text: &pdfdoc::text::TextSnapshot) -> Vec<(bool, bool, usize)> {
    let mut letters = HashSet::new();
    let mut decimals = HashSet::new();
    for c in text.chars.iter().flat_map(|c| c.text.chars()) {
        if !c.is_ascii() && !text_spacing::is_cjk(c) {
            let category = pyext::category(c);
            if category.starts_with('L') || category == "Nd" {
                letters.insert(c);
            }
            if category == "Nd" {
                decimals.insert(c);
            }
        }
    }
    let chars: Vec<&pdfdoc::text::Character> = text.chars.iter().collect();
    let read = |i: usize| {
        let needs_space = i > 0 && text_spacing::needs_space(text, i - 1, i, &letters, &decimals);
        if chars[i].text != " " || i == 0 || i + 1 == chars.len() {
            return (needs_space, false, 0);
        }
        let is_cjk = text_spacing::generated_cjk_space(chars[i - 1], chars[i], chars[i + 1]);
        let shows = |count: &usize| text_spacing::ligature_expansion_space(&chars[i - count..i + 2], *count);
        (needs_space, is_cjk, (1..=i.min(3)).find(shows).unwrap_or(0))
    };
    (0..chars.len()).map(read).collect()
}

/// The ideographs of a line: font name, flags, weight and height.
#[derive(Clone, Debug, PartialEq)]
pub struct CjkStyle {
    pub font: (String, i32, f64),
    pub height: f64,
}

/// A run of text on one row.
#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    pub bbox: BBox,
    /// Clockwise: 0, 90 or 270.
    pub angle: i32,
    /// Its number in the page, kept when lines are merged.
    pub source: i64,
    pub source_bbox: BBox,
    pub ink: Option<BBox>,
    pub baseline: Option<f64>,
    /// The height of the font; 0 if unknown.
    pub em: f64,
    /// The height that comparisons go by.
    pub height: f64,
    pub chars: Vec<Arc<Char>>,
    pub row: Option<i64>,
    /// Its place among the runs of its row.
    pub run: i64,
    pub font: Option<Signature>,
    /// The share of the characters that has this font.
    pub font_coverage: f64,
    pub weight: Option<f64>,
    pub glyph_width: Option<f64>,
    pub cjk: Option<CjkStyle>,
    pub leading_emphasis: Option<f64>,
    pub leading_typography: Option<f64>,
    pub split_from_row: bool,
    pub keeps_split: bool,
    pub kind: Option<Kind>,
    pub has_restored_scripts: bool,
    pub is_compact_formula: bool,
    /// Too slanted for text, but may be part of a formula.
    pub only_formula: bool,
    pub in_formula_paragraph: bool,
    pub is_structural_title: bool,
    pub is_section_title: bool,
    pub cannot_be_title: bool,
    pub is_scale_repaired: bool,
    pub inline_math: Vec<BBox>,
    pub paragraph: Option<i64>,
    pub ends_paragraph: bool,
    pub typographic_scale: Option<f64>,
    pub reference_start: Option<bool>,
    pub title_band: Option<i64>,
    pub starts_caption: bool,
    pub starts_footnote: bool,
    /// The number, if the line is nothing else.
    pub note_marker: Option<String>,
    pub starts_numbered_heading: bool,
    pub math_words: BTreeSet<String>,
    pub wrapped_title: Option<Box<(Line, Line)>>,
    pub edge_fonts: (Option<Signature>, Option<Signature>),
    pub title_label_left: Option<f64>,
    pub interior_scripts: Vec<(usize, bool)>,
    pub leads_run_in: bool,
    pub hyphen_tails: BTreeSet<String>,
    pub may_lead_two_lines: bool,
    pub starts_run_in: bool,
    pub starts_lowercase: bool,
    pub paint_samples: Vec<usize>,
    pub rgb: Option<[u8; 3]>,
    /// Its visible characters, if they are not those in `chars`.
    pub glyphs: Glyphs,
}

impl Line {
    pub fn new(text: String, bbox: BBox, angle: i32) -> Self {
        let mut line = Self {
            text,
            bbox,
            angle,
            source: -1,
            source_bbox: bbox,
            ink: None,
            baseline: None,
            em: 0.0,
            height: 0.0,
            chars: Vec::new(),
            row: None,
            run: 0,
            font: None,
            font_coverage: 0.0,
            weight: None,
            glyph_width: None,
            cjk: None,
            leading_emphasis: None,
            leading_typography: None,
            split_from_row: false,
            keeps_split: false,
            kind: None,
            has_restored_scripts: false,
            is_compact_formula: false,
            only_formula: false,
            in_formula_paragraph: false,
            is_structural_title: false,
            is_section_title: false,
            cannot_be_title: false,
            is_scale_repaired: false,
            inline_math: Vec::new(),
            paragraph: None,
            ends_paragraph: false,
            typographic_scale: None,
            reference_start: None,
            title_band: None,
            starts_caption: false,
            starts_footnote: false,
            note_marker: None,
            starts_numbered_heading: false,
            math_words: BTreeSet::new(),
            wrapped_title: None,
            edge_fonts: (None, None),
            title_label_left: None,
            interior_scripts: Vec::new(),
            leads_run_in: false,
            hyphen_tails: BTreeSet::new(),
            may_lead_two_lines: false,
            starts_run_in: false,
            starts_lowercase: false,
            paint_samples: Vec::new(),
            rgb: None,
            glyphs: Glyphs::new(),
        };
        line.read_markers();
        line
    }

    /// Sets what follows from the text when a line is made. Later changes of
    /// the text leave it as it was.
    pub fn read_markers(&mut self) {
        let marker = pyext::strip(&self.text);
        let is_number = pyext::all(marker, pyext::is_digit) && marker.chars().count() <= 3;
        self.note_marker = is_number.then(|| marker.to_string());
        self.starts_numbered_heading = re!(r"^\d+(?:\.\d+)*\.?(?:\s|$)\S").is_match(marker);
    }

    /// The box of the ink, or that of the line.
    pub fn ink_or_box(&self) -> BBox {
        self.ink.unwrap_or(self.bbox)
    }

    pub fn is_upright(&self) -> bool {
        self.angle == 0
    }

    pub fn is(&self, kind: Kind) -> bool {
        self.kind == Some(kind)
    }
}

/// The lines of a page. Lists of lines hold their places in it, so that a
/// change of a line shows wherever it is listed.
#[derive(Clone, Default, Debug)]
pub struct Lines(Vec<Line>);

pub type Id = usize;

impl Lines {
    pub fn new(lines: Vec<Line>) -> Self {
        Self(lines)
    }

    pub fn ids(&self) -> std::ops::Range<Id> {
        0..self.0.len()
    }

    pub fn push(&mut self, line: Line) -> Id {
        self.0.push(line);
        self.0.len() - 1
    }

    pub fn extend(&mut self, lines: impl IntoIterator<Item = Line>) -> Vec<Id> {
        lines.into_iter().map(|l| self.push(l)).collect()
    }

    /// The line of a lane's item with its upright box.
    pub fn row(&self, item: &Item) -> Row<'_> {
        (&self.0[item.0], item.1)
    }

    /// The listed lines with their upright boxes.
    pub fn items(&self, ids: &[Id], size: Size) -> Vec<Item> {
        ids.iter().map(|id| (*id, geom::upright(&self.0[*id].bbox, size, self.0[*id].angle))).collect()
    }

    /// The listed lines.
    pub fn view(&self, ids: &[Id]) -> Vec<&Line> {
        ids.iter().map(|i| &self.0[*i]).collect()
    }
}

impl Index<Id> for Lines {
    type Output = Line;
    fn index(&self, id: Id) -> &Line {
        &self.0[id]
    }
}

impl IndexMut<Id> for Lines {
    fn index_mut(&mut self, id: Id) -> &mut Line {
        &mut self.0[id]
    }
}

/// A line with its box turned upright.
pub type Row<'a> = (&'a Line, BBox);

/// The same for a line of [`Lines`].
pub type Item = (Id, BBox);

pub fn rows<'a>(lines: impl IntoIterator<Item = &'a Line>, size: Size) -> Vec<Row<'a>> {
    lines.into_iter().map(|l| (l, geom::upright(&l.bbox, size, l.angle))).collect()
}

/// A straight rule on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub bbox: BBox,
    pub width: f64,
    pub is_horizontal: bool,
}

impl Rule {
    /// A thin rule that the file does not draw.
    pub fn across(y: f64, left: f64, right: f64) -> Self {
        Self { bbox: [left, y - 0.05, right, y + 0.05], width: 0.1, is_horizontal: true }
    }

    pub fn down(x: f64, top: f64, bottom: f64) -> Self {
        Self { bbox: [x - 0.05, top, x + 0.05, bottom], width: 0.1, is_horizontal: false }
    }
}

/// A rule turned upright with the text.
#[derive(Clone, Copy, Debug)]
pub struct LocalRule {
    pub bbox: BBox,
    pub original: BBox,
    pub width: f64,
    pub is_horizontal: bool,
}

pub fn local_rules(rules: &[Rule], size: Size, angle: i32) -> Vec<LocalRule> {
    let local = |r: &Rule| {
        let bbox = geom::upright(&r.bbox, size, angle);
        let is_horizontal = crate::geom::width(&bbox) >= crate::geom::height(&bbox);
        LocalRule { bbox, original: r.bbox, width: r.width, is_horizontal }
    };
    rules.iter().map(local).collect()
}
