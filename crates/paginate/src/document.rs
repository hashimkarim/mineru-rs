//! PDF files with long pages: the port of DocVortex's
//! `document/pdf_pagination.py` and of `prepare_pdf_for_mineru`. A long page
//! that is a picture is divided as one; the drawing instructions of others are
//! shared out, and where that cannot be done the page is drawn.

use std::ops::Range;

use imgops::Rgb;
use pdfdoc::Document;
use pdfium::sys;
use pdfobj::build::{Builder, Copier, dict, numbers};
use pdfobj::{File, Object, Page};
use pyext::log::Logger;
use serde_json::{Map, Value, json};

use crate::content::{Content, layers, read_content, rotation};
use crate::image::{FOLD, PERCEPTUAL, Pages, Upright, compressed};
use crate::plan::{Encoding, MOST_IN_MEMORY, Note, Options, Plan, Protected, Source, Status, plan, sha256};
use crate::protect::{Protection, failed, protect};
use crate::single::{Single, is_long_image, read_page};
use crate::stop::{Step, Stop, limit};
use crate::streams::dict_of;
use crate::vector::{Slices, divide, seams, verify};
use crate::{Error, Result, image};

const LOG: Logger = Logger("paginate");

const MOST_BYTES: usize = 256 << 20;
/// The width of the pictures of pages.
const WIDTH: f64 = 1440.0;
/// The width of those that only show where to cut.
const PLAN_WIDTH: f64 = 768.0;
/// How many rows are drawn at once, and how many more on each side so that
/// they look the same as in one piece.
const STRIP: usize = 4096;
const GUARD: usize = 2;

const VECTOR: &str = "pdf-vector-pagination-v1";
const RASTER: &str = "pdf-raster-pagination-v1";

/// The pages that were taken out of a file.
#[derive(Clone, Copy)]
pub struct Chosen<'a> {
    pub original: &'a Document,
    /// The numbers that they have there, from 0.
    pub pages: &'a [usize],
    /// Those that were asked for but cannot be read.
    pub broken: &'a [usize],
}

/// A file whose long pages are divided. Pages that cannot be read are empty
/// ones in it.
pub struct Division {
    pub pdf: Vec<u8>,
    /// Where each page comes from.
    pub plan: Value,
}

/// What may be divided in a file.
struct Candidates<'a> {
    file: &'a File,
    /// Width and height of all pages.
    sizes: Vec<[f64; 2]>,
    pages: Vec<Candidate>,
}

#[derive(Clone, Copy, PartialEq)]
enum Candidate {
    None,
    Long,
    /// A page of a usual size with one long picture on it.
    WithLongImage,
}

