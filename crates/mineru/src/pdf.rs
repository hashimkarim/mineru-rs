//! From a PDF to the document: the port of `backend/analyze.py` and
//! `backend/analysis/pdf/{pipeline,window}.py`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use blocks::block::Block;
use blocks::document::{Divided, Document as Parsed, PageLayout, Properties, TextSource, Tier, whole_points};
use blocks::post::Page;
use config::LlmAided;
use native::geom::Size;
use native::pipeline;
use native::risk::{self, Proof};
use native::{collect, repair::Candidate};
use paginate::Chosen;
use pdfdoc::Document;
use pdfdoc::classify::{Kind, classify};
use pdfdoc::render::Options as Drawing;
use pyext::log::Logger;
use tagged::Found;
use tagged::tree::Tree;

use crate::error::{Error, Result};
use crate::models::Models;
use crate::selection::Selection;
use crate::transcribe::PageReader;
use crate::{basic, found, high, inline_images, layout, paddleocr_vl, properties, visuals, window};

const LOG: Logger = Logger("mineru");

/// Where the text shall come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ocr {
    #[default]
    Auto,
    Txt,
    Ocr,
}

impl Ocr {
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Txt => "txt",
            Self::Ocr => "ocr",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        match name {
            "auto" => Some(Self::Auto),
            "txt" => Some(Self::Txt),
            "ocr" => Some(Self::Ocr),
            _ => None,
        }
    }
}

/// Asks a conversion that is running to end soon.
#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn ask(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_asked(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn check(&self) -> Result<()> {
        if self.is_asked() { Err(Error::failed("the conversion was stopped")) } else { Ok(()) }
    }
}

/// How to convert a document.
#[derive(Clone, Debug)]
pub struct Options {
    pub tier: Tier,
    pub ocr: Ocr,
    pub pages: Selection,
    /// `flash` lays out pages anew that it trusts less than this.
    pub least_confidence: f64,
    pub drawing: Drawing,
    /// Whether pictures of pages that were turned or bent are made straight.
    pub straightens: bool,
    /// The pages of a window, which are in memory together.
    pub window: usize,
    /// How long pages are divided; `None` if they stay as they are.
    pub long_pages: Option<paginate::Options>,
    /// Whether `advanced` describes pictures.
    pub describes_pictures: bool,
    /// The language model on a server that is asked about titles and tables.
    pub helper: Option<LlmAided>,
    pub stop: Stop,
}

impl Options {
    pub fn new(tier: Tier) -> Self {
        Self {
            tier,
            ocr: Ocr::Auto,
            pages: Selection::default(),
            least_confidence: 0.90,
            drawing: Drawing::default(),
            straightens: true,
            window: 64,
            long_pages: Some(paginate::Options::default()),
            describes_pictures: true,
            helper: None,
            stop: Stop::default(),
        }
    }
}

/// The blocks of the pages of a file, found on their pictures. For the tier
/// `flash` that is only done with scans.
fn read_pictures(document: &Document, models: &Models, options: &Options, is_scan: bool) -> Result<Vec<window::Found>> {
    // before pages are read for nothing
    match options.tier {
        Tier::Flash => models.check_first()?,
        _ => models.check_all()?,
    }
    let (data, count) = (document.data(), document.page_count());
    let straightens = options.straightens && is_scan;
    let how = window::Options { drawing: options.drawing, straightens, stop: options.stop.clone() };
    let mut out = Vec::new();
    for start in (0..count).step_by(options.window.max(1)) {
        options.stop.check()?;
        let end = count.min(start + options.window.max(1));
        out.extend(match options.tier {
            Tier::Flash => window::read_flash(data, start..end, models, &how)?,
            Tier::Basic => basic::read(document, start..end, models, &how, is_scan)?,
            _ => {
                let task = high::Task {
                    finds_blocks: options.tier == Tier::Advanced,
                    describes: options.describes_pictures,
                    is_only_page: count == 1,
                };
                high::read(document, start..end, models, models.reader()?, &how, task, is_scan)?
            }
        });
    }
    Ok(out)
}

