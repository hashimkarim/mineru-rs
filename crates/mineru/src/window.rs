//! Pages without text, or whose text is not to be trusted: the port of the
//! path with OCR in `backend/analysis/pdf/{window,layout,tables,formulas}.py`.
//! Pages are handled in windows, as the batches of the text model depend on
//! all lines in one.

use std::sync::Arc;

use blocks::block::{BBox, Block, Content, InlineImages, Kind};
use imgops::Rgb;
use native::formulas::text::tagged;
use native::geom::{self, Size};
use native::spatial;
use pdfdoc::Document;
use pdfdoc::render::Options as Drawing;
use pyext::log::Logger;
use vision::layout::{Label, Region};
use vision::shapes::Quad;
use vision::{detect, layout, spread, spread_pairs};

use crate::lines::{self, Line, Piece};
use crate::models::Models;
use crate::ocr::{self, Area, Pixels, Strip};
use crate::orientation::{Stand, stands};
use crate::pdf::Stop;
use crate::rectify::{Straight, place, straighten};
use crate::{inline_images, visuals};

const LOG: Logger = Logger("mineru");

/// How a page was straightened: its new size in points, and the way back to
/// the page in the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Straightened {
    pub size: Size,
    pub to_source: [[f64; 3]; 3],
    /// It was bent, and not only turned by right angles.
    pub is_bent: bool,
}

/// What is found on a page.
pub struct Found {
    pub blocks: Vec<Block>,
    pub straightened: Option<Straightened>,
}

pub(crate) struct Table {
    /// The number of its region.
    pub region: usize,
    pub bbox: Pixels,
    pub angle: i32,
    /// Its lines, once it is turned upright, if they were looked for.
    pub quads: Option<Vec<Quad>>,
}

/// A page on its way through the steps.
pub(crate) struct Page {
    pub image: Rgb,
    /// Pixels per point.
    pub scale: f64,
    /// In points.
    pub size: Size,
    pub regions: Vec<Region>,
    pub straightened: Option<Straightened>,
    pub tables: Vec<Table>,
    pub blocks: Vec<Block>,
}

/// `None` for formulas in text and whole lists of references.
fn kind_of(label: Label) -> Option<Kind> {
    Some(match label {
        Label::Abstract | Label::Text | Label::VerticalText => Kind::Text,
        Label::Algorithm => Kind::Code,
        Label::AsideText => Kind::AsideText,
        Label::Chart => Kind::Chart,
        Label::Content => Kind::Index,
        Label::DisplayFormula => Kind::Equation,
        Label::DocTitle => Kind::DocTitle,
        Label::FigureTitle => Kind::Caption,
        Label::Footer | Label::FooterImage => Kind::Footer,
        Label::Footnote => Kind::PageFootnote,
        Label::FormulaNumber => Kind::FormulaNumber,
        Label::Header | Label::HeaderImage => Kind::Header,
        Label::Image | Label::Seal => Kind::Image,
        Label::Number => Kind::PageNumber,
        Label::ParagraphTitle => Kind::ParagraphTitle,
        Label::ReferenceContent => Kind::RefText,
        Label::Table => Kind::Table,
        Label::VisionFootnote => Kind::Footnote,
        Label::InlineFormula | Label::Reference => return None,
    })
}

impl Page {
    pub fn pixels(&self) -> Size {
        [self.image.w as f64, self.image.h as f64]
    }

    /// The pixels of a box in shares of the page.
    pub fn on_image(&self, b: &BBox) -> Option<Pixels> {
        let [w, h] = self.pixels();
        ocr::whole(&[b[0] * w, b[1] * h, b[2] * w, b[3] * h], Some((self.image.w, self.image.h)))
    }

    /// A region in shares of the page.
    pub fn share(&self, region: &Region) -> Option<BBox> {
        let b = region.bbox.map(|v| v as f64);
        // As in Python, what lies in the first pixel is the whole page.
        if b.iter().all(|v| (0.0..=1.0).contains(v)) { geom::valid(b) } else { lines::in_shares(&b, self.pixels()) }
    }

    /// The pixels that a region covers once it is a block.
    pub fn crop_place(&self, region: &Region) -> Option<Pixels> {
        self.share(region).and_then(|b| self.on_image(&b))
    }

    /// The pixels that a region covers.
    pub fn exact_place(&self, region: &Region) -> Option<Pixels> {
        ocr::whole(&region.bbox.map(|v| v as f64), Some((self.image.w, self.image.h)))
    }