/// `None` if nothing in the file has to or can be divided.
fn candidates<'a>(document: &'a Document, options: &Options) -> Result<Option<Candidates<'a>>> {
    let invalid = |why: &str| Err(Error::Invalid(why.into()));
    let data = document.data();
    let head = &data[..data.len().min(1024 + 5)];
    let Some(header) = head.windows(5).position(|part| part == b"%PDF-") else {
        return invalid("Expected PDF bytes");
    };
    let count = document.page_count();
    let sizes: pdfium::Result<Vec<[f64; 2]>> =
        (0..count).map(|index| document.pdf.page_size(index).map(|(w, h)| [w, h])).collect();
    let Ok(sizes) = sizes else { return invalid("Malformed long-page PDF input") };
    if !sizes.iter().flatten().all(|side| side.is_finite() && *side > 0.0) {
        return invalid("Invalid PDF page dimensions");
    }
    if document.pdf.is_encrypted() {
        return Ok(None);
    }
    let is_long = |[w, h]: &[f64; 2]| *h > w * options.target_ratio * 1.5;
    if data.len() > MOST_BYTES {
        if sizes.iter().any(is_long) {
            return Err(Error::Limit("PDF input exceeds adaptation byte budget".into()));
        }
        return Ok(None);
    }
    if count == 0 {
        return invalid("Malformed long-page PDF input");
    }
    if header > 0 {
        return Ok(None);
    }
    let Some(file) = document.file().filter(|file| file.pages.len() == count) else { return Ok(None) };
    let is_there = |dict: &pdfobj::Dict, key: &str| file.get(dict, key).is_some_and(|v| v != Object::Null);
    let root = dict_of(file, &file.trailer, "Root");
    if is_there(&file.trailer, "Encrypt") || is_there(&root, "AcroForm") || is_there(&root, "Perms") {
        return Ok(None);
    }
    let mut pages = Vec::with_capacity(count);
    for (Page { dict: page, .. }, size) in file.pages.iter().zip(&sizes) {
        let number = |key: &str| file.get(page, key).map_or(Some(1.0), |v| v.number());
        let is_scaled = number("UserUnit") != Some(1.0);
        if page.has(FOLD) && number(FOLD) == Some(1.0) {
            pages.push(Candidate::None);
        } else if is_long(size) {
            if is_scaled {
                return Ok(None);
            }
            pages.push(Candidate::Long);
        } else {
            let objects = dict_of(file, &dict_of(file, page, "Resources"), "XObject");
            let image = match &objects.0[..] {
                [(_, image)] if !is_scaled => file.resolve(image),
                _ => Object::Null,
            };
            let turn = file.get(page, "Rotate").and_then(|v| v.number()).unwrap_or(0.0);
            let is_long = image.dict().is_some_and(|image| {
                image.raw("Subtype").is_some_and(|kind| file.resolve(kind).is_name("Image"))
                    && is_long_image(file, image, turn, options)
            });
            pages.push(if is_long { Candidate::WithLongImage } else { Candidate::None });
        }
    }
    let has_any = pages.iter().any(|page| *page != Candidate::None);
    Ok(has_any.then_some(Candidates { file, sizes, pages }))
}

enum Output {
    /// The picture itself, or what the page looks like.
    Pictures(&'static str, Pages),
    Slices(Slices),
}

impl Output {
    fn strategy(&self) -> &'static str {
        match self {
            Output::Pictures(strategy, _) => strategy,
            Output::Slices(_) => "vector_split",
        }
    }
}

/// A page that was divided.
struct Part {
    output: Output,
    plan: Plan,
    /// Where its parts begin and end, in points from the top.
    cuts: Vec<f64>,
}

/// Why a page stays as it is.
enum Kept {
    Page,
    /// It cannot be read or measured, so that the whole file is left alone.
    File,
}

/// The scale of the picture of a page and its size.
#[derive(Clone, Copy)]
struct Grid {
    scale: f64,
    size: [usize; 2],
}

impl Grid {
    fn new([width, height]: [f64; 2], options: &Options, most_width: f64) -> Step<Self> {
        let scale = (options.dpi / 72.0).min(most_width / width);
        let [w, h] = [width * scale, height * scale].map(f64::ceil);
        let most = f64::from(i32::MAX);
        if !(w <= most && h <= most) {
            return limit("PDF raster exceeds max_source_pixels");
        }
        Ok(Self { scale, size: [w as usize, h as usize] })
    }

    fn pixels(&self) -> usize {
        self.size[0] * self.size[1]
    }

    /// Fails for a picture that is too large to draw at once.
    fn whole(self, options: &Options) -> Step<Self> {
        if self.pixels() > most_pixels(options) { limit("PDF raster exceeds max_source_pixels") } else { Ok(self) }
    }
}

fn most_pixels(options: &Options) -> usize {
    options.max_source_pixels.min(MOST_IN_MEMORY)
}

/// Draws a picture in strips, each a little higher than needed. `draw` gives
/// rows with blue first.
fn in_strips([width, height]: [usize; 2], draw: impl Fn(Range<usize>) -> pdfium::Result<Vec<u8>>) -> Step<Vec<u8>> {
    let row = width * 3;
    let mut out = Vec::with_capacity(row * height);
    for start in (0..height).step_by(STRIP) {
        let end = height.min(start + STRIP);
        let rows = start.saturating_sub(GUARD)..height.min(end + GUARD);
        let first = start - rows.start;
        let strip = draw(rows.clone()).map_err(failed)?;
        if strip.len() != row * rows.len() {
            return Err(Error::Invalid("PDF raster geometry differs from preflight".into()).into());
        }
        let strip = strip[first * row..(first + end - start) * row].as_chunks::<3>().0;
        out.extend(strip.iter().flat_map(|[b, g, r]| [*r, *g, *b]));
    }
    Ok(out)
}

