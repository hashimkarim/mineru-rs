//! From a PDF to the document: the port of `backend/analyze.py` and
//! `backend/analysis/pdf/{pipeline,window}.py`.

use std::path::PathBuf;
use std::sync::Arc;

use blocks::block::Block;
use blocks::document::{Document as Parsed, PageLayout, TextSource, Tier, whole_points};
use blocks::post::Page;
use native::geom::Size;
use native::pipeline;
use native::risk::{self, Proof};
use native::{collect, repair::Candidate};
use pdfdoc::Document;
use pdfdoc::classify::{Kind, classify};
use pdfdoc::render::Options as Drawing;
use pyext::log::Logger;
use tagged::Found;
use tagged::tree::Tree;

use crate::error::{Code, Error, Result};
use crate::language::Guesser;
use crate::selection::Selection;
use crate::transcribe::PageReader;
use crate::{basic, found, inline_images, layout, properties, seals, visuals, window};

const LOG: Logger = Logger("mineru");

/// Where the text shall come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ocr {
    #[default]
    Auto,
    Txt,
    Ocr,
}

/// How to convert a document.
#[derive(Clone, Debug)]
pub struct Options {
    pub tier: Tier,
    pub ocr: Ocr,
    pub pages: Selection,
    /// The folder with the models of this version.
    pub models: PathBuf,
    /// `flash` lays out pages anew that it trusts less than this.
    pub least_confidence: f64,
    pub drawing: Drawing,
    /// Whether pictures of pages that were turned or bent are made straight.
    pub straightens: bool,
    /// The pages of a window, which are in memory together.
    pub window: usize,
}

impl Options {
    pub fn new(tier: Tier, models: PathBuf) -> Self {
        Self {
            tier,
            ocr: Ocr::Auto,
            pages: Selection::default(),
            models,
            least_confidence: 0.90,
            drawing: Drawing::default(),
            straightens: true,
            window: 64,
        }
    }

    fn text_model(&self) -> vision::Result<vision::text::Model> {
        vision::text::Model::open(&self.models.join("OCR/paddleocr/ch_PP-OCRv6_small_rec_infer.onnx"))
    }

    fn layout_model(&self) -> vision::Result<vision::layout::Model> {
        vision::layout::Model::open(&self.models.join("Layout/PP-DocLayoutV4/inference.onnx"))
    }
}

/// The blocks of the pages of a file, found on their pictures. For the tier
/// `flash` that is only done with scans.
fn read_pictures(data: &Arc<[u8]>, count: usize, options: &Options, is_scan: bool) -> Result<Vec<window::Found>> {
    let detector = |name: &str| options.models.join("OCR/paddleocr").join(name);
    let models = window::Models {
        layout: options.layout_model()?,
        lines: vision::detect::Model::open(&detector("ch_PP-OCRv6_tiny_det_infer.onnx"))?,
        cells: vision::detect::Model::open_for_tables(&detector("ch_PP-OCRv6_small_det_infer.onnx"))?,
        text: options.text_model()?,
    };
    let models = match options.tier {
        Tier::Flash => Err(models),
        _ => Ok(basic::Models {
            shared: models,
            formulas: vision::formula::Model::open(&options.models.join("MFR/pp_formulanet_plus_m_lite"))?,
            tables: tables::Models::open(&options.models.join("Table"))?,
            seals: seals::Reader::new(detector("seal_PP-OCRv4_det_infer.onnx")),
        }),
    };
    let how = window::Options { drawing: options.drawing, straightens: options.straightens && is_scan };
    let mut out = Vec::new();
    for start in (0..count).step_by(options.window.max(1)) {
        let end = count.min(start + options.window.max(1));
        out.extend(match &models {
            Ok(models) => basic::read(data, start..end, models, &how, is_scan)?,
            Err(models) => window::read_flash(data, start..end, models, &how)?,
        });
    }
    Ok(out)
}

