//! The content lists, MinerU's older formats in JSON: the port of
//! `mineru/render/_internal/content_list`.

use blocks::block::{BBox, Block, Content, Kind};
use blocks::post::Page;
use blocks::span::{self, Span, Styles};
use pyext::re;
use serde::Serialize;

use crate::items::{self, Mark};
use crate::markdown::inline::{self, link_inside};
use crate::markdown::table::with_formulas;
use crate::{Delimiters, assets};

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Stands before the paths of pictures.
    pub base: String,
    pub delimiters: Delimiters,
}

/// A block, or references that follow each other.
enum Unit<'a> {
    Block(&'a Block),
    References(&'a [Block]),
}

fn units(blocks: &[Block]) -> impl Iterator<Item = Unit<'_>> {
    blocks.chunk_by(|a, b| a.kind == Kind::RefText && b.kind == Kind::RefText).map(|group| match group[0].kind {
        Kind::RefText => Unit::References(group),
        _ => Unit::Block(&group[0]),
    })
}

impl Unit<'_> {
    /// The place, in thousandths of the page.
    fn place(&self) -> Option<[i64; 4]> {
        let bbox = match self {
            Self::Block(block) if block.kind.parts().is_some() => block.body()?.bbox?,
            Self::Block(block) => block.bbox?,
            Self::References(blocks) => {
                let around = |a: BBox, b: BBox| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
                blocks.iter().filter_map(|block| block.bbox).reduce(around)?
            }
        };
        Some(bbox.map(|value| (value * 1000.0) as i64))
    }
}

fn is_absent<T>(value: &Option<T>) -> bool {
    value.is_none()
}

/// The entries of a list with how deep they are in it.
fn leaves(block: &Block, depth: usize) -> Vec<(&Block, usize)> {
    let one = |child| if is_inner(block, child) { leaves(child, depth + 1) } else { vec![(child, depth)] };
    block.children().iter().flat_map(one).collect()
}

/// Whether it is a list in a list.
fn is_inner(block: &Block, child: &Block) -> bool {
    child.kind == block.kind
}

/// The captions or notes of a figure by their numbers.
fn notes(block: &Block, kind: Kind) -> Vec<&Block> {
    let mut found: Vec<&Block> = block.children().iter().filter(|child| child.kind == kind).collect();
    found.sort_by_key(|child| (child.index.is_none(), child.index));
    found
}

fn anchor(block: &Block) -> Option<String> {
    block.anchor.as_deref().map(pyext::strip).filter(|name| !name.is_empty()).map(str::to_string)
}

fn kind_of(block: &Block) -> Option<String> {
    block.sub_type.clone().filter(|kind| !kind.is_empty())
}

impl Options {
    fn picture(&self, block: &Block) -> String {
        assets::source(block, &self.base).map(|source| assets::quote(&source)).unwrap_or_default()
    }

    fn text(&self, block: &Block) -> String {
        inline::render(block.spans(), &self.delimiters)
    }

    fn html(&self, block: &Block) -> String {
        pyext::strip(&with_formulas(&block.plain(), &self.base, &self.delimiters)).to_string()
    }
}

