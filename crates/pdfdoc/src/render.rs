//! Pictures of whole pages, and how large they are made.

use imgops::Rgb;
use pdfium::{Bitmap, PAGEOBJ_FORM, PAGEOBJ_IMAGE, PAGEOBJ_PATH, PAGEOBJ_TEXT, Page, Result, sys};

use crate::bitmap::{BGRA, Pixels};
use crate::geom::{self, BBox, Frame, IDENTITY, Matrix};
use crate::objects::{self, Raw};
use crate::{Document, images};

/// The longest side of a page's picture.
const MAX_EDGE: f64 = 3500.0;
/// A smaller page than A4 is drawn larger, up to this.
const MAX_UPSCALE_DPI: f64 = 320.0;
const A4: [f64; 2] = [595.276, 841.890];
/// Very small pages get this many pixels if there is detail to see.
const SMALL_PAGE_EDGE: f64 = 1600.0;
const MAX_OBJECTS: i32 = 256;
const DEFAULT_DPI: u32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub dpi: u32,
    /// Draw small pages larger.
    pub upscale: bool,
    /// The longest side in pixels. Pages that would be larger are drawn smaller.
    pub longest: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self { dpi: DEFAULT_DPI, upscale: true, longest: MAX_EDGE as u32 }
    }
}

impl Options {
    /// As the variables of MinerU say, or those of DocVortex.
    pub fn from_environment() -> Self {
        let own = Self::of_docvortex();
        let upscale = match word("MINERU_PDF_AUTO_UPSCALE").as_str() {
            "1" | "true" | "yes" | "on" => true,
            "0" | "false" | "no" | "off" => false,
            _ => own.upscale,
        };
        Self { dpi: positive("MINERU_PDF_RENDER_DPI").unwrap_or(own.dpi), upscale, ..own }
    }

    /// For what DocVortex draws by itself.
    pub fn of_docvortex() -> Self {
        let is_off = matches!(word("DOCVORTEX_PDF_AUTO_UPSCALE").as_str(), "0" | "false" | "no" | "off");
        Self { dpi: positive("DOCVORTEX_PDF_RENDER_DPI").unwrap_or(DEFAULT_DPI), upscale: !is_off, ..Self::default() }
    }
}

fn word(name: &str) -> String {
    pyext::env::var(name).unwrap_or_default().trim().to_lowercase()
}

/// A variable that is a number above zero; others do not count.
fn positive(name: &str) -> Option<u32> {
    pyext::env::number(name).ok().flatten().filter(|number| *number > 0)
}

/// Makes `scale` small enough for a side of `long` points, also after the
/// number of pixels is rounded up.
fn clamp(mut scale: f64, long: f64, max: f64) -> f64 {
    if long <= 0.0 {
        return scale;
    }
    if long * scale > max {
        scale = max / long;
    }
    while scale > 0.0 && (long * scale).ceil() > max {
        scale = scale.next_down();
    }
    scale
}

/// The scale that a page's size asks for, and a larger one for very small
/// pages with detail.
fn scales([a, b]: [f64; 2], options: Options) -> (f64, Option<f64>) {
    let dpi = f64::from(options.dpi);
    let base = dpi / 72.0;
    let (short, long) = if b < a { (b, a) } else { (a, b) };
    let is_usable = 0.0 < short && short <= long;
    if !options.upscale || MAX_UPSCALE_DPI <= dpi || !is_usable {
        return (base, None);
    }
    let fit = (A4[1] / long).min(A4[0] / short);
    if fit <= 1.01 {
        return (base, None);
    }
    let regular = (dpi * fit).min(MAX_UPSCALE_DPI) / 72.0;
    if options.dpi != DEFAULT_DPI || (long * regular).ceil() >= SMALL_PAGE_EDGE {
        return (regular, None);
    }
    (regular, Some(clamp(SMALL_PAGE_EDGE / long, long, SMALL_PAGE_EDGE)))
}

/// The pixels per point that a page is drawn with.
pub fn scale(page: &Page, options: Options) -> f64 {
    let size = [f64::from(page.width()), f64::from(page.height())];
    let (regular, target) = scales(size, options);
    let base = f64::from(options.dpi) / 72.0;
    let scale = if regular > base {
        let mut look = Look { page, base, regular, target, detail: Detail::default() };
        look.scale().unwrap_or(regular)
    } else {
        regular
    };
    clamp(scale, size[0].max(size[1]), f64::from(options.longest))
}

/// The picture of a page without its form fields.
pub fn draw(page: &Page, options: Options) -> Result<(Rgb, f64)> {
    let scale = scale(page, options);
    Ok((pixels(page.render_without_forms(scale)?), scale))
}

/// The picture of a page as a viewer shows it.
pub fn draw_with_forms(page: &Page, options: Options) -> Result<Rgb> {
    page.render(scale(page, options), true).map(pixels)
}

fn pixels(bitmap: Bitmap) -> Rgb {
    Rgb::from_vec(bitmap.width, bitmap.height, bitmap.rgb.as_chunks::<3>().0.to_vec())
}

