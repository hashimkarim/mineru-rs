//! Pictures as PDF files.

use std::borrow::Cow;
use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use imgops::Rgb;
use pdfobj::build::{Builder, dict, name, numbers};
use pdfobj::{Object, Stream};
use pictures::{Picture, Pixels, Profile};

use crate::plan::{Encoding, MOST_IN_MEMORY, Note, Options, Plan, Protected, Source, plan, sha256};
use crate::{Error, Result, invalid, limit, png_rows};

/// Pages with this entry are panels of a leaflet, which are not divided again.
pub const FOLD: &str = "DocVortexFoldPanel";

/// The usual way to treat colours that cannot be printed.
pub(crate) const PERCEPTUAL: &str = "Perceptual";

/// A page that is one picture.
pub struct PageImage {
    pub pixels: [usize; 2],
    pub points: [f64; 2],
    pub encoding: Encoding,
    pub data: Vec<u8>,
}

/// The pages that a picture was divided into.
pub struct Pages {
    pub images: Vec<PageImage>,
    pub profile: Option<Vec<u8>>,
    /// How colours outside of the printable ones are treated.
    pub intent: String,
    pub are_folds: bool,
}

pub fn deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    // writing to memory does not fail
    let _ = encoder.write_all(data);
    encoder.finish().unwrap_or_default()
}

fn stream(entries: Vec<(&str, Object)>, raw: Vec<u8>) -> Object {
    Object::Stream(Stream { dict: dict(entries), raw })
}

impl Pages {
    pub fn write(&self, to: &mut Builder) {
        let profile = self.profile.as_ref().map(|profile| {
            let entries =
                vec![("N", Object::Int(3)), ("Alternate", name("DeviceRGB")), ("Filter", name("FlateDecode"))];
            let id = to.add(stream(entries, deflate(profile)));
            Object::Array(vec![name("ICCBased"), Object::Ref(id)])
        });
        for image in &self.images {
            let filter = if image.encoding == Encoding::Jpeg { "DCTDecode" } else { "FlateDecode" };
            let mut entries = vec![
                ("Type", name("XObject")),
                ("Subtype", name("Image")),
                ("Filter", name(filter)),
                ("Width", Object::Int(image.pixels[0] as i64)),
                ("Height", Object::Int(image.pixels[1] as i64)),
                ("ColorSpace", profile.clone().unwrap_or_else(|| name("DeviceRGB"))),
                ("BitsPerComponent", Object::Int(8)),
            ];
            if profile.is_some() {
                entries.push(("Intent", name(&self.intent)));
            }
            let id = to.add(stream(entries, image.data.clone()));
            let [w, h] = image.points;
            let content = format!("q\n{w:.10} 0 0 {h:.10} 0 0 cm\n/Image0 Do\nQ\n");
            let content = to.add(stream(Vec::new(), content.into_bytes()));
            let objects = Object::Dict(dict(vec![("Image0", Object::Ref(id))]));
            let mut page = dict(vec![
                ("MediaBox", numbers(&[0.0, 0.0, w, h])),
                ("Resources", Object::Dict(dict(vec![("XObject", objects)]))),
                ("Contents", Object::Ref(content)),
            ]);
            if self.are_folds {
                page.set(FOLD.as_bytes(), Object::Int(1));
            }
            to.add_page(page);
        }
    }

    pub fn to_pdf(&self) -> Vec<u8> {
        let mut out = Builder::new();
        out.set_info("Producer", Object::Str(b"DocVortex image pagination".to_vec()));
        self.write(&mut out);
        out.finish()
    }
}

/// The size of a page for a picture with `dpi` pixels per inch.
fn points([w, h]: [usize; 2], dpi: f64) -> [f64; 2] {
    [w, h].map(|side| side as f64 * 72.0 / dpi)
}

pub fn compressed(rgb: &[u8], pixels: [usize; 2], points: [f64; 2]) -> PageImage {
    PageImage { pixels, points, encoding: Encoding::Flate, data: deflate(rgb) }
}