/// Version 1: a flat list.
#[derive(Serialize)]
pub struct Item {
    #[serde(flatten)]
    content: ItemContent,
    #[serde(skip_serializing_if = "is_absent")]
    bbox: Option<[i64; 4]>,
    page_idx: usize,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ItemContent {
    Text {
        text: String,
        #[serde(skip_serializing_if = "is_absent")]
        text_level: Option<i64>,
        #[serde(skip_serializing_if = "is_absent")]
        anchor: Option<String>,
    },
    PageFootnote {
        text: String,
        #[serde(skip_serializing_if = "is_absent")]
        anchor: Option<String>,
    },
    Header {
        text: String,
    },
    Footer {
        text: String,
    },
    PageNumber {
        text: String,
    },
    AsideText {
        text: String,
    },
    Equation {
        img_path: String,
        #[serde(skip_serializing_if = "is_absent")]
        text: Option<String>,
        #[serde(skip_serializing_if = "is_absent")]
        text_format: Option<&'static str>,
    },
    List {
        sub_type: String,
        list_items: Vec<String>,
    },
    Index {
        list_items: Vec<String>,
    },
    Image {
        img_path: String,
        image_caption: Vec<String>,
        image_footnote: Vec<String>,
        #[serde(skip_serializing_if = "is_absent")]
        content: Option<String>,
        #[serde(skip_serializing_if = "is_absent")]
        sub_type: Option<String>,
    },
    Table {
        img_path: String,
        table_caption: Vec<String>,
        table_footnote: Vec<String>,
        #[serde(skip_serializing_if = "is_absent")]
        table_body: Option<String>,
    },
    Chart {
        img_path: String,
        content: String,
        chart_caption: Vec<String>,
        chart_footnote: Vec<String>,
        #[serde(skip_serializing_if = "is_absent")]
        sub_type: Option<String>,
    },
    Code {
        sub_type: &'static str,
        code_body: String,
        code_caption: Vec<String>,
        code_footnote: Vec<String>,
    },
}

/// The blocks of all pages, one after the other.
pub fn render(pages: &[Page], options: &Options) -> Vec<Item> {
    let item = |page: usize, unit: Unit| {
        let bbox = unit.place();
        Some(Item { content: options.item(&unit)?, bbox, page_idx: page })
    };
    pages.iter().flat_map(|page| units(&page.blocks).filter_map(move |unit| item(page.index, unit))).collect()
}

impl Options {
    fn item(&self, unit: &Unit) -> Option<ItemContent> {
        let texts = |blocks: &mut dyn Iterator<Item = &Block>| {
            blocks.filter(|block| !block.spans().is_empty()).map(|block| self.text(block)).collect()
        };
        let block = match unit {
            Unit::Block(block) => *block,
            Unit::References(blocks) => {
                return Some(ItemContent::List { sub_type: "ref_text".into(), list_items: texts(&mut blocks.iter()) });
            }
        };
        let notes = |kind| notes(block, kind).into_iter().map(|child| self.text(child)).collect();
        let body = || block.body();
        let filled = |text: String| Some(text).filter(|text| !text.is_empty());
        Some(match block.kind {
            Kind::Text => ItemContent::Text { text: self.text(block), text_level: None, anchor: anchor(block) },
            Kind::DocTitle | Kind::ParagraphTitle => {
                ItemContent::Text { text: self.text(block), text_level: block.level, anchor: anchor(block) }
            }
            Kind::PageFootnote => ItemContent::PageFootnote { text: self.text(block), anchor: anchor(block) },
            Kind::Header => ItemContent::Header { text: self.text(block) },
            Kind::Footer => ItemContent::Footer { text: self.text(block) },
            Kind::PageNumber => ItemContent::PageNumber { text: self.text(block) },
            Kind::AsideText => ItemContent::AsideText { text: self.text(block) },
            Kind::Equation => {
                let text = filled(pyext::strip(&block.plain()).to_string());
                let text_format = text.is_some().then_some("latex");
                ItemContent::Equation { img_path: self.picture(block), text, text_format }
            }
            Kind::List => ItemContent::List {
                sub_type: kind_of(block).unwrap_or_else(|| "text".into()),
                list_items: texts(&mut leaves(block, 0).into_iter().map(|(leaf, _)| leaf)),
            },
            Kind::Index => ItemContent::Index { list_items: self.contents(block) },
            Kind::Image => ItemContent::Image {
                img_path: self.picture(body()?),
                image_caption: notes(Kind::ImageCaption),
                image_footnote: notes(Kind::ImageFootnote),
                content: filled(self.html(body()?)),
                sub_type: kind_of(block),
            },
            Kind::Table => ItemContent::Table {
                img_path: self.picture(body()?),
                table_caption: notes(Kind::TableCaption),
                table_footnote: notes(Kind::TableFootnote),
                table_body: filled(self.html(body()?)),
            },
            Kind::Chart => ItemContent::Chart {
                img_path: self.picture(body()?),
                content: self.html(body()?),
                chart_caption: notes(Kind::ChartCaption),
                chart_footnote: notes(Kind::ChartFootnote),
                sub_type: kind_of(block),
            },
            Kind::Code => {
                let is_algorithm = body()?.kind == Kind::AlgorithmBody;
                ItemContent::Code {
                    sub_type: if is_algorithm { "algorithm" } else { "code" },
                    code_body: if is_algorithm { self.text(body()?) } else { body()?.plain() },
                    code_caption: notes(Kind::CodeCaption),
                    code_footnote: notes(Kind::CodeFootnote),
                }
            }
            _ => return None,
        })
    }

