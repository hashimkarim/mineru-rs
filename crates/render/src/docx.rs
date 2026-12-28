//! Word files: the port of `render/_internal/docx`.

mod inline;
mod package;
mod picture;
mod size;
mod table;

use std::borrow::Cow;

use blocks::block::{Block, Kind};
use blocks::post::Page;
use blocks::span::{self, Span};
use pyext::{log, re};
use soup::Soup;

use crate::Mode;
use crate::anchors::{self, anchor, is_annotation};
use crate::files::Files;
use crate::items::{self, Mark};
use crate::plan::{Planned, plan};
use inline::{Bookmarks, Indent, Paragraph};
use package::Package;

const LOG: log::Logger = log::Logger("docx");
/// The width of a page without its margins, in twentieths of a point.
const WIDTH_TWIPS: i64 = 9638;

enum Error {
    /// This cannot be written, but something else may stand for it.
    Refused(String),
    /// Python stops here.
    Broken(String),
}

type Result<T> = std::result::Result<T, Error>;

/// Fails if a block can be written in no way, as Python does. `files` are the
/// pictures that are not in the document itself.
pub fn render(pages: &[Page], files: Option<&Files>) -> std::result::Result<Vec<u8>, String> {
    let bookmarks = Bookmarks::new(&anchors::all(pages));
    let mut writer = Writer { files, bookmarks, package: Package::default(), body: String::new(), shown: 0 };
    for planned in plan(pages, Mode::Default).iter().flatten() {
        if planned.is_removed || planned.block.kind.is_auxiliary() {
            continue;
        }
        writer.block(planned).map_err(|(Error::Refused(why) | Error::Broken(why))| {
            format!("page {}, block {:?}, {}: {why}", planned.page, planned.block.index, planned.block.kind.name())
        })?;
    }
    Ok(writer.package.finish(&writer.body))
}

struct Writer<'a> {
    files: Option<&'a Files>,
    bookmarks: Bookmarks,
    package: Package,
    body: String,
    /// How many pictures there are so far.
    shown: usize,
}

/// Puts another sign for those that XML cannot have.
fn clean(text: &str) -> String {
    let is_wrong = |c| matches!(c, '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}');
    text.replace(is_wrong, "\u{fffd}")
}

pub(crate) fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// For the value of an attribute.
pub(crate) fn escape(text: &str) -> String {
    let text = escape_text(text).replace('"', "&quot;");
    text.replace('\t', "&#9;").replace('\n', "&#10;").replace('\r', "&#13;")
}

fn millimetres(length: i64) -> i64 {
    (length as f64 * 36_000.0 / 635.0).round_ties_even() as i64
}

fn has_picture(block: &Block) -> bool {
    block.image.path.is_some() || block.image.inline.is_some() || block.image.url.is_some()
}

fn has_table(html: &str) -> bool {
    re!(r"(?i)<table\b").is_match(html)
}

/// What a picture shows, in words.
fn name_of<'a>(html: &str, kind: Option<&'a str>, other: &'a str) -> Cow<'a, str> {
    let text = if html.is_empty() { String::new() } else { Soup::parse(html).text(0, " ", true) };
    if text.is_empty() { kind.filter(|kind| !kind.is_empty()).unwrap_or(other).into() } else { text.into() }
}