impl Plan {
    /// The pictures of the pages, without the file if that can stay as it is.
    fn cut(&self, rgb: &[u8]) -> Vec<PageImage> {
        let row = self.width * 3;
        let cut = |at: usize| {
            let (start, end) = (self.cuts[at], self.cuts[at + 1]);
            let (part, size) = if self.has_folds {
                let panel = rgb.chunks(row).flat_map(|row| &row[3 * start..3 * end]).copied().collect();
                (Cow::Owned(panel), [end - start, self.height])
            } else {
                (Cow::Borrowed(&rgb[start * row..end * row]), [self.width, end - start])
            };
            Ok(compressed(&part, size, points(size, self.options.dpi)))
        };
        let pages: std::result::Result<_, std::convert::Infallible> =
            cores::each(self.page_count(), 1, |_| Ok(()), |(), at| cut(at));
        pages.unwrap_or_else(|never| match never {})
    }
}

/// A picture as a PDF file.
pub struct Prepared {
    pub pages: Pages,
    /// `None` for the first of several pictures in a file, and if none was
    /// asked for.
    pub plan: Option<Plan>,
}

/// Whether the first frame of a JPEG file is a plain one, not progressive.
fn is_baseline(data: &[u8]) -> bool {
    let mut at = 2;
    while let Some(&[0xff, marker, a, b]) = data.get(at..at + 4) {
        match marker {
            0xff => {
                at += 1;
                continue;
            }
            0xc0 => return true,
            0xc4 | 0xdb | 0xdd | 0xfe | 0xe0..=0xef => {}
            _ => return false,
        }
        let len = usize::from(u16::from_be_bytes([a, b]));
        if len < 2 {
            return false;
        }
        at += 2 + len;
    }
    false
}

/// Width and height as the file has them.
fn jpeg_size(data: &[u8]) -> Option<[usize; 2]> {
    let mut at = 2;
    loop {
        let &[0xff, marker, a, b] = data.get(at..at + 4)? else { return None };
        if marker == 0xff {
            at += 1;
            continue;
        }
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            let &[_, h0, h1, w0, w1] = data.get(at + 4..at + 9)? else { return None };
            return Some([[w0, w1], [h0, h1]].map(|side| usize::from(u16::from_be_bytes(side))));
        }
        at += 2 + usize::from(u16::from_be_bytes([a, b]));
    }
}

fn check(pixels: usize, options: &Options) -> Result<()> {
    if pixels > options.max_source_pixels {
        return limit("Decoded source exceeds max_source_pixels");
    }
    if pixels > MOST_IN_MEMORY {
        return limit("Non-streaming source exceeds in-memory pixel budget");
    }
    Ok(())
}

/// By how much each side of a very large JPEG file is divided.
fn divisor(data: &[u8], options: &Options) -> Result<u32> {
    let Some([w, h]) = jpeg_size(data).filter(|_| data.starts_with(b"\xff\xd8\xff")) else { return Ok(1) };
    let fits = |by: &u32| {
        let by = *by as usize;
        w.min(h) >= by && w.div_ceil(by) * h.div_ceil(by) <= MOST_IN_MEMORY
    };
    let is_large = (MOST_IN_MEMORY + 1..=options.max_source_pixels).contains(&(w * h));
    if is_large
        && !options.is_lossless
        && is_baseline(data)
        && let Some(by) = [2, 4, 8].into_iter().find(fits)
    {
        return Ok(by);
    }
    check(w * h, options)?;
    Ok(1)
}

fn decode(data: &[u8], divisor: u32) -> Result<Picture> {
    let picture = if divisor == 1 { pictures::open(data) } else { pictures::open_reduced_jpeg(data, divisor) };
    picture.map_err(|e| match e {
        pictures::Error::TooLarge(why) => Error::Limit(why),
        pictures::Error::Unknown => Error::Invalid("Cannot identify image input".into()),
        pictures::Error::Broken(why) | pictures::Error::Unforeseen(why) => Error::Invalid(why),
    })
}