    fn contents(&self, block: &Block) -> Vec<String> {
        let line = |(leaf, depth): (&Block, usize)| {
            let label = inline::render(&items::without_page(leaf.spans()), &self.delimiters);
            let label = pyext::strip(&label);
            let anchor = leaf.anchor.as_deref().filter(|anchor| !anchor.is_empty());
            let label = match anchor {
                _ if label.is_empty() => return None,
                Some(anchor) => link_inside(label, anchor),
                None => label.to_string(),
            };
            Some(format!("{}- {label}", "    ".repeat(depth)))
        };
        leaves(block, 0).into_iter().filter_map(line).collect()
    }
}

/// Version 2: a list for each page, with the text in pieces.
#[derive(Serialize)]
pub struct Entry {
    #[serde(flatten)]
    content: EntryContent,
    #[serde(skip_serializing_if = "is_absent")]
    anchor: Option<String>,
    #[serde(skip_serializing_if = "is_absent")]
    sub_type: Option<String>,
    #[serde(skip_serializing_if = "is_absent")]
    bbox: Option<[i64; 4]>,
}

#[derive(Serialize)]
#[serde(tag = "type", content = "content", rename_all = "snake_case")]
enum EntryContent {
    Paragraph {
        paragraph_content: Vec<Piece>,
    },
    Title {
        title_content: Vec<Piece>,
        level: Option<i64>,
    },
    PageFootnote {
        page_footnote_content: Vec<Piece>,
    },
    PageHeader {
        page_header_content: Vec<Piece>,
    },
    PageFooter {
        page_footer_content: Vec<Piece>,
    },
    PageNumber {
        page_number_content: Vec<Piece>,
    },
    PageAsideText {
        page_aside_text_content: Vec<Piece>,
    },
    EquationInterline {
        math_content: String,
        math_type: &'static str,
        image_source: Source,
    },
    List {
        list_type: &'static str,
        list_items: Vec<Line>,
        #[serde(skip_serializing_if = "is_absent")]
        attribute: Option<&'static str>,
    },
    Index {
        list_type: &'static str,
        list_items: Vec<Line>,
    },
    Image {
        image_source: Source,
        image_caption: Vec<Piece>,
        image_footnote: Vec<Piece>,
        #[serde(skip_serializing_if = "is_absent")]
        content: Option<String>,
    },
    Table {
        image_source: Source,
        table_caption: Vec<Piece>,
        table_footnote: Vec<Piece>,
        html: String,
        table_type: &'static str,
        table_nest_level: u8,
    },
    Chart {
        image_source: Source,
        content: String,
        chart_caption: Vec<Piece>,
        chart_footnote: Vec<Piece>,
    },
    Algorithm {
        algorithm_caption: Vec<Piece>,
        algorithm_content: Vec<Piece>,
        algorithm_footnote: Vec<Piece>,
    },
    Code {
        code_caption: Vec<Piece>,
        code_content: Vec<Piece>,
        code_footnote: Vec<Piece>,
        code_language: String,
    },
}

#[derive(Serialize)]
struct Source {
    path: String,
}

#[derive(Serialize)]
struct Line {
    item_type: &'static str,
    item_content: Vec<Piece>,
    #[serde(skip_serializing_if = "is_absent")]
    anchor: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Piece {
    Text {
        content: String,
        #[serde(skip_serializing_if = "Styles::is_empty")]
        style: Styles,
    },
    EquationInline {
        content: String,
    },
    CodeInline {
        content: String,
    },
    Hyperlink {
        content: String,
        url: String,
        /// Of a link that is one piece of text.
        #[serde(skip_serializing_if = "Styles::is_empty")]
        style: Styles,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        children: Vec<Piece>,
    },
}

fn pieces(spans: &[Span]) -> Vec<Piece> {
    let one = |span: &Span| match span {
        Span::Text { content, styles } => Piece::Text { content: content.clone(), style: *styles },
        Span::Equation { content } => Piece::EquationInline { content: pyext::strip(content).into() },
        Span::Code { content } => Piece::CodeInline { content: content.clone() },
        Span::Link { url, content } => {
            let (style, children) = match content.as_slice() {
                [Span::Text { styles, .. }] => (*styles, Vec::new()),
                _ => (Styles::NONE, pieces(content)),
            };
            Piece::Hyperlink { content: span::plain(content), url: url.clone(), style, children }
        }
    };
    spans.iter().map(one).collect()
}

fn lines<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Vec<Line> {
    let shown = blocks.into_iter().filter(|block| !block.spans().is_empty());
    shown.map(|block| Line { item_type: "text", item_content: pieces(block.spans()), anchor: None }).collect()
}

/// Whether all entries that are least deep have numbers.
fn is_ordered(leaves: &[(&Block, usize)]) -> bool {
    let least = leaves.iter().map(|(_, depth)| *depth).min();
    let outer = leaves.iter().filter(|(leaf, depth)| Some(*depth) == least && !pyext::strip(&leaf.plain()).is_empty());
    let marks: Vec<Mark> = outer.map(|(leaf, _)| items::parse(leaf.spans()).mark).collect();
    !marks.is_empty() && marks.iter().all(|mark| matches!(mark, Mark::Number(..)))
}

/// The blocks of each page.
pub fn render_v2(pages: &[Page], options: &Options) -> Vec<Vec<Entry>> {
    let entry = |unit: Unit| {
        let block = match unit {
            Unit::Block(block) => Some(block),
            Unit::References(_) => None,
        };
        let is_named = |block: &&Block| {
            matches!(block.kind, Kind::Text | Kind::DocTitle | Kind::ParagraphTitle | Kind::PageFootnote)
        };
        let has_kind = |block: &&Block| matches!(block.kind, Kind::Image | Kind::Chart);
        Some(Entry {
            content: options.entry(&unit)?,
            anchor: block.filter(is_named).and_then(anchor),
            sub_type: block.filter(has_kind).and_then(kind_of),
            bbox: unit.place(),
        })
    };
    pages.iter().map(|page| units(&page.blocks).filter_map(entry).collect()).collect()
}

impl Options {
    fn entry(&self, unit: &Unit) -> Option<EntryContent> {
        const REFERENCES: &str = "reference_list";
        const TEXT: &str = "text_list";
        let block = match unit {
            Unit::Block(block) => *block,
            Unit::References(blocks) => {
                return Some(EntryContent::List { list_type: REFERENCES, list_items: lines(*blocks), attribute: None });
            }
        };
        let own = || pieces(block.spans());
        let notes = |kind| notes(block, kind).into_iter().flat_map(|child| pieces(child.spans())).collect();
        let source = |block| Source { path: self.picture(block) };
        let body = || block.body();
        Some(match block.kind {
            Kind::Text => EntryContent::Paragraph { paragraph_content: own() },
            Kind::DocTitle | Kind::ParagraphTitle => EntryContent::Title { title_content: own(), level: block.level },
            Kind::PageFootnote => EntryContent::PageFootnote { page_footnote_content: own() },
            Kind::Header => EntryContent::PageHeader { page_header_content: own() },
            Kind::Footer => EntryContent::PageFooter { page_footer_content: own() },
            Kind::PageNumber => EntryContent::PageNumber { page_number_content: own() },
            Kind::AsideText => EntryContent::PageAsideText { page_aside_text_content: own() },
            Kind::Equation => EntryContent::EquationInterline {
                math_content: pyext::strip(&block.plain()).into(),
                math_type: "latex",
                image_source: source(block),
            },
            Kind::List => {
                let leaves = leaves(block, 0);
                let list_items = lines(leaves.iter().map(|(leaf, _)| *leaf));
                if block.sub_type.as_deref() == Some("ref_text") {
                    return Some(EntryContent::List { list_type: REFERENCES, list_items, attribute: None });
                }
                let attribute = Some(if is_ordered(&leaves) { "ordered" } else { "unordered" });
                EntryContent::List { list_type: TEXT, list_items, attribute }
            }
            Kind::Index => {
                let line = |(leaf, _): (&Block, usize)| {
                    let spans = items::without_page(leaf.spans());
                    let line = || Line { item_type: "text", item_content: pieces(&spans), anchor: anchor(leaf) };
                    (!spans.is_empty()).then(line)
                };
                let list_items = leaves(block, 0).into_iter().filter_map(line).collect();
                EntryContent::Index { list_type: TEXT, list_items }
            }
            Kind::Image => EntryContent::Image {
                image_source: source(body()?),
                image_caption: notes(Kind::ImageCaption),
                image_footnote: notes(Kind::ImageFootnote),
                content: Some(self.html(body()?)).filter(|html| !html.is_empty() || kind_of(block).is_some()),
            },
            Kind::Table => {
                let html = self.html(body()?);
                let is_nested = re!(r"(?i)<table\b").count(&html) > 1;
                let is_complex = is_nested || re!(r"(?i)\b(?:rowspan|colspan)\b").is_match(&html);
                EntryContent::Table {
                    image_source: source(body()?),
                    table_caption: notes(Kind::TableCaption),
                    table_footnote: notes(Kind::TableFootnote),
                    html,
                    table_type: if is_complex { "complex_table" } else { "simple_table" },
                    table_nest_level: if is_nested { 2 } else { 1 },
                }
            }
            Kind::Chart => EntryContent::Chart {
                image_source: source(body()?),
                content: self.html(body()?),
                chart_caption: notes(Kind::ChartCaption),
                chart_footnote: notes(Kind::ChartFootnote),
            },
            Kind::Code => {
                let (caption, note) = (notes(Kind::CodeCaption), notes(Kind::CodeFootnote));
                match &body()?.content {
                    Content::Spans(spans) => EntryContent::Algorithm {
                        algorithm_caption: caption,
                        algorithm_content: pieces(spans),
                        algorithm_footnote: note,
                    },
                    _ => {
                        let mut content = Vec::new();
                        span::push_text(&mut content, &body()?.plain(), Styles::NONE);
                        EntryContent::Code {
                            code_caption: caption,
                            code_content: pieces(&content),
                            code_footnote: note,
                            code_language: block.language.clone().filter(|l| !l.is_empty()).unwrap_or("txt".into()),
                        }
                    }
                }
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn text(kind: Kind, content: &str) -> Block {
        Block::new(kind, Some([0.1, 0.2, 0.3, 0.4]), Content::Spans(vec![Span::text(content)]))
    }

    #[test]
    fn references_are_one_list() {
        let blocks = vec![text(Kind::RefText, "[1] a"), text(Kind::RefText, "[2] b"), text(Kind::Text, "c")];
        let found = serde_json::to_value(render(&[Page { index: 3, blocks }], &Options::default())).unwrap();
        assert_eq!(found[0]["list_items"].as_array().unwrap().len(), 2);
        assert_eq!(found[1], json!({"type": "text", "text": "c", "bbox": [100, 200, 300, 400], "page_idx": 3}));
    }

    #[test]
    fn lists_with_numbers() {
        let inner = Block::new(Kind::List, None, Content::Blocks(vec![text(Kind::Text, "- x")]));
        let list = Block::new(Kind::List, None, Content::Blocks(vec![text(Kind::Text, "1. a"), inner]));
        let found = serde_json::to_value(render_v2(&[Page { index: 0, blocks: vec![list] }], &Options::default()));
        let list = &found.unwrap()[0][0];
        assert_eq!(list["content"]["attribute"], "ordered");
        assert_eq!(list["content"]["list_items"][1]["item_content"], json!([{"type": "text", "content": "- x"}]));
        assert!(list.get("bbox").is_none());
    }
}
