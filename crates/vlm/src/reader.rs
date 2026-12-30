//! Asks the model about pages and parts of them.

use blocks::block::Kind;
use imgops::{Filter, Rgb, resize};
use pyext::log::Logger;

use crate::layout::covered;
use crate::{Block, clean, layout, tables};

const LOG: Logger = Logger("vlm");

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

/// What the model is to do with a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Task {
    Layout,
    Text,
    Table,
    Formula,
    Figure,
    // for PaddleOCR-VL
    PaddleText,
    PaddleTable,
    PaddleFormula,
}

wire::choice! { Task { Layout, Text, Table, Formula, Figure, PaddleText, PaddleTable, PaddleFormula } }
wire::record! { Request { task, image } }

impl Task {
    fn of(kind: Kind) -> Self {
        match kind {
            Kind::Table => Self::Table,
            Kind::Equation => Self::Formula,
            Kind::Image | Kind::Chart => Self::Figure,
            _ => Self::Text,
        }
    }

    /// Whether it is one for PaddleOCR-VL, which is asked in another way.
    pub fn is_paddle(self) -> bool {
        matches!(self, Self::PaddleText | Self::PaddleTable | Self::PaddleFormula)
    }

    pub fn prompt(self) -> &'static str {
        match self {
            Self::Layout => "\nLayout Detection:",
            Self::Text => "\nText Recognition:",
            Self::Table => "\nTable Recognition:",
            Self::Formula => "\nFormula Recognition:",
            Self::Figure => "\nImage Analysis:",
            Self::PaddleText => "OCR:",
            Self::PaddleTable => "Table Recognition:",
            Self::PaddleFormula => "Formula Recognition:",
        }
    }

    /// How much words that are there already are disliked: once for being
    /// there, and once for each time.
    pub fn penalties(self) -> [f64; 2] {
        match self {
            Self::Layout | Self::PaddleText | Self::PaddleTable | Self::PaddleFormula => [0.0, 0.0],
            Self::Table => [1.0, 0.005],
            Self::Text | Self::Formula | Self::Figure => [1.0, 0.05],
        }
    }

    /// How many of the last words these count, where the engine is asked to
    /// look at fewer or more than it does by itself.
    pub fn window(self) -> Option<u32> {
        (!matches!(self, Self::Layout | Self::Table) && !self.is_paddle()).then_some(512)
    }
}

/// One question.
pub struct Request {
    pub task: Task,
    pub image: Rgb,
}

/// What runs the model.
pub trait Engine: Send + Sync {
    /// The answers to several questions, which may be asked at the same time.
    fn answer(&self, requests: Vec<Request>) -> Result<Vec<String>>;
}

/// What is read on pages.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ask {
    /// The kinds that are not read.
    pub skips: &'static [Kind],
    /// Whether pictures and charts are described.
    pub figures: bool,
}

pub struct Reader {
    pub engine: Box<dyn Engine>,
    /// Whether codes are written over pictures in tables. Without them,
    /// pictures can be compared with those of the reference.
    pub writes_codes: bool,
}

/// Neither too small nor too narrow for the model.
fn fit(image: Rgb) -> Rgb {
    const LEAST: usize = 28;
    const RATIO: f64 = 50.0;
    let (w, h) = (image.w, image.h);
    let image = if w.max(h) as f64 / w.min(h) as f64 > RATIO {
        let short = (w.max(h) as f64 / RATIO).ceil() as usize;
        let (wide, high) = if w > h { (w, short) } else { (short, h) };
        let mut out = Rgb::new(wide, high, [255; 3]);
        let (x, y) = ((wide - w) / 2, (high - h) / 2);
        for row in 0..h {
            out.row_mut(y + row)[x..x + w].copy_from_slice(image.row(row));
        }
        out
    } else {
        image
    };
    let short = image.w.min(image.h);
    if short >= LEAST {
        return image;
    }
    let scale = LEAST as f64 / short as f64;
    let grown = |side: usize| (side as f64 * scale).ceil() as usize;
    resize(&image, grown(image.w), grown(image.h), Filter::Bicubic)
}

/// Whether a picture is large enough to be described.
fn is_large(block: &Block) -> bool {
    let [x0, y0, x1, y1] = block.bbox;
    let (w, h) = (x1 - x0, y1 - y0);
    w > 0.1 && h > 0.1 || w * h > 0.01
}

impl Reader {
    pub fn new(engine: Box<dyn Engine>) -> Self {
        Self { engine, writes_codes: true }
    }

