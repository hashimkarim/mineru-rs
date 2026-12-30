//! Documents as bytes, for the way out of the process that read a file.

use wire::{Broken, Bytes, Result, Wire, choice, record};

use crate::block::{Block, Content, Hints, Image, InlineImages, Kind, Picture, Place, Structure};
use crate::document::{Divided, Document, PageLayout, Properties, TextSource, Tier};
use crate::post::Page;
use crate::span::{Span, Styles};

choice! {
    Tier { Flash, Basic, Standard, Advanced, PaddleOcrVl }
    TextSource { Txt, Ocr }
}

record! {
    Properties {
        title, authors, subject, keywords, description, languages, identifiers, publisher, created_at, modified_at,
        creator_application, producer_application, page_count, page_count_kind, damage,
    }
    PageLayout { index, width_pt, height_pt, image_rotations }
    Divided { pdf, plan }
    Page { index, blocks }
    Block {
        kind, index, bbox, content, image, continues, anchor, level, sub_type, language, cell_merge, hints,
    }
    Picture { format, data }
    Image { inline, path, url }
    Hints {
        angle, lines, starts_reference, starts_paragraph, owner, glyphs, tagged_lines, is_vertical, inline_images,
        structure, is_numbered, is_ordered, start, label, sources, places,
    }
    Place { page, index, path, bbox }
    InlineImages { text, offsets, boxes }
    Structure { node, logical, parent, inferred_parent, is_backdrop, components }
}

impl Wire for Kind {
    fn put(&self, out: &mut Vec<u8>) {
        String::from(self.name()).put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Self::named(&from.get::<String>()?).ok_or(Broken)
    }
}

impl Wire for Content {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Plain(text) => {
                out.push(0);
                text.put(out);
            }
            Self::Spans(spans) => {
                out.push(1);
                spans.put(out);
            }
            Self::Blocks(blocks) => {
                out.push(2);
                blocks.put(out);
            }
        }
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(match from.get::<u8>()? {
            0 => Self::Plain(from.get()?),
            1 => Self::Spans(from.get()?),
            2 => Self::Blocks(from.get()?),
            _ => return Err(Broken),
        })
    }
}

impl Wire for Styles {
    fn put(&self, out: &mut Vec<u8>) {
        self.bits().put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(Self::from_bits(from.get()?))
    }
}

impl Wire for Span {
    fn put(&self, out: &mut Vec<u8>) {
        let (kind, text) = match self {
            Self::Text { content, .. } => (0, content),
            Self::Equation { content } => (1, content),
            Self::Code { content } => (2, content),
            Self::Link { url, .. } => (3, url),
        };
        out.push(kind);
        text.put(out);
        match self {
            Self::Text { styles, .. } => styles.put(out),
            Self::Link { content, .. } => content.put(out),
            Self::Equation { .. } | Self::Code { .. } => {}
        }
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        let (kind, content): (u8, String) = from.get()?;
        Ok(match kind {
            0 => Self::Text { content, styles: from.get()? },
            1 => Self::Equation { content },
            2 => Self::Code { content },
            3 => Self::Link { url: content, content: from.get()? },
            _ => return Err(Broken),
        })
    }
}

impl Wire for Document {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            suffix,
            properties,
            tier,
            source,
            layout,
            transforms,
            pages,
            is_full,
            image_plan,
            divided,
            markdown,
        } = self;
        suffix.put(out);
        properties.put(out);
        (*tier, *source).put(out);
        layout.put(out);
        transforms.put(out);
        pages.put(out);
        is_full.put(out);
        image_plan.as_ref().map(|plan| plan.to_string()).put(out);
        divided.put(out);
        markdown.put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        let suffix = from.get()?;
        let properties = from.get()?;
        let (tier, source) = from.get()?;
        let layout = from.get()?;
        let transforms = from.get()?;
        let pages = from.get()?;
        let is_full = from.get()?;
        let plan: Option<String> = from.get()?;
        let image_plan = plan.map(|plan| serde_json::from_str(&plan)).transpose().map_err(|_| Broken)?;
        let divided = from.get()?;
        let markdown = from.get()?;
        Ok(Self { suffix, properties, tier, source, layout, transforms, pages, is_full, image_plan, divided, markdown })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documents_come_back() {
        let spans = vec![
            Span::Text { content: "a".into(), styles: Styles::BOLD.with(Styles::SUBSCRIPT) },
            Span::Link { url: "u".into(), content: vec![Span::Code { content: "c".into() }] },
            Span::Equation { content: "x^2".into() },
        ];
        let mut text = Block::new(Kind::Text, Some([0.1, 0.2, 0.3, 0.4]), Content::Spans(spans));
        text.hints.places = vec![Place { page: 1, index: 2, path: vec![3], bbox: [0.0; 4] }];
        text.hints.structure = Some(Structure { node: "n".into(), ..Structure::default() }.into());
        text.cell_merge = Some(vec![0, 1]);
        let mut figure = Block::new(Kind::Image, None, Content::Blocks(vec![text]));
        figure.image.inline = Some(Picture::webp(vec![1, 2, 3]));
        let document = Document {
            suffix: "pdf",
            properties: Properties { page_count_kind: Some("physical"), ..Properties::default() },
            tier: Tier::Basic,
            source: TextSource::Ocr,
            layout: Some(vec![PageLayout { index: 0, width_pt: 1, height_pt: 2, image_rotations: vec![(1, 90)] }]),
            transforms: vec![(0, [[0.5; 3]; 3])],
            pages: vec![Page { index: 4, blocks: vec![figure] }],
            is_full: false,
            image_plan: Some(serde_json::json!({"b": 0.1, "a": [1]})),
            divided: Some(Divided { pdf: vec![9].into(), plan: "{}".into() }),
            markdown: Some("# a".into()),
        };
        let back: Document = wire::value_of(&wire::bytes_of(&document)).unwrap();
        assert_eq!(format!("{back:?}"), format!("{document:?}"));
    }
}