    pub fn build_blocks(&mut self, keeps_vertical: bool) {
        let block = |(at, region): (usize, &Region)| {
            let kind = kind_of(region.label)?;
            let bbox = self.share(region)?;
            let mut block = Block::new(kind, Some(bbox), Content::default());
            block.sub_type = (region.label == Label::Seal).then(|| "seal".into());
            block.hints.is_vertical = keeps_vertical && region.label == Label::VerticalText;
            if kind == Kind::Table {
                block.hints.angle = self.tables.iter().find(|t| t.region == at).map_or(0, |t| t.angle);
            }
            Some(block)
        };
        self.blocks = self.regions.iter().enumerate().filter_map(block).collect();
    }
}

/// Draws the pages of a window and finds what is on them. `with` is given each
/// page and its number. The layout model gets the pages in pairs, as in
/// Python: its last digits depend on this.
pub(crate) fn look<T: Send>(
    data: &Arc<[u8]>,
    window: &std::ops::Range<usize>,
    models: &Models,
    options: &Options,
    with: impl Fn(&Document, usize, Page) -> vision::Result<T> + Sync,
) -> crate::error::Result<Vec<T>> {
    let look = |pair: std::ops::Range<usize>| {
        // Each pair opens the document, as threads cannot share it.
        let document = Document::open(data.clone())?;
        let draw = |at| {
            options.stop.check()?;
            Ok(document.draw(window.start + at, options.drawing)?)
        };
        let drawn = pair.clone().map(draw).collect::<crate::error::Result<Vec<_>>>()?;
        let images: Vec<_> = drawn.iter().map(|(image, _)| image).collect();
        let shapes = models.layout()?.read_shapes(&images)?;
        let pages = pair.zip(drawn).zip(shapes);
        pages
            .map(|((at, (image, scale)), shape)| {
                let index = window.start + at;
                with(&document, index, page(&document, index, image, scale, &shape, options)?)
            })
            .collect()
    };
    spread_pairs(window.len(), look).map_err(crate::error::Error::from)
}

/// The page with what the model found on it, made straight if it is not.
fn page(
    document: &Document,
    index: usize,
    image: Rgb,
    scale: f64,
    shape: &layout::Shape,
    options: &Options,
) -> crate::error::Result<Page> {
    let straight = options.straightens.then(|| straighten(&image, scale, shape)).flatten();
    let page = match straight {
        None => {
            let regions = shape.regions(image.w, image.h);
            let size = document.page_size(index)?;
            Page { image, scale, size, regions, straightened: None, tables: Vec::new(), blocks: Vec::new() }
        }
        Some(Straight { image, scale, matrix, to_source, is_bent }) => {
            let regions = shape.moved(|quad| place(quad, &matrix), image.w, image.h);
            let size = [image.w as f64 / scale, image.h as f64 / scale];
            let straightened = Some(Straightened { size, to_source, is_bent });
            Page { image, scale, size, regions, straightened, tables: Vec::new(), blocks: Vec::new() }
        }
    };
    Ok(page)
}

/// Finds out how the tables of a window are turned. `known` gives the angles
/// of those that need not be looked at, and `place` the pixels of a region.
pub(crate) fn stand_tables(
    pages: &mut [&mut Page],
    models: &Models,
    known: &dyn Fn(usize, &Region) -> Option<i32>,
    place: &dyn Fn(&Page, &Region) -> Option<Pixels>,
) -> vision::Result<()> {
    let mut places = Vec::new();
    let mut images = Vec::new();
    for (at, page) in pages.iter_mut().enumerate() {
        for (index, region) in page.regions.iter().enumerate().filter(|(_, r)| r.label == Label::Table) {
            let Some(bbox) = place(page, region) else { continue };
            if let Some(angle) = known(at, region) {
                page.tables.push(Table { region: index, bbox, angle, quads: None });
                continue;
            }
            places.push((at, index, bbox));
            images.push(ocr::crop(&page.image, bbox));
        }
    }
    for ((at, region, bbox), Stand { angle, quads }) in
        places.into_iter().zip(stands(models.cells()?, models.text()?, &images)?)
    {
        pages[at].tables.push(Table { region, bbox, angle, quads });
    }
    Ok(())
}