/// The blocks of the pages of a file with text, from what the file says and,
/// where that is doubtful, from the layout model.
fn read_text(data: &Arc<[u8]>, document: &Document, options: &Options) -> Result<Vec<Vec<Block>>> {
    let open = |_: usize| Document::open(data.clone());
    let reader = PageReader::new(|| options.text_model(), options.drawing);
    let found = match document.file().and_then(Tree::read) {
        Some(tree) => tagged::analyze(document, &tree, Some(&reader))?,
        None => {
            let inputs = cores::each(document.page_count(), 1, open, |document, index| {
                collect::read_page(document, index, Some(&reader))
            })?;
            let mut pages = pipeline::analyze(pipeline::collect(inputs, document), &[], document, &mut ());
            risk::forget_repeated(pages.iter_mut().map(|page| &mut page.risk));
            pages.into_iter().map(Found::from).collect()
        }
    };
    let judged = cores::each(found.len(), 4, open, |document, index| {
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
        match options.layout_model() {
            Ok(model) => {
                let read = |lines: &[Candidate], page: &imgops::Rgb, scale: f64, size: Size| {
                    reader.read_lines(lines, page, scale, size)
                };
                layout::replace(document, &mut pages, &doubtful, &model, &read, options.drawing);
            }
            Err(e) => LOG.warning(&format!("doubtful pages keep their layout: {e}")),
        }
    }
    Ok(pages)
}

/// Gives all blocks that lack one their pictures.
fn attach_pictures(data: &Arc<[u8]>, pages: &mut [Vec<Block>], options: &Options) -> Result<()> {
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
pub fn convert(data: Vec<u8>, options: &Options) -> Result<Parsed> {
    let mut data: Arc<[u8]> = data.into();
    let mut document = Document::open(data.clone())?;
    let properties = properties::read(&document);
    let selected = options.pages.take(&document)?;
    let is_full = selected.is_none();
    let (numbers, broken) = match selected {
        Some(selected) => {
            data = selected.data.into();
            document = Document::open(data.clone())?;
            (selected.pages, selected.broken)
        }
        None => ((0..document.page_count()).collect(), Vec::new()),
    };
    let is_scan = match options.ocr {
        Ocr::Auto => classify(&document) == Kind::Scan,
        Ocr::Txt => false,
        Ocr::Ocr => true,
    };
    if !matches!(options.tier, Tier::Flash | Tier::Basic) {
        return Err(Error::new(Code::InvalidRequest, "only the tiers flash and basic are there so far"));
    }
    let (mut sizes, mut transforms) = (Vec::new(), Vec::new());
    let mut pages = if is_scan || options.tier != Tier::Flash {
        let found = read_pictures(&data, document.page_count(), options, is_scan)?;
        let take = |(index, page): (usize, window::Found)| {
            sizes.push(page.straightened.as_ref().map(|s| s.size));
            transforms.extend(page.straightened.map(|s| (numbers[index], s.to_source)));
            page.blocks
        };
        found.into_iter().enumerate().map(take).collect()
    } else {
        let mut pages = read_text(&data, &document, options)?;
        attach_pictures(&data, &mut pages, options)?;
        pages
    };
    let rotations = pages.iter_mut().map(found::finish).collect();
    let inline_images = window::take_inline_images(&mut pages);
    let languages = Guesser::default();
    let mut pages = blocks::post::pages(numbers.iter().copied().zip(pages).collect(), &|code| languages.guess(code));
    inline_images::link(&mut pages, &inline_images);
    let mut layout = page_layouts(&document, &sizes, rotations);
    layout.iter_mut().for_each(|page| page.index = numbers[page.index]);
    pages.extend(broken.into_iter().map(|index| Page { index, blocks: Vec::new() }));
    pages.sort_by_key(|page| page.index);
    Ok(Parsed {
        suffix: "pdf",
        properties,
        tier: options.tier,
        source: if is_scan { TextSource::Ocr } else { TextSource::Txt },
        layout: Some(layout),
        transforms,
        pages,
        is_full,
    })
}