/// On white paper.
fn flatten([r, g, b, a]: [u8; 4]) -> [u8; 3] {
    let a = u32::from(a);
    [r, g, b].map(|c| ((u32::from(c) * a + 255 * (255 - a) + 127) / 255) as u8)
}

fn on_white(data: &[u8], pixels: Pixels) -> Rgb {
    let flat = |image: &imgops::Image<[u8; 4]>| Rgb {
        w: image.w,
        h: image.h,
        data: image.data.iter().map(|p| flatten(*p)).collect(),
    };
    match pixels {
        Pixels::Rgba(image) => flat(&image),
        Pixels::GrayAlpha(image) => {
            let data = image.data.iter().map(|[v, a]| flatten([*v, *v, *v, *a])).collect();
            Rgb { w: image.w, h: image.h, data }
        }
        Pixels::Rgb(image) if pictures::transparent(data, &Pixels::Rgb(Rgb::new(0, 0, [0; 3]))).is_none() => image,
        pixels => pictures::transparent(data, &pixels).map_or_else(|| pixels.to_rgb(), |image| flat(&image)),
    }
}

/// The profile, if it is one for RGB.
pub(crate) fn rgb_profile(profile: Vec<u8>) -> Result<Option<Vec<u8>>> {
    if profile.is_empty() {
        return Ok(None);
    }
    let is_good = (128..=4 << 20).contains(&profile.len())
        && u32::from_be_bytes([profile[0], profile[1], profile[2], profile[3]]) as usize == profile.len()
        && &profile[16..20] == b"RGB "
        && &profile[36..40] == b"acsp";
    if is_good { Ok(Some(profile)) } else { invalid("Unsupported or malformed RGB ICC profile") }
}

/// Makes a PDF file of a picture, with several pages if it is long. Files
/// with several pictures give their first one.
pub fn prepare_image(data: &[u8], options: &Options) -> Result<Prepared> {
    prepare(data, options, Protected::default(), PERCEPTUAL, true)
}

pub(crate) fn prepare(
    data: &[u8],
    options: &Options,
    protected: Protected,
    intent: &str,
    can_have_folds: bool,
) -> Result<Prepared> {
    if data.is_empty() {
        return invalid("Expected non-empty image bytes");
    }
    let is_free = protected.always.is_empty() && protected.first.is_empty();
    if let Some(pixels) = png_rows::pixel_count(data) {
        if pixels > options.max_source_pixels {
            return limit("Decoded source exceeds max_source_pixels");
        }
        if pixels > png_rows::MANY_PIXELS {
            if is_free {
                let file = png_rows::File::read(data)?;
                if file.can_stream() {
                    return png_rows::prepare(file, options, intent);
                }
            }
            check(pixels, options)?;
        }
    }
    let divisor = if is_free { divisor(data, options)? } else { 1 };
    let picture = decode(data, divisor)?;
    let (w, h) = picture.size();
    check(w * h, options)?;
    if picture.frames != 1 {
        return Ok(as_jpeg(data, &picture));
    }
    let mode = pictures::mode_of(data, &picture.pixels);
    let from_tiff = pictures::tiff_orientation(data);
    let turn = pictures::exif_orientation(data).unwrap_or(1);
    let mut original_size = if divisor == 1 { [w, h] } else { jpeg_size(data).unwrap_or([w, h]) };
    let mut pixels = picture.pixels;
    if (2..=8).contains(&turn) {
        pixels = pixels.turned(turn);
        if turn >= 5 {
            original_size.reverse();
        }
    }
    if divisor == 1 {
        original_size = pixels.size().into();
    }
    let profile = match pictures::profile(data) {
        Profile::Icc(profile) if ["RGB", "RGBA", "P", "PA"].contains(&mode) => rgb_profile(profile)?,
        _ => None,
    };
    let is_plain_jpeg = divisor == 1
        && !options.is_lossless
        && pictures::format(data) == Some("JPEG")
        && mode == "RGB"
        && turn == 1
        && (profile.is_some() || pictures::profile(data) == Profile::None)
        && is_baseline(data);
    let algorithm = if is_free { "image-pagination-v9" } else { "pdf-pagination-v2" };
    let source = Upright {
        image: on_white(data, pixels),
        original_size,
        sha256: sha256(data),
        mode,
        orientation: from_tiff.unwrap_or(turn),
        profile,
        jpeg: is_plain_jpeg.then_some(data),
        can_have_folds,
    };
    let mut out = divide(source, options, protected, algorithm)?;
    if let Some(plan) = out.plan.as_mut().filter(|_| divisor != 1) {
        let text = format!("超大 JPEG 按 1/{divisor} 解码，分页坐标使用解码后的像素");
        plan.notes.push(Note::new("jpeg_draft", text, None));
    }
    out.set_intent(intent);
    Ok(out)
}