/// Whether the caption or note stands beside a table that is turned clockwise,
/// on the side where it belongs. Then it is turned as the table is.
fn is_clockwise(block: &Block, blocks: &[Block]) -> bool {
    let (Kind::Caption | Kind::Footnote, Some([x0, y0, x1, y1])) = (block.kind, block.bbox) else { return false };
    let width = x1 - x0;
    let is_beside = |[left, top, right, bottom]: BBox| {
        let gap = (left - x1).max(x0 - right);
        y1.min(bottom) - y0.max(top) >= (y1 - y0) / 2.0 && -width / 2.0 <= gap && gap <= width
    };
    let mut near = blocks.iter().filter(|b| visuals::is_visual(b.kind) && b.bbox.is_some_and(is_beside));
    let (Some(owner), None) = (near.next(), near.next()) else { return false };
    let Some(bbox) = owner.bbox.filter(|_| owner.kind == Kind::Table && owner.hints.angle == 270) else {
        return false;
    };
    let center = (x0 + x1) / 2.0;
    if block.kind == Kind::Caption { center <= bbox[0] } else { center >= bbox[2] }
}

/// The region of a block where lines are looked for, in the way of `like`.
fn area(page: &Page, block: &Block, like: &Area) -> Option<Area> {
    let (b, [w, h]) = (block.bbox?, page.pixels());
    let within = |v: f64, whole: f64| ((v * whole) as i64).clamp(0, whole as i64);
    let bbox = [within(b[0], w), within(b[1], h), within(b[2], w), within(b[3], h)];
    let is_clockwise = ocr::is_upright(bbox) && is_clockwise(block, &page.blocks);
    let looks_twice = like.looks_twice && block.kind == Kind::Text;
    (bbox[2] > bbox[0] && bbox[3] > bbox[1]).then(|| Area { bbox, is_clockwise, looks_twice, ..like.clone() })
}

/// The lines in the blocks of a page that are of certain kinds.
pub(crate) fn find_lines(
    page: &Page,
    model: &detect::Model,
    like: &Area,
    has_text: impl Fn(Kind) -> bool,
) -> vision::Result<Vec<Strip>> {
    let blocks = page.blocks.iter().filter(|b| has_text(b.kind));
    let mut out = Vec::new();
    for area in blocks.filter_map(|b| area(page, b, like)) {
        out.extend(ocr::find(model, &page.image, &area)?);
    }
    Ok(out)
}

/// The lines that were read, in points.
pub(crate) fn pieces(page: &Page, read: Vec<ocr::Line>) -> Vec<Piece> {
    let place = |b: Pixels| lines::in_points(b.map(|v| v as f64), page.size, page.scale);
    read.into_iter().filter_map(|line| Some(Piece::text(place(line.bbox)?, line.text))).collect()
}

/// Puts lines into the blocks of a page. `models` read again where small
/// pictures stand in a line.
pub(crate) fn fill(page: &mut Page, mut own: Vec<(usize, Vec<Line>)>, models: Option<&Models>) -> vision::Result<()> {
    let size = page.size;
    let again = |block: &Block, masks: &[BBox]| -> vision::Result<Vec<Line>> {
        let like = Area { masks: masks.to_vec(), ..Area::default() };
        let (Some(models), Some(area)) = (models, area(page, block, &like)) else { return Ok(Vec::new()) };
        let read = ocr::read(models.text()?, vec![ocr::find(models.lines()?, &page.image, &area)?])?;
        let pieces = read.into_iter().flatten().map(|l| Piece::text(l.bbox.map(|v| v as f64), l.text)).collect();
        Ok(lines::group(pieces, None))
    };
    let mut blocks = page.blocks.clone();
    let again: Option<inline_images::RereadBlock> = if models.is_some() { Some(&again) } else { None };
    inline_images::note(&mut blocks, &mut own, size, page.pixels(), again)?;
    lines::write(&mut blocks, &own, size);
    page.blocks = blocks;
    Ok(())
}

/// Removes pictures and formulas whose middle lies in a table.
fn clear_tables(blocks: &mut Vec<Block>) {
    let tables: Vec<BBox> = blocks.iter().filter(|b| b.kind == Kind::Table).filter_map(|b| b.bbox).collect();
    let is_inside = |b: &BBox| tables.iter().any(|t| geom::contains(t, geom::center_x(b), geom::center_y(b)));
    blocks.retain(|b| {
        !matches!(b.kind, Kind::Image | Kind::Equation | Kind::FormulaNumber) || !b.bbox.as_ref().is_some_and(is_inside)
    });
}

