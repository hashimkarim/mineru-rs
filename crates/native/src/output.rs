//! The blocks of a page as the parser gives them on.

use blocks::block::{Block, Content, Hints, Picture};

use crate::block::Block as Found;
use crate::geom::{self, BBox, Size};
use crate::glyphs::{self, Glyphs};
use crate::lines;
use crate::model::{Kind, Lines};

/// A block with its place in shares of the page, in thousandths.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub kind: Kind,
    pub bbox: BBox,
    pub angle: i32,
    pub content: Content,
    /// The language of code, if it is known.
    pub language: Option<String>,
    /// What an image shows, as a file.
    pub picture: Option<Picture>,
    /// Where formulas stand in its text.
    pub math: Vec<BBox>,
    /// The boxes of its lines, for text that later steps may join.
    pub lines: Option<Vec<BBox>>,
    /// Whether it begins an entry of a list of references, if it is in one.
    pub starts_reference: Option<bool>,
    /// It is not a continuation of the text above.
    pub starts_paragraph: bool,
    /// The box of the figure or table that it belongs to.
    pub owner: Option<BBox>,
    pub glyphs: Glyphs,
}

impl Output {
    /// A block with no content.
    pub fn new(kind: Kind, bbox: BBox) -> Self {
        Self {
            kind,
            bbox,
            angle: 0,
            content: Content::default(),
            language: None,
            picture: None,
            math: Vec::new(),
            lines: None,
            starts_reference: None,
            starts_paragraph: false,
            owner: None,
            glyphs: Glyphs::default(),
        }
    }
}

impl From<Output> for Block {
    fn from(found: Output) -> Self {
        let kind = blocks::block::Kind::named(found.kind.name()).unwrap_or(blocks::block::Kind::Text);
        let mut block = Self::new(kind, Some(found.bbox), found.content);
        block.image.inline = found.picture;
        block.language = found.language;
        block.hints = Hints {
            angle: found.angle,
            lines: found.lines,
            starts_reference: found.starts_reference,
            starts_paragraph: found.starts_paragraph,
            owner: found.owner,
            glyphs: found.glyphs,
            ..Default::default()
        };
        block
    }
}

fn boxes_of_lines(block: &Found, size: Size) -> Vec<BBox> {
    let place = |b: &BBox| {
        let page = geom::clip(geom::turned(&geom::coerce(*b)?, size, block.angle), size)?;
        Some(geom::to_unit(&page, size))
    };
    block.local_lines.iter().map(place).collect::<Option<Vec<_>>>().unwrap_or_default()
}

/// `None` for a block outside the page or without content.
pub fn normalize(lines: &Lines, block: Found, size: Size) -> Option<Output> {
    if size[0] <= 0.0 || size[1] <= 0.0 {
        return None;
    }
    let bbox = geom::clip(geom::coerce(block.bbox)?, size)?;
    let kind = match block.kind {
        Kind::ImageCaption => Kind::Text,
        kind => kind,
    };
    let content = lines::sanitize(&block.content, true);
    let may_be_empty = matches!(kind, Kind::Image | Kind::Equation | Kind::Header | Kind::Footer | Kind::List);
    if !may_be_empty && pyext::strip(&content).is_empty() {
        return None;
    }
    let has_lines = matches!(
        kind,
        Kind::Text | Kind::RefText | Kind::DocTitle | Kind::ParagraphTitle | Kind::Caption | Kind::Footnote
    );
    let math = block.math.iter().filter_map(|b| geom::clip(geom::coerce(*b)?, size));
    let own = lines.view(&block.lines);
    Some(Output {
        kind,
        bbox: geom::to_unit(&bbox, size),
        angle: if kind == Kind::Image { 0 } else { block.angle },
        math: math.map(|b| geom::to_unit(&b, size)).collect(),
        lines: has_lines.then(|| boxes_of_lines(&block, size)),
        starts_reference: own.first().and_then(|l| l.reference_start),
        starts_paragraph: block.place.breaks.is_protected,
        owner: block.owner.and_then(geom::coerce).map(|b| geom::to_unit(&b, size)),
        glyphs: glyphs::merge([block.glyphs, glyphs::of_lines(&own)]),
        content: Content::Plain(if kind == Kind::Equation { String::new() } else { content }),
        language: block.language.filter(|_| kind == Kind::Code),
        picture: block.picture,
    })
}