fn draw(document: &Document, index: usize, grid: Grid) -> Step<Vec<u8>> {
    let page = document.pdf.page(index).map_err(failed)?;
    in_strips(grid.size, |rows| page.render_rows(grid.scale, rows))
}

/// Draws the part of a page between two places, given in points, with `size`
/// pixels.
fn draw_part(
    page: &pdfium::Page,
    [top, bottom]: [f64; 2],
    size @ [width, rows]: [usize; 2],
    height: f64,
) -> Step<Vec<u8>> {
    let sx = width as f64 / f64::from(page.width());
    let sy = rows as f64 / (bottom - top);
    let own_sy = sy * height / f64::from(page.height());
    in_strips(size, |strip| {
        let f = (-top * sy - strip.start as f64) as f32;
        let matrix = sys::Matrix { a: sx as f32, b: 0.0, c: 0.0, d: own_sy as f32, e: 0.0, f };
        page.render_with(matrix, [width, strip.len()])
    })
}

/// The places in points where a plan cuts a page.
fn in_points(plan: &Plan, height: f64, scale: f64) -> Vec<f64> {
    let mut cuts: Vec<f64> = plan.cuts.iter().map(|cut| *cut as f64 / scale).collect();
    if let Some(end) = cuts.last_mut() {
        *end = height;
    }
    cuts
}

struct Splitting<'a> {
    document: &'a Document,
    file: &'a File,
    options: &'a Options,
    /// The hash of the file.
    sha256: &'a str,
}

