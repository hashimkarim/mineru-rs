//! Reads the JSON that MinerU writes for a document (`docvortex.middle`), with
//! the checks that keep a wrong tree of blocks out: `MiddleJson.from_dict`.

use pyext::url::{Local, OFFICE_LINK_SCHEMES, picture_link, safe_link};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::block as blocks;
use crate::block::{BBox, Block, Content, Kind, Picture};
use crate::document::{Document, PageLayout, Properties, TextSource, Tier, Transform, values};
use crate::post::Page;
use crate::span::{self, Span, Styles};

#[derive(Clone, Debug, PartialEq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

fn wrong<T>(text: impl Into<String>) -> Result<T> {
    Err(Error(text.into()))
}

fn check(is_good: bool, text: &str) -> Result<()> {
    if is_good { Ok(()) } else { wrong(text) }
}

fn from<T: serde::de::DeserializeOwned>(value: Value) -> Result<T> {
    serde_json::from_value(value).map_err(|error| Error(error.to_string()))
}

/// The kinds of files that a document can come from.
const SUFFIXES: &[&str] = &[
    "pdf", "doc", "docx", "ppt", "pptx", "xls", "xlsx", "rtf", "csv", "tsv", "epub", "html", "mhtml", "ofd", "odt",
    "ods", "odp", "tex", "pages", "numbers", "key",
];
const COUNTED: &[&str] = &["physical", "declared", "slide", "sheet", "spine", "logical"];

fn one_of(value: &str, all: &'static [&'static str]) -> Result<&'static str> {
    all.iter().find(|known| **known == value).copied().ok_or_else(|| Error(format!("unknown value: {value}")))
}

