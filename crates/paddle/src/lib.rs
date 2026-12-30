//! From the regions of a page to Markdown with a model that reads one region
//! at a time: the port of `pipelines/paddleocr_vl` in PaddleX, as far as the
//! default options of PaddleOCR-VL 1.8 go. See `docs/PORT.md`.

mod crops;
mod figures;
mod markdown;
mod otsl;
mod polygon;
mod repeats;

use imgops::Rgb;
pub use markdown::on_one_line;
use pdfdoc::render::Options;
use vision::layout::paddle::{Region, without_overlaps};
use vision::layout::{Label, Pixels, Quad};
use vlm::{Request, Task};

/// How pages are drawn. There is no limit in PaddleOCR; this one is there for
/// the memory, and above the size of A0.
pub const DRAWING: Options = Options { dpi: 200, upscale: false, longest: 14_400 };

/// A part of a page.
pub struct Block {
    pub label: Label,
    pub bbox: Pixels,
    pub quad: Quad,
    /// What it looks like. `None` if it is read with the first of its group.
    pub image: Option<Rgb>,
    /// The first block of those that are read together. `None` if they are too
    /// high for that.
    pub group: Option<usize>,
    pub content: String,
    /// The answer that `content` was made of, with the formulas marked as the
    /// model does it.
    pub answer: String,
    /// The name of its picture, if it is shown as one.
    pub picture: Option<String>,
}

/// A page whose blocks are to be read.
pub struct Page {
    /// Width and height.
    pub size: [usize; 2],
    pub blocks: Vec<Block>,
    figures: Vec<figures::Figure>,
    /// The block of each question, with the codes in its picture.
    asked: Vec<(usize, Vec<figures::Token>)>,
    /// The figures that are shown in tables.
    placed: Vec<String>,
}

/// What a page becomes.
pub struct Written {
    pub markdown: String,
    /// Its pictures by the names in the Markdown.
    pub pictures: Vec<(String, Rgb)>,
}

/// Blocks that are shown and not read.
pub(crate) fn is_picture(label: Label) -> bool {
    use Label::*;
    matches!(label, Image | HeaderImage | FooterImage | Chart | Seal)
}

fn name(label: Label, [x0, y0, x1, y1]: Pixels) -> String {
    format!("imgs/img_in_{}_box_{x0}_{y0}_{x1}_{y1}.jpg", label.name())
}

/// Whether nothing is on a page. PaddleOCR does not look at such ones.
pub fn is_blank(page: &Rgb) -> bool {
    page.data.windows(2).all(|pair| pair[0] == pair[1])
}

impl Block {
    /// How deep a title stands. The title of the document has 1.
    pub fn level(&self) -> Option<usize> {
        match self.label {
            Label::DocTitle => Some(1),
            Label::ParagraphTitle => Some(markdown::level(&self.content)),
            _ => None,
        }
    }
}

impl Page {
    pub fn new(image: &Rgb, regions: &[Region]) -> Self {
        let figures = figures::find(image, regions);
        let blocks = crops::merge(without_overlaps(regions).iter().map(|region| crops::cut(image, region)).collect());
        Self { size: [image.w, image.h], blocks, figures, asked: Vec::new(), placed: Vec::new() }
    }

    /// What the model is asked about the page.
    pub fn questions(&mut self) -> Vec<Request> {
        let mut out = Vec::new();
        for (at, block) in self.blocks.iter().enumerate() {
            let Some(image) = block.image.as_ref().filter(|_| !is_picture(block.label)) else { continue };
            let mut tokens = Vec::new();
            let (task, image) = match block.label {
                Label::Table => {
                    let mut image = image.clone();
                    let covered = figures::cover(&mut image, block.bbox, &self.figures);
                    tokens = covered.tokens;
                    self.placed.extend(covered.placed);
                    (Task::PaddleTable, image)
                }
                Label::DisplayFormula | Label::InlineFormula => (Task::PaddleFormula, crops::without_margin(image)),
                _ => (Task::PaddleText, image.clone()),
            };
            self.asked.push((at, tokens));
            out.push(Request { task, image });
        }
        out
    }