impl Splitting<'_> {
    fn size(&self, index: usize) -> Step<[f64; 2]> {
        self.document.page_size(index).map_err(failed)
    }

    /// Pictures higher than this may be cut.
    fn protection(&self, index: usize, grid: Grid) -> Step<Protection> {
        let most = self.size(index)?[0] * self.options.target_ratio * 1.5;
        protect(self.document, index, grid.scale, grid.size, most)
    }

    /// Finds places to cut in a picture of the page.
    fn plan(&self, index: usize, grid: Grid, options: &Options, algorithm: &'static str) -> Step<Plan> {
        let protection = self.protection(index, grid)?;
        let rgb = draw(self.document, index, grid)?;
        let source = Source {
            rgb: &rgb,
            size: grid.size,
            original_size: grid.size,
            sha256: self.sha256.into(),
            mode: "RGB",
            orientation: 1,
            profile: None,
            is_plain_jpeg: false,
            can_have_folds: false,
        };
        Ok(plan(source, options, protection.rows(), algorithm)?)
    }

    /// The picture that the page is or has on it.
    fn as_image(&self, index: usize, page: &Page, is_inside: bool) -> Step<Option<Part>> {
        let Single { prepared, place } = match read_page(self.file, &page.dict, self.options, is_inside) {
            Err(Stop::Unsupported(_) | Stop::Unmeasured(_)) => return Ok(None),
            single => single?,
        };
        let Some(plan) = prepared.plan.filter(|plan| !is_inside || plan.page_count() > 1) else { return Ok(None) };
        let [_, height] = self.size(index)?;
        let cuts = if is_inside {
            let media = self.file.numbers(&page.dict, "MediaBox").and_then(|v| v.try_into().ok());
            let turn = rotation(self.file, &page.dict)? as i32;
            // As it is in the file: turned boxes have their corners in order.
            let frame = pdfdoc::geom::Frame { bbox: media.ok_or(Stop::Broken)?, rotation: turn };
            let ([a, d], [e, f]) = (place.size, place.at);
            let (one, other) = (frame.point((e, f)).1, frame.point((e + a, f + d)).1);
            let (top, bottom) = (one.min(other).max(0.0), height.min(one.max(other)));
            plan.cuts.iter().map(|cut| top + (bottom - top) * *cut as f64 / plan.height as f64).collect()
        } else {
            in_points(&plan, height, plan.height as f64 / height)
        };
        Ok(Some(Part { output: Output::Pictures("extract_image", prepared.pages), plan, cuts }))
    }

    /// A plan that cuts where pages that were joined meet.
    fn plan_of_seams(&self, cuts: &[f64], [w, h]: [f64; 2]) -> Option<Plan> {
        let options = self.options;
        let output = options.dpi / 72.0;
        let output_width = (w * output).ceil();
        let most = most_pixels(options);
        for pair in cuts.windows(2) {
            let height = ((pair[1] - pair[0]) * output).ceil();
            if output_width * height > most as f64 || options.max_page_height.is_some_and(|most| height > most as f64) {
                return None;
            }
        }
        let mut scale = output.min(PLAN_WIDTH / w);
        let grid = |scale: f64| [w, h].map(|side| (side * scale).ceil() as usize);
        let mut size = grid(scale);
        if size[0] * size[1] > most {
            let width = (most as f64 * (w / h)).sqrt().floor().max(64.0);
            scale = scale.min(width / w).min((most / width as usize) as f64 / h);
            size = grid(scale);
            if size[0] * size[1] > most {
                scale = scale.next_down();
                size = grid(scale);
            }
            if size[0] < 64 || size[1] < cuts.len() {
                return None;
            }
        }
        let last = cuts.len() - 1;
        let place = |(at, y): (usize, &f64)| match at {
            0 => 0,
            at if at == last => size[1],
            _ => pyext::round0(y * scale) as usize,
        };
        let cuts: Vec<usize> = cuts.iter().enumerate().map(place).collect();
        let options = Options { is_lossless: true, ..options.clone() }.at_scale(scale, output);
        let is_usable =
            |pair: &[usize]| pair[0] < pair[1] && options.max_page_height.is_none_or(|most| pair[1] - pair[0] <= most);
        if !cuts.windows(2).all(is_usable) {
            return None;
        }
        Some(Plan {
            source_sha256: self.sha256.into(),
            pixels_sha256: self.sha256.into(),
            profile_sha256: None,
            width: size[0],
            height: size[1],
            cuts,
            options,
            status: Status::Partitioned,
            notes: vec![Note::new("stitched_form_pages", "按拼接的原始页面边界分页", None)],
            source_mode: "PDF",
            orientation: 1,
            has_folds: false,
            algorithm: VECTOR,
            encoding: Encoding::Flate,
        })
    }

    /// Divides where joined pages meet. Otherwise says whether they were
    /// found.
    fn at_seams(
        &self,
        index: usize,
        page: &Page,
        size: [f64; 2],
        content: &Content,
    ) -> Step<std::result::Result<Part, bool>> {
        let cuts = match seams(self.file, page, content, self.options) {
            Ok(Some(cuts)) => cuts,
            Ok(None) | Err(Stop::Unsupported(_)) => return Ok(Err(false)),
            Err(stop) => return Err(stop),
        };
        let Some(plan) = self.plan_of_seams(&cuts, size) else { return Ok(Err(true)) };
        let divided = divide(self.file, page, &cuts, content).and_then(|slices| {
            verify(self.document, index, &slices, self.file, &cuts, self.size(index)?[0], true)?;
            Ok(slices)
        });
        match divided {
            Ok(slices) => Ok(Ok(Part { output: Output::Slices(slices), plan, cuts })),
            Err(Stop::Unsupported(_)) => Ok(Err(true)),
            Err(stop) => Err(stop),
        }
    }

    /// Shares out what the page draws. `None` if there is no place to cut.
    fn as_slices(&self, index: usize, page: &Page, size: [f64; 2], content: &Content) -> Step<Option<Part>> {
        let has_seams = match self.at_seams(index, page, size, content)? {
            Ok(part) => return Ok(Some(part)),
            Err(has_seams) => has_seams,
        };
        let grid = Grid::new(size, self.options, PLAN_WIDTH)?.whole(self.options)?;
        let output = if has_seams { self.options.dpi / 72.0 } else { grid.scale };
        let options = Options { is_lossless: true, ..self.options.clone() }.at_scale(grid.scale, output);
        let plan = self.plan(index, grid, &options, VECTOR)?;
        if plan.page_count() == 1 {
            return Ok(None);
        }
        let [width, height] = self.size(index)?;
        let cuts = in_points(&plan, height, grid.scale);
        let slices = divide(self.file, page, &cuts, content)?;
        verify(self.document, index, &slices, self.file, &cuts, width, false)?;
        Ok(Some(Part { output: Output::Slices(slices), plan, cuts }))
    }

    /// Draws the page and divides the picture.
    fn as_drawn(&self, index: usize, size: [f64; 2]) -> Step<Option<Part>> {
        const STRATEGY: &str = "render_page";
        let [own_width, own_height] = self.size(index)?;
        let grid = Grid::new(size, self.options, WIDTH)?;
        let most = most_pixels(self.options);
        if grid.pixels() <= most {
            let protection = self.protection(index, grid)?;
            let [w, h] = grid.size;
            let rgb = draw(self.document, index, grid)?.as_chunks().0.to_vec();
            let options = Options { dpi: grid.scale * 72.0, ..self.options.clone() };
            let image = Rgb::from_vec(w, h, rgb);
            let source = Upright {
                original_size: grid.size,
                sha256: sha256(image.data.as_flattened()),
                image,
                mode: "RGB",
                orientation: 1,
                profile: None,
                jpeg: None,
                can_have_folds: false,
            };
            let rows @ Protected { always, .. } = protection.rows();
            let algorithm = if always.is_empty() { "image-pagination-v9" } else { "pdf-pagination-v2" };
            let prepared = image::divide(source, &options, rows, algorithm)?;
            let Some(plan) = prepared.plan.filter(|plan| plan.page_count() > 1) else { return Ok(None) };
            let cuts = in_points(&plan, own_height, grid.scale);
            return Ok(Some(Part { output: Output::Pictures(STRATEGY, prepared.pages), plan, cuts }));
        }
        // The picture is too large, so that a small one shows where to cut.
        let small = Grid::new(size, self.options, PLAN_WIDTH)?.whole(self.options)?;
        let width = grid.size[0];
        let most_height = (most / width).max(1);
        let most_height = self.options.max_page_height.map_or(most_height, |own| own.min(most_height));
        let options = Options { max_page_height: Some(most_height), ..self.options.clone() };
        let plan = self.plan(index, small, &options.at_scale(small.scale, grid.scale), RASTER)?;
        if plan.page_count() == 1 {
            return Ok(None);
        }
        let cuts = in_points(&plan, own_height, small.scale);
        let page = self.document.pdf.page(index).map_err(failed)?;
        let mut images = Vec::new();
        for cut in cuts.windows(2) {
            let height = cut[1] - cut[0];
            let rows = pyext::round0(height * grid.scale).max(1.0) as usize;
            if width * rows > most {
                return limit("PDF raster exceeds max_source_pixels");
            }
            let rgb = draw_part(&page, [cut[0], cut[1]], [width, rows], own_height)?;
            images.push(compressed(&rgb, [width, rows], [own_width, height]));
        }
        let pages = Pages { images, profile: None, intent: PERCEPTUAL.into(), are_folds: false };
        Ok(Some(Part { output: Output::Pictures(STRATEGY, pages), plan, cuts }))
    }

    fn page(&self, index: usize, kind: Candidate, size: [f64; 2]) -> Result<std::result::Result<Part, Kept>> {
        let page = &self.file.pages[index];
        let note = |why: &str| LOG.debug(&format!("long page {}: {why}", index + 1));
        let kept = |stop: Stop| {
            match stop {
                Stop::Fatal(e) => return Err(e),
                Stop::Unmeasured(why) | Stop::Unsupported(why) => note(why),
                Stop::Broken => note("cannot be read"),
            }
            Ok(Err(Kept::File))
        };
        let is_inside = kind == Candidate::WithLongImage;
        let has_objects = !dict_of(self.file, &dict_of(self.file, &page.dict, "Resources"), "XObject").0.is_empty();
        if has_objects && !crate::content::has_hidden_layers(self.file) {
            match self.as_image(index, page, is_inside) {
                Ok(Some(part)) if part.plan.page_count() > 1 => return Ok(Ok(part)),
                Ok(Some(_)) => return Ok(Err(Kept::Page)),
                Ok(None) => {}
                Err(stop) => return kept(stop),
            }
        }
        if is_inside {
            return Ok(Err(Kept::Page));
        }
        let content = match read_content(self.file, page) {
            Ok(content) => Some(content),
            Err(Stop::Unsupported(why)) => {
                note(why);
                None
            }
            Err(stop) => return kept(stop),
        };
        if let Some(content) = content {
            match self.as_slices(index, page, size, &content) {
                Ok(slices) => return Ok(slices.ok_or(Kept::Page)),
                Err(Stop::Unsupported(why) | Stop::Unmeasured(why)) => note(why),
                Err(Stop::Broken) => note("cannot be divided as it is"),
                Err(Stop::Fatal(e)) => return Err(e),
            }
        }
        match self.as_drawn(index, size) {
            Ok(drawn) => Ok(drawn.ok_or(Kept::Page)),
            Err(stop) => kept(stop),
        }
    }
}