    /// The questions about the blocks of a page, and which block each is
    /// about.
    fn questions(&self, page: &Rgb, blocks: &mut Vec<Block>, ask: &Ask) -> Vec<(usize, Request)> {
        const PICTURES: [Kind; 3] = [Kind::Image, Kind::Chart, Kind::ImageBlock];
        let mut is_inner = covered(blocks, &[Kind::ImageCaption], &PICTURES).into_iter();
        blocks.retain(|_| is_inner.next() == Some(false));
        let is_part = covered(blocks, &[Kind::Image, Kind::Chart], &[Kind::ImageBlock]);
        let is_skipped = |kind: Kind| {
            matches!(kind, Kind::List | Kind::EquationBlock | Kind::ImageBlock)
                || ask.skips.contains(&kind)
                || !ask.figures && matches!(kind, Kind::Image | Kind::Chart)
        };
        let of_table = |block: &Block| block.kind == Kind::Table && !is_skipped(block.kind);
        let own: Vec<usize> = (0..blocks.len()).filter(|at| of_table(&blocks[*at])).collect();
        let pictures = tables::pictures(blocks, &own);
        pictures.iter().flatten().for_each(|at| blocks[*at].is_absorbed = true);
        let (w, h) = (page.w as f64, page.h as f64);
        let mut out = Vec::new();
        for at in 0..blocks.len() {
            let block = &blocks[at];
            let is_figure = matches!(block.kind, Kind::Image | Kind::Chart);
            if is_skipped(block.kind) || is_figure && (block.is_absorbed || is_part[at] || !is_large(block)) {
                continue;
            }
            let [x0, y0, x1, y1] = [block.bbox[0] * w, block.bbox[1] * h, block.bbox[2] * w, block.bbox[3] * h]
                .map(|v| pyext::round0(v) as i64);
            if x1 <= x0 || y1 <= y0 {
                LOG.warning("a block without a size is not read");
                continue;
            }
            let cut = page.crop_padded(x0, y0, x1, y1, [0; 3]);
            let image = if let Some(slot) = own.iter().position(|table| *table == at) {
                let pictures: Vec<&Block> = pictures[slot].iter().map(|i| &blocks[*i]).collect();
                let (image, tokens) = tables::mask(page, block, &pictures, cut, self.writes_codes);
                blocks[at].tokens = tokens;
                image
            } else {
                match block.angle {
                    Some(angle @ (90 | 180 | 270)) => cut.rot90(angle / 90),
                    _ => cut,
                }
            };
            out.push((at, Request { task: Task::of(blocks[at].kind), image: fit(image) }));
        }
        out
    }

    /// Reads the blocks of pages.
    pub fn read(&self, pages: &[&Rgb], mut blocks: Vec<Vec<Block>>, ask: &Ask) -> Result<Vec<Vec<Block>>> {
        let mut places = Vec::new();
        let mut requests = Vec::new();
        for (index, (page, blocks)) in pages.iter().zip(&mut blocks).enumerate() {
            for (at, request) in self.questions(page, blocks, ask) {
                places.push((index, at));
                requests.push(request);
            }
        }
        for ((page, at), answer) in places.into_iter().zip(self.ask(requests)?) {
            blocks[page][at].content = Some(answer);
        }
        Ok(blocks.into_iter().map(clean::clean).collect())
    }

    fn ask(&self, requests: Vec<Request>) -> Result<Vec<String>> {
        let count = requests.len();
        if count == 0 {
            return Ok(Vec::new());
        }
        let answers = self.engine.answer(requests)?;
        if answers.len() == count { Ok(answers) } else { Err("the model did not answer all questions".into()) }
    }

    /// Finds and reads the blocks of pages.
    pub fn read_pages(&self, pages: &[&Rgb], ask: &Ask) -> Result<Vec<Vec<Block>>> {
        let small = |page: &&Rgb| Request { task: Task::Layout, image: resize(page, 1036, 1036, Filter::Bicubic) };
        let answers = self.ask(pages.iter().map(small).collect())?;
        self.read(pages, answers.iter().map(|answer| layout::parse(answer)).collect(), ask)
    }

    /// Reads pictures of text.
    pub fn read_texts(&self, images: &[Rgb]) -> Result<Vec<Option<String>>> {
        let whole = |_: &Rgb| vec![Block::new(Kind::Text, [0.0, 0.0, 1.0, 1.0])];
        let blocks = images.iter().map(whole).collect();
        let read = self.read(&images.iter().collect::<Vec<_>>(), blocks, &Ask::default())?;
        Ok(read.into_iter().map(|blocks| blocks.into_iter().next().and_then(|block| block.content)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    impl Engine for Echo {
        fn answer(&self, requests: Vec<Request>) -> Result<Vec<String>> {
            Ok(requests.iter().map(|r| format!("{:?} {}x{}", r.task, r.image.w, r.image.h)).collect())
        }
    }

    #[test]
    fn asks_about_blocks() {
        let page = Rgb::new(1000, 1000, [255; 3]);
        let turned = Block { angle: Some(90), ..Block::new(Kind::Text, [0.1, 0.1, 0.5, 0.2]) };
        let blocks = vec![
            turned,
            Block::new(Kind::Image, [0.1, 0.3, 0.9, 0.9]),
            Block::new(Kind::ImageCaption, [0.2, 0.4, 0.3, 0.5]),
            Block::new(Kind::Text, [0.0, 0.0, 1.0, 0.01]),
        ];
        let read = Reader::new(Box::new(Echo)).read(&[&page], vec![blocks], &Ask::default());
        let texts: Vec<Option<String>> = read.unwrap_or_default().concat().into_iter().map(|b| b.content).collect();
        let text = |text: &str| Some(text.to_string());
        assert_eq!(texts, [text("Text 100x400"), None, text("Text 1400x28")]);
    }
}