/// The text of a table, laid out as on the page.
fn table_text(page: &Page, block: &Block, models: &Models) -> vision::Result<String> {
    let bbox = block.bbox.and_then(|b| page.on_image(&b)).ok_or("a table without a size")?;
    let image = ocr::crop(&page.image, bbox).rot90(block.hints.angle / 90);
    let known = page.tables.iter().find(|t| t.bbox == bbox && t.angle == block.hints.angle);
    let entries = ocr::read_table(models.cells()?, models.text()?, &image, known.and_then(|t| t.quads.as_deref()))?;
    let size = [image.w as f64, image.h as f64];
    let items: Vec<(String, BBox)> = entries
        .iter()
        .filter_map(|entry| {
            let text = pyext::strip(&spatial::plain(&entry.text)).to_string();
            let b = entry.bbox();
            let b = geom::coerce([b[0].max(0.0), b[1].max(0.0), b[2].min(size[0]), b[3].min(size[1])])?;
            (!text.is_empty()).then_some((text, b))
        })
        .collect();
    Ok(spatial::project_items(&items.iter().map(|(text, b)| (&**text, *b)).collect::<Vec<_>>()))
}

fn read_tables(page: &mut Page, models: &Models) {
    clear_tables(&mut page.blocks);
    for at in 0..page.blocks.len() {
        if page.blocks[at].kind != Kind::Table {
            continue;
        }
        let text = table_text(page, &page.blocks[at], models).unwrap_or_else(|e| {
            LOG.warning(&format!("a table stays empty: {e}"));
            String::new()
        });
        page.blocks[at].content = Content::Plain(text);
    }
}

/// Joins the number of a formula with the formula before or after it. One
/// without a formula is text.
pub fn join_numbers(blocks: &mut Vec<Block>) {
    let kinds: Vec<Kind> = blocks.iter().map(|b| b.kind).collect();
    let mut keeps = vec![true; blocks.len()];
    for at in (0..blocks.len()).filter(|i| kinds[*i] == Kind::FormulaNumber) {
        let is = |i: usize, kind: Kind| kinds.get(i) == Some(&kind);
        let owner = if at > 0 && is(at - 1, Kind::Equation) {
            at - 1
        } else if is(at + 1, Kind::Equation) && !is(at + 2, Kind::FormulaNumber) {
            at + 1
        } else {
            blocks[at].kind = Kind::Text;
            continue;
        };
        let (own, number) = (blocks[owner].bbox.and_then(geom::valid), blocks[at].bbox.and_then(geom::valid));
        if let (Some(own), Some(number)) = (own, number) {
            blocks[owner].bbox = Some(geom::union(&own, &number));
        }
        if let Some(whole) = tagged(&blocks[owner].plain(), &blocks[at].plain()) {
            blocks[owner].content = Content::Plain(whole);
        }
        keeps[at] = false;
    }
    let mut keeps = keeps.into_iter();
    blocks.retain(|_| keeps.next() == Some(true));
}

/// How the pages are read.
#[derive(Clone, Debug)]
pub struct Options {
    pub drawing: Drawing,
    /// Whether pages that were turned or bent are made straight.
    pub straightens: bool,
    pub stop: Stop,
}

/// Reads the pages of a window from their pictures, for the tier `flash`.
pub fn read_flash(
    data: &Arc<[u8]>,
    window: std::ops::Range<usize>,
    models: &Models,
    options: &Options,
) -> crate::error::Result<Vec<Found>> {
    let mut pages = look(data, &window, models, options, |_, _, page| Ok(page))?;
    stand_tables(&mut pages.iter_mut().collect::<Vec<_>>(), models, &|_, _| None, &Page::crop_place)?;
    pages.iter_mut().for_each(|page| page.build_blocks(false));
    let strips = spread(pages.len(), |at| find_lines(&pages[at], models.lines()?, &Area::default(), lines::has_text))?;
    let read = ocr::read(models.text()?, strips)?;
    let pages: Vec<_> = pages.into_iter().zip(read).map(|page| std::sync::Mutex::new(Some(page))).collect();
    let done = spread(pages.len(), |at| {
        let page = pages[at].lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        let (mut page, read) = page.ok_or("a page is read once")?;
        let own = lines::assign(&page.blocks, pieces(&page, read), page.size, lines::has_text);
        fill(&mut page, own, Some(models))?;
        read_tables(&mut page, models);
        join_numbers(&mut page.blocks);
        visuals::attach(&mut page.blocks, &page.image).ok_or("a picture cannot be cut out")?;
        Ok(Found { blocks: page.blocks, straightened: page.straightened })
    })?;
    Ok(done)
}

/// Takes from the blocks what is known about pictures in their text. The
/// numbers are those of the page and the block.
pub fn take_inline_images(pages: &mut [Vec<Block>]) -> Vec<((usize, usize), InlineImages)> {
    let mut out = Vec::new();
    for (page, blocks) in pages.iter_mut().enumerate() {
        for (at, block) in blocks.iter_mut().enumerate() {
            out.extend(block.hints.inline_images.take().map(|group| ((page, at), *group)));
        }
    }
    out
}