    /// Puts the answers to all questions into the blocks. Blocks that are shown
    /// in a table are left out.
    pub fn answer(&mut self, answers: Vec<String>) {
        for ((at, _), answer) in self.asked.iter().zip(answers) {
            let block = &mut self.blocks[*at];
            block.answer = repeats::cut(answer, if block.label == Label::Table { 5000 } else { 50 });
            block.content = content(block.label, block.answer.clone());
        }
        for block in self.blocks.iter_mut().filter(|b| is_picture(b.label) && b.image.is_some()) {
            block.picture = Some(name(block.label, block.bbox));
        }
        let known: Vec<String> = self.blocks.iter().filter_map(|b| b.picture.clone()).collect();
        for (at, tokens) in &self.asked {
            let block = &mut self.blocks[*at];
            if !tokens.is_empty() {
                block.content = figures::uncover(&block.content, tokens, &known);
            }
        }
        let placed = &self.placed;
        self.blocks.retain(|b| b.picture.as_ref().is_none_or(|name| !placed.contains(name)));
    }

    /// The page after its questions were answered.
    pub fn finish(self) -> Written {
        let markdown = markdown::write(&self.blocks, self.size[0]);
        let mut pictures: Vec<(String, Rgb)> = Vec::new();
        let own = self.blocks.into_iter().filter_map(|b| Some((b.picture?, b.image?)));
        for (name, image) in own.chain(self.figures.into_iter().map(|f| (f.name, f.image))) {
            match pictures.iter_mut().find(|(known, _)| *known == name) {
                Some((_, known)) => *known = image,
                None => pictures.push((name, image)),
            }
        }
        Written { markdown, pictures }
    }
}

/// What an answer says.
fn content(label: Label, mut text: String) -> String {
    let has = |open: &str, close: &str| text.contains(open) && text.contains(close);
    if has(r"\(", r"\)") || has(r"\[", r"\]") {
        text = text.replace('$', "").replace(r"\(", " $ ").replace(r"\)", " $");
        text = text.replace(r"\[\[", r"\[").replace(r"\]\]", r"\]").replace(r"\[", " $$ ").replace(r"\]", " $$ ");
        if label == Label::FormulaNumber {
            text = text.replace('$', "");
        }
    }
    if label == Label::Table {
        let html = otsl::to_html(&text);
        if !html.is_empty() {
            return html;
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_get_dollars() {
        assert_eq!(content(Label::Text, r"cost $5 \(x\)".into()), "cost 5  $ x $");
        assert_eq!(content(Label::DisplayFormula, r"\[\[x\]\]".into()), " $$ x $$ ");
        assert_eq!(content(Label::FormulaNumber, r"\((1)\)".into()), "  (1) ");
        assert_eq!(content(Label::Text, r"\(x".into()), r"\(x");
    }

    #[test]
    fn a_page_with_a_figure_in_a_table() {
        let mut image = Rgb::new(400, 300, [255; 3]);
        image.row_mut(60)[60..90].fill([0; 3]);
        let region = |label, bbox: Pixels| {
            let [x0, y0, x1, y1] = bbox.map(|v| v as f64);
            Region { label, score: 0.9, bbox, quad: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]] }
        };
        let regions = [
            region(Label::Text, [10, 5, 390, 25]),
            region(Label::Table, [10, 30, 390, 200]),
            region(Label::Image, [50, 50, 100, 100]),
        ];
        let mut page = Page::new(&image, &regions);
        let questions = page.questions();
        assert_eq!(questions.iter().map(|q| q.task).collect::<Vec<_>>(), [Task::PaddleText, Task::PaddleTable]);
        assert_eq!(questions[1].image.row(30)[41], [255; 3]);
        let code = page.asked[1].1[0].0.clone();
        page.answer(vec!["a\n\nb".into(), format!("<fcel>{code}<fcel>x<nl>")]);
        let Written { markdown, pictures } = page.finish();
        assert!(markdown.starts_with("a\n\nb\n\n\n<table border=1"), "{markdown}");
        assert!(markdown.contains(r#"'><img src="imgs/img_in_image_box_50_50_100_100.jpg" alt="Image"" /></td>"#));
        assert_eq!(pictures.len(), 1);
    }
}