/// Where a page of the new file is from.
struct Origin {
    page: usize,
    /// Which part it is, from where to where in points, and how it was made.
    /// `None` for a page that cannot be read.
    part: Option<(usize, [f64; 2], &'static str)>,
}

impl Origin {
    fn to_json(&self, index: usize) -> Value {
        match &self.part {
            Some((part, range, strategy)) => json!({
                "output_page_index": index, "slice_index": part, "source_page_index": self.page,
                "source_y_range_pt": range, "strategy": strategy,
            }),
            None => json!({"output_page_index": index, "source_page_index": self.page, "strategy": "broken"}),
        }
    }
}

/// Puts empty pages where some could not be read.
fn with_broken(pdf: Vec<u8>, origins: Vec<Origin>, broken: &[usize]) -> Step<(Vec<u8>, Vec<Origin>)> {
    let file = File::open(pdf).ok_or(Stop::Broken)?;
    let media = file.pages.first().and_then(|page| file.numbers(&page.dict, "MediaBox")).ok_or(Stop::Broken)?;
    let [x0, y0, x1, y1] = media.try_into().map_err(|_| Stop::Broken)?;
    let mut all: Vec<(Option<usize>, Origin)> =
        origins.into_iter().enumerate().map(|(at, origin)| (Some(at), origin)).collect();
    all.extend(broken.iter().map(|page| (None, Origin { page: *page, part: None })));
    all.sort_by_key(|(_, origin)| origin.page);
    let mut out = Builder::new();
    let mut copier = Copier::new(&file);
    let mut origins = Vec::new();
    for (at, origin) in all {
        match at {
            Some(at) => copier.copy_page(at, &mut out),
            None => out.add_page(dict(vec![
                ("MediaBox", numbers(&[0.0, 0.0, x1 - x0, y1 - y0])),
                ("Resources", Object::Dict(pdfobj::Dict::default())),
            ])),
        }
        origins.push(origin);
    }
    Ok((out.finish(), origins))
}

/// Title and the like.
fn copy_info(file: &File, to: &mut Builder) {
    let info = file.leniently(|file| dict_of(file, &file.trailer, "Info"));
    for key in ["Title", "Author", "Subject", "Keywords", "Creator"] {
        if let Some(text @ Object::Str(_)) = file.leniently(|file| file.get(&info, key)) {
            to.set_info(key, text);
        }
    }
}

/// Divides the long pages of a file. `None` if it stays as it is. `chosen`
/// says where its pages are from if they were taken out of another file.
pub fn divide_long_pages(document: &Document, chosen: Option<Chosen>, options: &Options) -> Result<Option<Division>> {
    let Some(Candidates { file, sizes, pages }) = candidates(document, options)? else { return Ok(None) };
    if file.is_flawed() {
        return Ok(None);
    }
    if let Some(chosen) = &chosen {
        match candidates(chosen.original, options) {
            Ok(Some(original)) if !original.file.is_flawed() => {}
            Ok(_) | Err(Error::Invalid(_)) => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    let sha = sha256(document.data());
    let splitting = Splitting { document, file, options, sha256: &sha };
    let count = pages.len();
    let mut out = Builder::new();
    let mut copier = Copier::new(file);
    copy_info(file, &mut out);
    let mut origins: Vec<Origin> = Vec::new();
    let mut strategies: Vec<&str> = Vec::new();
    let mut only_plan = None;
    for (index, (kind, size)) in pages.iter().zip(&sizes).enumerate() {
        if *kind != Candidate::None {
            match splitting.page(index, *kind, *size)? {
                Ok(Part { output, plan, cuts }) => {
                    let parts = cuts.len() - 1;
                    if count > 1 && origins.len() + parts + count - index - 1 > options.max_pages {
                        return Err(Error::Limit("Combined PDF exceeds max_pages".into()));
                    }
                    let strategy = output.strategy();
                    if !strategies.contains(&strategy) {
                        strategies.push(strategy);
                    }
                    match output {
                        Output::Pictures(_, pages) => pages.write(&mut out),
                        Output::Slices(slices) => slices.write(&mut copier, &mut out),
                    }
                    let part = |(at, cut): (usize, &[f64])| Some((at, [cut[0], cut[1]], strategy));
                    let parts = cuts.windows(2).enumerate().map(part);
                    origins.extend(parts.map(|part| Origin { page: index, part }));
                    only_plan = (count == 1).then_some(plan);
                    continue;
                }
                Err(Kept::Page) => {}
                Err(Kept::File) => {
                    LOG.warning("Long pages are not divided, as the file cannot be read well enough");
                    return Ok(None);
                }
            }
        }
        copier.copy_page(index, &mut out);
        let page = &file.pages[index].dict;
        let unit = file.get(page, "UserUnit").and_then(|unit| unit.number()).unwrap_or(1.0);
        origins.push(Origin { page: index, part: Some((0, [0.0, size[1] * unit], "passthrough")) });
    }
    let strategy = match &strategies[..] {
        [] => return Ok(None),
        [one] => *one,
        _ => "mixed",
    };
    if let Some(layers) = layers(file) {
        let layers = copier.copy(&layers, &mut out);
        out.set_root("OCProperties", layers);
    }
    if file.is_flawed() {
        LOG.warning("Long pages are not divided, as the file has flaws");
        return Ok(None);
    }
    let mut pdf = out.finish();
    if let Some(chosen) = &chosen {
        for origin in &mut origins {
            origin.page = chosen.pages[origin.page];
        }
        if !chosen.broken.is_empty() {
            (pdf, origins) = match with_broken(pdf, origins, chosen.broken) {
                Ok(found) => found,
                Err(Stop::Fatal(e)) => return Err(e),
                Err(_) => return Err(Error::Invalid("The divided file cannot be read".into())),
            };
        }
    }
    let source = chosen.map_or(document, |chosen| chosen.original);
    let sha = if chosen.is_some() { sha256(source.data()) } else { sha };
    let mut json = Map::new();
    json.insert("output_page_count".into(), json!(origins.len()));
    let mappings = origins.iter().enumerate().map(|(index, origin)| origin.to_json(index)).collect();
    json.insert("page_mappings".into(), mappings);
    if let Some(plan) = only_plan {
        json.insert("plan".into(), plan.to_json());
    }
    json.insert("schema_version".into(), json!(1));
    json.insert("scope".into(), json!(if chosen.is_some() { "selection" } else { "document" }));
    json.insert("source_page_count".into(), json!(source.page_count()));
    json.insert("source_pdf_sha256".into(), json!(sha));
    json.insert("strategy".into(), json!(strategy));
    Ok(Some(Division { pdf, plan: Value::Object(json) }))
}