impl Writer<'_> {
    fn add(&mut self, paragraph: &Paragraph) {
        paragraph.write(&mut self.body);
    }

    fn spans(&mut self, paragraph: &mut Paragraph, spans: &[Span]) {
        paragraph.spans(spans, &self.bookmarks, &mut self.package);
    }

    /// A paragraph with these spans to which links may lead.
    fn paragraph(&mut self, style: &'static str, spans: &[Span], block: &Block) {
        let mut paragraph = Paragraph::new(style);
        self.spans(&mut paragraph, spans);
        if let Some(name) = anchor(block).filter(|_| block.kind != Kind::RefText) {
            paragraph.mark(&mut self.bookmarks, name);
        }
        self.add(&paragraph);
    }

    fn plain(&mut self, style: &'static str, text: &str) {
        let mut paragraph = Paragraph::new(style);
        paragraph.plain(text);
        self.add(&paragraph);
    }

    fn block(&mut self, planned: &Planned) -> Result<()> {
        let block = &*planned.block;
        match block.kind {
            Kind::Text | Kind::RefText => self.paragraph("", &span::join(planned.parts.iter().copied()), block),
            Kind::DocTitle | Kind::ParagraphTitle => {
                const STYLES: [&str; 9] = [
                    "Heading1", "Heading2", "Heading3", "Heading4", "Heading5", "Heading6", "Heading7", "Heading8",
                    "Heading9",
                ];
                let level = block.level.unwrap_or(1).clamp(1, 9) as usize;
                self.paragraph(STYLES[level - 1], block.spans(), block);
            }
            Kind::PageFootnote => self.paragraph("DocVortexFootnote", block.spans(), block),
            Kind::Equation => self.equation(block)?,
            Kind::List => self.list(block, 0),
            Kind::Index => self.contents(block, 0),
            _ => {
                for child in block.children() {
                    if is_annotation(child.kind) {
                        let is_caption = child.kind.name().ends_with("caption");
                        let style = if is_caption { "DocVortexCaption" } else { "DocVortexFootnote" };
                        self.paragraph(style, child.spans(), child);
                    } else {
                        self.body(block, child)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn equation(&mut self, block: &Block) -> Result<()> {
        let latex = block.plain();
        let latex = pyext::strip(&latex);
        if !latex.is_empty() {
            let (formula, tag) = texmath::split_tag(latex);
            if let Ok(math) = texmath::omml(formula, true) {
                self.formula(&math.to_string(), tag);
                return Ok(());
            }
            LOG.warning(&format!("Word cannot show this formula: {latex}"));
        }
        if has_picture(block) {
            match self.picture(block, "formula") {
                Err(Error::Refused(_)) if !latex.is_empty() => {}
                done => return done,
            }
        }
        if latex.is_empty() {
            return Err(Error::Refused("the formula has neither LaTeX nor a picture".into()));
        }
        self.plain("DocVortexFormulaFallback", latex);
        Ok(())
    }

    fn formula(&mut self, math: &str, tag: Option<&str>) {
        let mut paragraph = Paragraph { is_formula: true, ..Paragraph::new("") };
        if let Some(tag) = tag {
            paragraph.tabs = Some((WIDTH_TWIPS / 2, WIDTH_TWIPS));
            paragraph.plain("\t");
            paragraph.content += math;
            paragraph.plain("\t");
            let is_whole = tag.starts_with('(') && tag.ends_with(')');
            paragraph.plain(&if is_whole { tag.to_string() } else { format!("({tag})") });
        } else {
            const CENTER: &str = "<m:oMathParaPr><m:jc m:val=\"center\"/></m:oMathParaPr>";
            paragraph.content = format!("<m:oMathPara>{CENTER}{math}</m:oMathPara>");
        }
        self.add(&paragraph);
    }

    fn list(&mut self, block: &Block, depth: i64) {
        for child in block.children() {
            if child.kind == Kind::List {
                self.list(child, depth + 1);
                continue;
            }
            let has_mark = items::parse(child.spans()).mark != Mark::None;
            let left = millimetres((depth + i64::from(has_mark)) * 6);
            let indent = Indent { left, hanging: has_mark.then(|| millimetres(6)) };
            let mut paragraph = Paragraph { indent: Some(indent), ..Paragraph::new("") };
            self.spans(&mut paragraph, child.spans());
            self.add(&paragraph);
        }
    }

    fn contents(&mut self, block: &Block, depth: i64) {
        for child in block.children() {
            if child.kind == Kind::Index {
                self.contents(child, depth + 1);
                continue;
            }
            let spans = items::without_page(child.spans());
            if spans.is_empty() {
                continue;
            }
            let indent = Indent { left: millimetres((depth + 1) * 6), hanging: Some(millimetres(4)) };
            let mut paragraph = Paragraph { indent: Some(indent), ..Paragraph::new("") };
            paragraph.plain("• ");
            paragraph.entry(&spans, child.anchor.as_deref(), &self.bookmarks, &mut self.package);
            self.add(&paragraph);
        }
    }

    fn body(&mut self, block: &Block, body: &Block) -> Result<()> {
        let content = body.plain();
        let is_blank = pyext::strip(&content).is_empty();
        let kind = block.sub_type.as_deref();
        match body.kind {
            Kind::ImageBody => self.picture(body, &name_of(&content, kind, "image")),
            Kind::TableBody if has_table(&content) => match table::write(self, &content) {
                Err(Error::Refused(why)) if has_picture(body) => {
                    LOG.warning(&why);
                    self.picture(body, "table")
                }
                done => done,
            },
            Kind::TableBody if !is_blank => {
                self.plain("DocVortexSpatialTable", &content);
                Ok(())
            }
            Kind::TableBody if has_picture(body) => self.picture(body, "table"),
            Kind::TableBody => Err(Error::Refused("the table has neither text nor a picture".into())),
            Kind::ChartBody => {
                let has_picture = has_picture(body);
                if has_picture {
                    self.picture(body, &name_of(&content, kind, "chart"))?;
                }
                if has_table(&content) {
                    return match table::write(self, &content) {
                        Err(Error::Refused(why)) if has_picture => {
                            LOG.warning(&why);
                            Ok(())
                        }
                        done => done,
                    };
                }
                if has_picture {
                    return Ok(());
                }
                if is_blank {
                    return Err(Error::Refused("the chart has neither content nor a picture".into()));
                }
                let mut paragraph = Paragraph::new("");
                self.spans(&mut paragraph, &[Span::text(content)]);
                self.add(&paragraph);
                Ok(())
            }
            Kind::AlgorithmBody => {
                let mut paragraph = Paragraph::new("DocVortexCode");
                self.spans(&mut paragraph, body.spans());
                self.add(&paragraph);
                Ok(())
            }
            _ => {
                self.plain("DocVortexCode", &content);
                Ok(())
            }
        }
    }

    fn picture(&mut self, block: &Block, name: &str) -> Result<()> {
        let image = &block.image;
        let mut paragraph = Paragraph::new("");
        let url = image.url.as_deref().filter(|url| !url.is_empty());
        if let (None, None, Some(url)) = (&image.path, &image.inline, url) {
            self.spans(&mut paragraph, &[Span::Link { url: url.into(), content: vec![Span::text(name)] }]);
        } else {
            let prepared = picture::of_block(image, self.files)?;
            let share = block.bbox.map(|bbox| bbox[2] - bbox[0]);
            paragraph.is_centered = true;
            paragraph.content = self.show(prepared, share, picture::WIDTH, name)?;
        }
        self.add(&paragraph);
        Ok(())
    }

    fn show(&mut self, prepared: picture::Prepared, share: Option<f64>, most: i64, name: &str) -> Result<String> {
        let shown = picture::show(prepared, share, most, name, self.shown + 1, &mut self.package)?;
        self.shown += 1;
        Ok(shown)
    }
}

#[cfg(test)]
mod tests {
    use blocks::block::Content;

    use super::*;

    /// The text of the document, without what is around it.
    fn write(blocks: Vec<Block>) -> std::result::Result<String, String> {
        let data = render(&[Page { index: 0, blocks }], None)?;
        let text = pack::Zip::open(&data).unwrap().read("word/document.xml").unwrap();
        let text = String::from_utf8(text).unwrap();
        let (_, body) = text.split_once("<w:body>").unwrap();
        Ok(body.split_once("<w:sectPr").unwrap().0.to_string())
    }

    #[test]
    fn formulas_with_numbers() {
        let formula = |latex: &str| write(vec![Block::new(Kind::Equation, None, Content::Plain(latex.into()))]);
        let numbered = formula("x \\tag{1}").unwrap();
        assert!(numbered.contains("<w:tab w:pos=\"4819\" w:val=\"center\"/>"), "{numbered}");
        assert!(numbered.ends_with("</m:oMath><w:r><w:tab/></w:r><w:r><w:t>(1)</w:t></w:r></w:p>"), "{numbered}");
        assert!(formula("x").unwrap().contains("<m:oMathPara><m:oMathParaPr>"));
        assert!(formula("\\unknown").unwrap().contains("DocVortexFormulaFallback"));
        assert!(formula(" ").is_err());
    }

    #[test]
    fn tables_with_merged_cells() {
        let table = |html: &str| {
            let body = Block::new(Kind::TableBody, None, Content::Plain(html.into()));
            write(vec![Block::new(Kind::Table, None, Content::Blocks(vec![body]))])
        };
        let written = table("<table><tr><td rowspan=2>a<td>b</td></td></tr><tr><td>c</td></tr></table>");
        assert!(written.is_err(), "the second cell is in the first one");
        let written = table("<table><tr><td rowspan=2>a</td><td>b</td></tr><tr><td>c</td></tr></table>").unwrap();
        assert!(written.contains("<w:tcW w:type=\"dxa\" w:w=\"4819\"/><w:vMerge/></w:tcPr><w:p/></w:tc>"), "{written}");
        assert!(table("<table><tr><td><img src='a.png'></td></tr></table>").is_err());
    }
}