/// The blocks of the pages of a file with text, from what the file says and,
/// where that is doubtful, from the layout model.
fn read_text(document: &Document, models: &Models, options: &Options) -> Result<Vec<Vec<Block>>> {
    let reader = PageReader { models, drawing: options.drawing };
    let found = match document.file().and_then(Tree::read) {
        Some(tree) => tagged::analyze(document, &tree, Some(&reader))?,
        None => {
            let inputs = document
                .each(document.page_count(), 1, |document, index| collect::read_page(document, index, Some(&reader)))?;
            let mut pages = pipeline::analyze(pipeline::collect(inputs, document), &[], document, &mut ());
            risk::forget_repeated(pages.iter_mut().map(|page| &mut page.risk));
            pages.into_iter().map(Found::from).collect()
        }
    };
    let judged = document.each(found.len(), 4, |document, index| {
        let page: &Found = &found[index];
        let mut blocks = page.blocks.clone();
        blocks::normalize::normalize(&mut blocks);
        let confidence =
            risk::assess(&blocks, Some((&page.risk, &Proof::new(page.size, index, document)))).confidence();
        pdfium::Result::Ok((blocks, confidence))
    })?;
    let (mut pages, confidence): (Vec<_>, Vec<f64>) = judged.into_iter().unzip();
    let is_doubtful = |c: f64| c < 1.0 && c < options.least_confidence;
    let doubtful: Vec<(usize, f64)> =
        confidence.into_iter().enumerate().filter(|(_, confidence)| is_doubtful(*confidence)).collect();
    if !doubtful.is_empty() {
        match models.layout() {
            Ok(model) => {
                let read = |lines: &[Candidate], page: &imgops::Rgb, scale: f64, size: Size| {
                    reader.read_lines(lines, page, scale, size)
                };
                layout::replace(document, &mut pages, &doubtful, model, &read, options.drawing);
            }
            Err(e) => LOG.warning(&format!("doubtful pages keep their layout: {e}")),
        }
    }
    Ok(pages)
}

/// Gives all blocks that lack one their pictures.
fn attach_pictures(data: &cores::Content, pages: &mut [Vec<Block>], options: &Options) -> Result<()> {
    let wanting: Vec<usize> = (0..pages.len()).filter(|i| pages[*i].iter().any(visuals::needs_picture)).collect();
    let done = cores::each(
        wanting.len(),
        1,
        |_| Document::open(data.clone()),
        |document, at| {
            let index = wanting[at];
            let mut blocks = pages[index].clone();
            let (image, _) = document.draw(index, options.drawing)?;
            Ok(visuals::attach(&mut blocks, &image).map(|()| blocks))
        },
    );
    for (index, blocks) in wanting.iter().zip(done.map_err(|e: pdfium::Error| Error::from(e))?) {
        let missing = || Error::failed(format!("a picture on page {} cannot be cut out", index + 1));
        pages[*index] = blocks.ok_or_else(missing)?;
    }
    Ok(())
}

/// The sizes of the pages, and how the pictures on them were turned. Pages
/// smaller than a point have none. `sizes` has those of straightened pages.
fn page_layouts(document: &Document, sizes: &[Option<Size>], rotations: Vec<Vec<(usize, i32)>>) -> Vec<PageLayout> {
    let layout = |(index, image_rotations): (usize, Vec<(usize, i32)>)| {
        let [width, height] = sizes.get(index).copied().flatten().or_else(|| document.page_size(index).ok())?;
        Some(PageLayout { index, width_pt: whole_points(width)?, height_pt: whole_points(height)?, image_rotations })
    };
    rotations.into_iter().enumerate().filter_map(layout).collect()
}

/// Converts a PDF, or some of its pages.
pub fn convert(data: cores::Content, models: &Models, options: &Options) -> Result<Parsed> {
    let document = Document::open(data.clone())?;
    let properties = properties::read(&document);
    read(data, document, properties, models, options)
}

/// Converts a PDF that was made of a file with these properties.
pub fn convert_with(
    data: cores::Content,
    properties: Properties,
    models: &Models,
    options: &Options,
) -> Result<Parsed> {
    let document = Document::open(data.clone())?;
    read(data, document, properties, models, options)
}