/// What is painted on a page, as far as it says how large to draw it.
#[derive(Default)]
struct Detail {
    has_vectors: bool,
    has_unknown: bool,
    is_only_images: bool,
    paths: usize,
    image_dpis: Vec<f64>,
    /// An image over the whole page and the scale its pixels are enough for.
    full: Option<(Raw, f64)>,
}

struct Look<'a> {
    page: &'a Page,
    base: f64,
    regular: f64,
    target: Option<f64>,
    detail: Detail,
}

struct Container {
    raw: Raw,
    is_form: bool,
    matrix: Matrix,
    depth: usize,
    /// The visible page if the objects count as detail.
    frame: Option<BBox>,
}

impl Look<'_> {
    /// `None` where nothing more than the usual scale is certain.
    fn scale(&mut self) -> Option<f64> {
        let fns = self.page.fns();
        self.detail.is_only_images = true;
        let frame = match self.target {
            Some(_) => Some(self.page.bbox().ok()?),
            None => None,
        };
        let mut stack = vec![Container { raw: self.page.raw(), is_form: false, matrix: IDENTITY, depth: 0, frame }];
        let mut seen = 0;
        while let Some(container) = stack.pop() {
            // SAFETY: the page is open, and so are the forms on it. An index that they do not
            // have gives null.
            let count = unsafe {
                if container.is_form {
                    (fns.FPDFFormObj_CountObjects)(container.raw)
                } else {
                    (fns.FPDFPage_CountObjects)(container.raw)
                }
            };
            let left = MAX_OBJECTS - seen;
            if count < 0 || container.depth > objects::MAX_DEPTH || (count > left && container.frame.is_none()) {
                return None;
            }
            for index in 0..count.min(left) {
                // SAFETY: the page is open, and so are the forms on it. An index that they do not
                // have gives null.
                let raw = unsafe {
                    if container.is_form {
                        (fns.FPDFFormObj_GetObject)(container.raw, index as _)
                    } else {
                        (fns.FPDFPage_GetObject)(container.raw, index)
                    }
                };
                if raw.is_null() {
                    return None;
                }
                stack.extend(self.look(raw, &container)?);
            }
            seen += count;
            if seen > MAX_OBJECTS {
                let is_drawing = self.detail.has_vectors && self.detail.image_dpis.is_empty();
                return self.target.filter(|_| is_drawing);
            }
        }
        self.decide()
    }

    fn decide(&self) -> Option<f64> {
        let detail = &self.detail;
        if detail.full.is_none() && detail.has_vectors {
            return self.target;
        }
        if let (Some((raw, scale)), Some(target), [_]) = (detail.full, self.target, &detail.image_dpis[..])
            && !detail.has_unknown
            && scale > self.regular
            && self.is_opaque(raw)
        {
            return Some(target.min(scale));
        }
        // Enlarging a picture beyond its own pixels shows nothing new.
        let dpi = detail.image_dpis.iter().copied().reduce(f64::max).filter(|dpi| dpi.is_finite());
        let dpi = dpi.filter(|_| detail.is_only_images)?;
        Some(self.regular.min((self.base * 72.0).max(dpi) / 72.0))
    }

    /// Notes one object. Gives the container it is, if it is a form.
    fn look(&mut self, raw: Raw, within: &Container) -> Option<Option<Container>> {
        let fns = self.page.fns();
        let frame = within.frame.filter(|frame| self.is_visible(raw, &within.matrix, *frame));
        // SAFETY: the object belongs to a page that is open.
        let is_detail = match unsafe { (fns.FPDFPageObj_GetType)(raw) } {
            // SAFETY: the object belongs to a page that is open.
            PAGEOBJ_TEXT => match unsafe { (fns.FPDFTextObj_GetTextRenderMode)(raw) } {
                3 => return Some(None),
                mode => mode != 7 && mode != -1,
            },
            PAGEOBJ_PATH => {
                let (mut fill, mut stroke) = (0, 0);
                // SAFETY: the path belongs to a page that is open. A segment that it does not have
                // gives null.
                if unsafe { (fns.FPDFPath_GetDrawMode)(raw, &mut fill, &mut stroke) } == 0 {
                    return None;
                }
                if fill == 0 && stroke == 0 {
                    return Some(None);
                }
                self.detail.paths += 1;
                // SAFETY: the path belongs to a page that is open. A segment that it does not have
                // gives null.
                let segments = unsafe { (fns.FPDFPath_CountSegments)(raw) };
                if segments < 0 {
                    return None;
                }
                // One simple frame does not make it a drawing.
                if self.detail.paths == 1 && segments <= 5 {
                    return Some(None);
                }
                segments > 5
            }
            PAGEOBJ_FORM => {
                let matrix = geom::multiply(&objects::matrix(fns, raw)?, &within.matrix);
                return Some(Some(Container { raw, is_form: true, matrix, depth: within.depth + 1, frame }));
            }
            PAGEOBJ_IMAGE => {
                let (dpi, full) = self.resolution(raw, &within.matrix, frame)?;
                self.detail.image_dpis.push(dpi);
                if let Some(scale) = full {
                    self.detail.full = Some((raw, scale));
                }
                return Some(None);
            }
            _ => {
                self.detail.has_unknown = true;
                false
            }
        };
        self.detail.is_only_images = false;
        self.target?;
        self.detail.has_vectors |= is_detail && frame.is_some();
        Some(None)
    }

    /// Active, not clipped or transparent, and on the page.
    fn is_visible(&self, raw: Raw, parent: &Matrix, frame: BBox) -> bool {
        let fns = self.page.fns();
        let is_plain = objects::is_active(self.page, raw)
            // SAFETY: the object belongs to a page that is open, and so do its clips. An index
            // that they do not have gives an error.
            && unsafe {
                let clip = (fns.FPDFPageObj_GetClipPath)(raw);
                (clip.is_null() || (fns.FPDFClipPath_CountPaths)(clip) <= 0)
                    && (fns.FPDFPageObj_HasTransparency)(raw) == 0
            };
        let bounds = is_plain.then(|| objects::object_bounds(fns, raw)).flatten();
        bounds.is_some_and(|b| {
            let b = geom::intersect(geom::turned(b, |p| geom::apply(p, parent)), frame);
            b[0] < b[2] && b[1] < b[3]
        })
    }

    /// The dots per inch of an image and, if it covers the page, the scale
    /// that all its pixels are enough for.
    fn resolution(&self, raw: Raw, parent: &Matrix, frame: Option<BBox>) -> Option<(f64, Option<f64>)> {
        let data: sys::ImageMetadata = images::metadata(self.page, raw).filter(|m| m.width > 0 && m.height > 0)?;
        let own = [data.horizontal_dpi, data.vertical_dpi].map(f64::from);
        let own = (*parent == IDENTITY && own.iter().all(|v| v.is_finite() && *v > 0.0)).then(|| own[0].max(own[1]));
        if let (Some(dpi), None) = (own, frame) {
            return Some((dpi, None));
        }
        let only = own.map(|dpi| (dpi, None));
        let Some(local) = objects::matrix(self.page.fns(), raw) else { return only };
        let matrix = geom::multiply(&local, parent);
        let [a, b, c, d, ..] = matrix;
        let (w, h) = (a.hypot(b), c.hypot(d));
        if ![w, h].iter().all(|v| v.is_finite() && *v > 1e-6) {
            return only;
        }
        let (width, height) = (f64::from(data.width), f64::from(data.height));
        let dpi = own.unwrap_or_else(|| (width * 72.0 / w).max(height * 72.0 / h));
        let is_upright = b.abs().max(c.abs()) <= 1e-6 || a.abs().max(d.abs()) <= 1e-6;
        let Some(frame) = frame.filter(|_| is_upright) else { return Some((dpi, None)) };
        let gap = objects::image_box(&matrix, &Frame { bbox: frame, rotation: 0 })
            .map(|b| b[0].max(b[1]).max(frame[2] - frame[0] - b[2]).max(frame[3] - frame[1] - b[3]));
        let full = gap.is_some_and(|gap| gap <= 1e-3).then(|| (width / w).min(height / h));
        Some((dpi, full.filter(|scale| *scale != 0.0)))
    }

    /// The image has no transparent pixel.
    fn is_opaque(&self, raw: Raw) -> bool {
        let fns = self.page.fns();
        let Some([a, b, c, d, ..]) = objects::matrix(fns, raw) else { return false };
        if (a.abs() + c.abs()).max(b.abs() + d.abs()) > MAX_EDGE {
            return false;
        }
        let document = self.page.document().raw();
        // SAFETY: the image belongs to the page, which is open.
        let bitmap = unsafe { (fns.FPDFImageObj_GetRenderedBitmap)(document, self.page.raw(), raw) };
        Pixels::take(self.page, bitmap)
            .is_some_and(|p| p.format == BGRA && p.data.chunks_exact(4).all(|pixel| pixel[3] == 255))
    }
}

impl Document {
    /// The picture of a page and its pixels per point.
    pub fn draw(&self, index: usize, options: Options) -> Result<(Rgb, f64)> {
        draw(&self.pdf.page(index)?, options)
    }

    /// The same as a viewer shows it.
    pub fn draw_with_forms(&self, index: usize, options: Options) -> Result<Rgb> {
        draw_with_forms(&self.pdf.page(index)?, options)
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::SQRT_2;

    use super::*;

    #[test]
    fn small_pages_are_drawn_larger() {
        let options = Options::default();
        assert_eq!(scales([612.0, 792.0], options), (200.0 / 72.0, None));
        let (regular, target) = scales([200.0, 300.0], options);
        assert_eq!(regular, 320.0 / 72.0);
        assert!(target.is_some_and(|t| (t * 300.0).ceil() <= 1600.0));
        assert_eq!(scales([200.0, 300.0], Options { upscale: false, ..options }), (200.0 / 72.0, None));
    }

    #[test]
    fn long_pages_keep_to_the_limit() {
        let scale = clamp(200.0 / 72.0, 2000.0 * SQRT_2, MAX_EDGE);
        assert!((2000.0 * SQRT_2 * scale).ceil() <= MAX_EDGE);
    }
}