#[derive(Deserialize)]
struct RawDocument {
    schema: String,
    schema_version: String,
    metadata: RawMetadata,
    #[serde(default)]
    extensions: Map<String, Value>,
    pages: Vec<RawPage>,
    is_full_document: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMetadata {
    file_suffix: String,
    #[serde(rename = "producer")]
    _producer: Map<String, Value>,
    document: Option<RawProperties>,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct RawProperties {
    title: Option<String>,
    authors: Vec<String>,
    subject: Option<String>,
    keywords: Vec<String>,
    description: Option<String>,
    languages: Vec<String>,
    identifiers: Vec<String>,
    publisher: Option<String>,
    created_at: Option<String>,
    modified_at: Option<String>,
    creator_application: Option<String>,
    producer_application: Option<String>,
    page_count: Option<usize>,
    page_count_kind: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPage {
    page_idx: usize,
    #[serde(default)]
    blocks: Vec<RawBlock>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBlock {
    #[serde(rename = "type")]
    kind: String,
    index: Option<usize>,
    bbox: Option<BBox>,
    image_base64: Option<String>,
    image_path: Option<String>,
    image_url: Option<String>,
    content: Value,
    continues_prev: Option<bool>,
    anchor: Option<String>,
    level: Option<i64>,
    sub_type: Option<String>,
    guess_lang: Option<String>,
    cell_merge: Option<Vec<u8>>,
}

#[derive(Deserialize)]
struct RawLayout {
    pages: Vec<RawLayoutPage>,
}

#[derive(Deserialize)]
struct RawLayoutPage {
    page_idx: usize,
    width_pt: f64,
    height_pt: f64,
    #[serde(default)]
    image_rotations: std::collections::BTreeMap<usize, i32>,
}

/// Reads a document. Only what this version writes is understood.
pub fn document(text: &str) -> Result<Document> {
    value(serde_json::from_str(text).map_err(|error| Error(error.to_string()))?)
}

pub fn value(value: Value) -> Result<Document> {
    let raw: RawDocument = from(value)?;
    check(
        raw.schema == "docvortex.middle" && raw.schema_version == "2.1",
        "Expected docvortex.middle schema version 2.1; reparse the source document",
    )?;
    let suffix = one_of(&raw.metadata.file_suffix, SUFFIXES)?;
    let pages = raw.pages.into_iter().map(page).collect::<Result<Vec<_>>>()?;
    check(pages.is_sorted_by(|a, b| a.index < b.index), "page_idx values must be strictly increasing")?;
    if matches!(suffix, "pdf" | "ofd") {
        pages.iter().flat_map(|page| &page.blocks).try_for_each(has_boxes)?;
    }
    let mut extensions = raw.extensions;
    let mineru = extensions.remove("mineru").unwrap_or_default();
    let named = |name: &str| mineru.get(name).and_then(Value::as_str);
    let tier = match named("tier") {
        Some("flash") => Tier::Flash,
        Some("basic") => Tier::Basic,
        Some("standard") => Tier::Standard,
        Some("advanced") => Tier::Advanced,
        _ => return wrong("the document lacks its tier"),
    };
    let source = match named("parse_mode") {
        Some("txt") => TextSource::Txt,
        Some("ocr") => TextSource::Ocr,
        _ => return wrong("the document lacks its parse mode"),
    };
    Ok(Document {
        suffix,
        properties: raw.metadata.document.map(properties).transpose()?.unwrap_or_default(),
        tier,
        source,
        layout: extensions.remove("docvortex_layout").map(layout).transpose()?,
        transforms: extensions.remove("mineru_source_transforms").map(transforms).transpose()?.unwrap_or_default(),
        pages,
        is_full: raw.is_full_document,
        image_plan: extensions.remove("mineru_single_page_image_plan"),
        divided: None,
        markdown: None,
    })
}

fn properties(raw: RawProperties) -> Result<Properties> {
    let list = |all: Vec<String>| values(all.iter().map(String::as_str));
    Ok(Properties {
        damage: Vec::new(),
        title: raw.title,
        authors: list(raw.authors),
        subject: raw.subject,
        keywords: list(raw.keywords),
        description: raw.description,
        languages: list(raw.languages),
        identifiers: list(raw.identifiers),
        publisher: raw.publisher,
        created_at: raw.created_at,
        modified_at: raw.modified_at,
        creator_application: raw.creator_application,
        producer_application: raw.producer_application,
        page_count: raw.page_count,
        page_count_kind: raw.page_count_kind.map(|kind| one_of(&kind, COUNTED)).transpose()?,
    })
}

fn layout(value: Value) -> Result<Vec<PageLayout>> {
    let whole = |length: f64| crate::document::whole_points(length).ok_or_else(|| Error("a page has no size".into()));
    let page = |raw: RawLayoutPage| {
        Ok(PageLayout {
            index: raw.page_idx,
            width_pt: whole(raw.width_pt)?,
            height_pt: whole(raw.height_pt)?,
            image_rotations: raw.image_rotations.into_iter().collect(),
        })
    };
    from::<RawLayout>(value)?.pages.into_iter().map(page).collect()
}

fn transforms(value: Value) -> Result<Vec<Transform>> {
    let mut all: Vec<Transform> = from::<std::collections::HashMap<usize, [[f64; 3]; 3]>>(value)?.into_iter().collect();
    all.sort_by_key(|transform| transform.0);
    Ok(all)
}

fn page(raw: RawPage) -> Result<Page> {
    let blocks = raw.blocks.into_iter().map(|raw| block(raw, true)).collect::<Result<Vec<_>>>()?;
    check(blocks.iter().all(|block| block.index.is_some()), "top-level block index is required")?;
    check(blocks.is_sorted_by(|a, b| a.index < b.index), "top-level block indices must be strictly increasing")?;
    Ok(Page { index: raw.page_idx, blocks })
}

/// Pages of a fixed size need the place of everything on them.
fn has_boxes(block: &Block) -> Result<()> {
    check(block.bbox.is_some(), "Fixed-layout top-level block requires bbox")?;
    if block.kind.parts().is_some() {
        check(block.body().is_some_and(|body| body.bbox.is_some()), "the body of a figure requires bbox")?;
        check(block.bbox == block.enclosing(), "the bbox of a figure must equal the bounds of its parts")?;
    }
    Ok(())
}

/// Whether a block may stand directly in one of the kind `outer`, or on a page.
fn may_stand_in(kind: Kind, outer: Option<Kind>) -> bool {
    use Kind::*;
    match outer {
        None => {
            kind.is_marginal()
                || kind.is_title()
                || kind.parts().is_some()
                || matches!(kind, Text | RefText | Equation | List | Index)
        }
        Some(List) => matches!(kind, Text | RefText | List),
        Some(Index) => kind.is_title() || matches!(kind, Text | Index),
        Some(Code) if kind == AlgorithmBody => true,
        Some(outer) => outer.parts().is_some_and(|parts| parts.contains(&kind)),
    }
}

fn block(raw: RawBlock, is_top: bool) -> Result<Block> {
    use Kind::*;
    let kind = Kind::named(&raw.kind).ok_or_else(|| Error(format!("unknown type of block: {}", raw.kind)))?;
    if is_top {
        check(may_stand_in(kind, None), "a block of this type cannot stand on a page")?;
    } else {
        check(raw.continues_prev.is_none(), "nested blocks must not contain continues_prev")?;
    }
    if let Some([left, top, right, bottom]) = raw.bbox {
        let is_good =
            [left, top, right, bottom].iter().all(|x| (0.0..=1.0).contains(x)) && right > left && bottom > top;
        check(is_good, "bbox values must be normalized coordinates")?;
    }
    let content = match kind {
        List | Index | Image | Table | Chart | Code => {
            let children: Vec<RawBlock> = from(raw.content)?;
            let children = children.into_iter().map(|raw| block(raw, false)).collect::<Result<Vec<_>>>()?;
            let fits = children.iter().all(|child| may_stand_in(child.kind, Some(kind)));
            check(fits, "a block of this type cannot stand in its parent")?;
            Content::Blocks(children)
        }
        Equation | ImageBody | TableBody | ChartBody | CodeBody => Content::Plain(from(raw.content)?),
        _ => Content::Spans(spans(from(raw.content)?)?),
    };
    let block = Block {
        index: raw.index,
        image: blocks::Image {
            // Text that is no picture cannot be shown either.
            inline: raw.image_base64.as_deref().and_then(Picture::from_uri),
            path: raw.image_path,
            url: raw.image_url,
        },
        continues: raw.continues_prev,
        anchor: raw.anchor,
        level: raw.level,
        sub_type: raw.sub_type,
        language: raw.guess_lang,
        cell_merge: raw.cell_merge,
        ..Block::new(kind, raw.bbox, content)
    };
    is_consistent(&block)?;
    Ok(block)
}

fn is_consistent(block: &Block) -> Result<()> {
    if let Some(path) = &block.image.path {
        check(is_safe_path(path), "unsafe path of a picture")?;
    }
    if let Some(url) = &block.image.url {
        check(picture_link(url).is_some(), "unsafe address of a picture")?;
    }
    let level = block.level;
    match block.kind {
        Kind::DocTitle => check(level == Some(1), "a document title has level 1")?,
        Kind::ParagraphTitle => {
            check(level.is_some_and(|level| (2..=6).contains(&level)), "a heading has a level from 2 to 6")?;
        }
        Kind::Table => {
            let flags = block.cell_merge.as_deref().unwrap_or_default();
            check(flags.iter().all(|flag| *flag <= 1), "cell_merge has flags")?;
        }
        _ => {}
    }
    if block.kind.parts().is_none() {
        return Ok(());
    }
    use Kind::*;
    let is_body = |b: &&Block| matches!(b.kind, ImageBody | TableBody | ChartBody | CodeBody | AlgorithmBody);
    let mut bodies = block.children().iter().filter(is_body);
    let (Some(body), None) = (bodies.next(), bodies.next()) else { return wrong("a figure has exactly one body") };
    check(block.index.is_none() || block.index == body.index, "the index of a body must equal that of its parent")?;
    if block.kind == Code {
        let language = block.language.as_deref();
        let is_good = match block.sub_type.as_deref() {
            Some("code") => body.kind == CodeBody && language.is_some_and(|l| !pyext::strip(l).is_empty()),
            Some("algorithm") => body.kind == AlgorithmBody && language.is_none(),
            _ => false,
        };
        check(is_good, "a listing must match its sub_type")?;
    }
    Ok(())
}

/// Whether a path stays below the folder of the document:
/// `validate_image_sidecar_path`.
pub fn is_safe_path(path: &str) -> bool {
    let has_drive = path.as_bytes().get(1) == Some(&b':');
    !path.is_empty()
        && path != "."
        && !path.contains(|c: char| c < ' ' || c == '\x7f' || c == '\\')
        && !path.starts_with('/')
        && !has_drive
        && path.split('/').all(|part| part != "..")
        && pyext::url::Url::split(path).is_some_and(|url| url.scheme.is_empty() && url.place.is_empty())
}

fn spans(all: Vec<Span>) -> Result<Vec<Span>> {
    fn one(span: Span, is_inner: bool) -> Result<Span> {
        match &span {
            Span::Text { content, styles } => {
                check(!content.is_empty(), "a piece of text is empty")?;
                check(!styles.has(Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT)), "text cannot be both up and down")?;
            }
            Span::Equation { content } => check(!pyext::strip(content).is_empty(), "a formula is empty")?,
            Span::Code { content } => check(!content.is_empty(), "a piece of code is empty")?,
            Span::Link { url, content } => {
                check(!is_inner && !content.is_empty(), "a link is empty or in a link")?;
                let Some(url) = safe_link(url, OFFICE_LINK_SCHEMES, Local::BELOW) else {
                    return wrong("hyperlink span url is unsafe or malformed");
                };
                let content = content.iter().map(|span| one(span.clone(), true)).collect::<Result<_>>()?;
                return Ok(Span::Link { url, content });
            }
        }
        Ok(span)
    }
    Ok(span::normalize(all.into_iter().map(|span| one(span, false)).collect::<Result<_>>()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_blocks(blocks: &str) -> String {
        format!(
            r#"{{"metadata": {{"file_suffix": "docx", "producer": {{"name": "a", "version": "1"}}}}, "extensions":
            {{"mineru": {{"tier": "flash", "parse_mode": "txt"}}}}, "pages": [{{"page_idx": 0, "blocks": [{blocks}]}}],
            "is_full_document": true, "schema": "docvortex.middle", "schema_version": "2.1"}}"#
        )
    }

    #[test]
    fn what_is_written_can_be_read() {
        let blocks = r##"{"type": "paragraph_title", "index": 0, "content": [{"type": "text", "content": "a", "styles":
            ["bold"]}], "level": 2}, {"type": "image", "index": 1, "content": [{"type": "image_body", "index": 1,
            "image_base64": "data:image/png;base64,AAAA", "content": ""}, {"type": "image_caption", "index": 2,
            "content": [{"type": "hyperlink", "url": "#x", "content": [{"type": "text", "content": "b"}]}]}]}"##;
        let read = document(&with_blocks(blocks)).unwrap();
        let again = document(&serde_json::to_string(&read).unwrap()).unwrap();
        assert_eq!(read.pages, again.pages);
        assert_eq!(read.pages[0].blocks[1].body().unwrap().image.inline.as_ref().unwrap().data[..], [0, 0, 0]);
    }

    #[test]
    fn wrong_trees_are_refused() {
        let text = r#"{"type": "text", "index": 0, "content": []}"#;
        assert!(document(&with_blocks(text)).is_ok());
        for blocks in [
            r#"{"type": "text", "content": []}"#.to_string(),
            format!("{text}, {text}"),
            r#"{"type": "image", "index": 0, "content": []}"#.into(),
            r#"{"type": "list", "index": 0, "content": [{"type": "header", "content": []}]}"#.into(),
            r#"{"type": "text", "index": 0, "content": [], "extra": 1}"#.into(),
            r#"{"type": "text", "index": 0, "content": [], "bbox": [0.5, 0, 0.2, 1]}"#.into(),
            r#"{"type": "equation", "index": 0, "content": "", "image_path": "../a.png"}"#.into(),
        ] {
            assert!(document(&with_blocks(&blocks)).is_err(), "{blocks}");
        }
    }
}