fn read(
    mut data: cores::Content,
    mut document: Document,
    properties: Properties,
    models: &Models,
    options: &Options,
) -> Result<Parsed> {
    let selected = options.pages.take(&document)?;
    let is_full = selected.is_none();
    let original = document.data().clone();
    let (mut numbers, mut broken): (Vec<usize>, Vec<usize>) = match selected {
        Some(selected) => {
            data = selected.data.into();
            document = Document::open(data.clone())?;
            (selected.pages, selected.broken)
        }
        None => ((0..document.page_count()).collect(), Vec::new()),
    };
    if options.tier == Tier::PaddleOcrVl {
        let (markdown, pages) = paddleocr_vl::read(&document, models, &options.stop)?;
        let mut layout = page_layouts(&document, &[], vec![Vec::new(); pages.len()]);
        layout.iter_mut().for_each(|page| page.index = numbers[page.index]);
        let found = numbers.into_iter().zip(pages);
        let missing = broken.into_iter().map(|index| (index, Vec::new()));
        let mut pages: Vec<Page> = found.chain(missing).map(|(index, blocks)| Page { index, blocks }).collect();
        pages.sort_by_key(|page| page.index);
        return Ok(Parsed {
            suffix: "pdf",
            properties,
            tier: options.tier,
            source: TextSource::Ocr,
            layout: Some(layout),
            transforms: Vec::new(),
            pages,
            is_full,
            image_plan: None,
            divided: None,
            markdown: Some(markdown),
        });
    }
    let mut divided = None;
    if let Some(long) = &options.long_pages {
        let original = if is_full { None } else { Some(Document::open(original)?) };
        let chosen = original.as_ref().map(|original| Chosen { original, pages: &numbers, broken: &broken });
        if let Some(division) = paginate::divide_long_pages(&document, chosen, long)? {
            data = division.pdf.into();
            document = Document::open(data.clone())?;
            divided = Some(Divided { pdf: data.clone(), plan: division.plan.to_string() });
            numbers = (0..document.page_count()).collect();
            broken.clear();
        }
    }
    let is_scan = match options.ocr {
        Ocr::Auto => classify(&document) == Kind::Scan,
        Ocr::Txt => false,
        Ocr::Ocr => true,
    };
    if !is_scan {
        document.look_for_changing_fonts();
    }
    let (mut sizes, mut transforms) = (Vec::new(), Vec::new());
    let mut pages = if is_scan || options.tier != Tier::Flash {
        let found = read_pictures(&document, models, options, is_scan)?;
        let take = |(index, page): (usize, window::Found)| {
            sizes.push(page.straightened.as_ref().map(|s| s.size));
            transforms.extend(page.straightened.map(|s| (numbers[index], s.to_source)));
            page.blocks
        };
        found.into_iter().enumerate().map(take).collect()
    } else {
        let mut pages = read_text(&document, models, options)?;
        attach_pictures(&data, &mut pages, options)?;
        pages
    };
    let rotations = pages.iter_mut().map(found::finish).collect();
    let inline_images = window::take_inline_images(&mut pages);
    let mut pages =
        blocks::post::pages(numbers.iter().copied().zip(pages).collect(), &|code| models.languages.guess(code));
    let mut layout = page_layouts(&document, &sizes, rotations);
    layout.iter_mut().for_each(|page| page.index = numbers[page.index]);
    pages.extend(broken.into_iter().map(|index| Page { index, blocks: Vec::new() }));
    pages.sort_by_key(|page| page.index);
    if let Some(helper) = &options.helper {
        assist::improve(&mut pages, is_full, helper);
    }
    inline_images::link(&mut pages, &inline_images);
    Ok(Parsed {
        suffix: "pdf",
        properties,
        tier: options.tier,
        source: if is_scan { TextSource::Ocr } else { TextSource::Txt },
        layout: Some(layout),
        transforms,
        pages,
        is_full,
        image_plan: None,
        divided,
        markdown: None,
    })
}