/// A picture as it is seen, on white paper.
pub(crate) struct Upright<'a> {
    pub image: Rgb,
    /// Its size before it was made smaller.
    pub original_size: [usize; 2],
    /// That of its file.
    pub sha256: String,
    pub mode: &'static str,
    pub orientation: u8,
    pub profile: Option<Vec<u8>>,
    /// Its file if a PDF can hold it as it is.
    pub jpeg: Option<&'a [u8]>,
    pub can_have_folds: bool,
}

pub(crate) fn divide(
    source: Upright,
    options: &Options,
    protected: Protected,
    algorithm: &'static str,
) -> Result<Prepared> {
    let Upright { image, original_size, sha256, mode, orientation, profile, jpeg, can_have_folds } = source;
    let rgb = image.data.as_flattened();
    let size = [image.w, image.h];
    let source = Source {
        rgb,
        size,
        original_size,
        sha256,
        mode,
        orientation,
        profile: profile.as_deref(),
        is_plain_jpeg: jpeg.is_some(),
        can_have_folds,
    };
    let plan = plan(source, options, protected, algorithm)?;
    let images = match jpeg.filter(|_| plan.encoding == Encoding::Jpeg) {
        Some(data) => {
            let points = points(size, options.dpi);
            vec![PageImage { pixels: size, points, encoding: Encoding::Jpeg, data: data.to_vec() }]
        }
        None => plan.cut(rgb),
    };
    let are_folds = plan.has_folds;
    Ok(Prepared { pages: Pages { images, profile, intent: PERCEPTUAL.into(), are_folds }, plan: Some(plan) })
}

impl Prepared {
    pub(crate) fn set_intent(&mut self, intent: &str) {
        self.pages.intent = intent.into();
        if let Some(plan) = &mut self.plan {
            note_intent(plan, intent);
        }
    }
}

pub(crate) fn note_intent(plan: &mut Plan, intent: &str) {
    if plan.profile_sha256.is_some() && intent != PERCEPTUAL {
        plan.notes.push(Note::new("pdf_image_rendering_intent", format!("/{intent}"), None));
    }
}

/// A picture as one page, however long it is.
pub fn single_page(data: &[u8]) -> Result<Prepared> {
    // Without a plan nothing has limits of its own.
    let picture = decode(data, 1).map_err(|e| Error::Invalid(e.to_string()))?;
    Ok(as_jpeg(data, &picture))
}

/// As Pillow writes PDF files.
fn as_jpeg(data: &[u8], picture: &Picture) -> Prepared {
    const DPI: f64 = 200.0;
    let turn = pictures::exif_orientation(data).unwrap_or(1);
    let image = if (2..=8).contains(&turn) { picture.pixels.turned(turn).to_rgb() } else { picture.pixels.to_rgb() };
    let size = [image.w, image.h];
    let data = imgops::encode_full_jpeg(&image, 95);
    let page = PageImage { pixels: size, points: points(size, DPI), encoding: Encoding::Jpeg, data };
    let pages = Pages { images: vec![page], profile: None, intent: PERCEPTUAL.into(), are_folds: false };
    Prepared { pages, plan: None }
}
