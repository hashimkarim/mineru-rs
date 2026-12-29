//! Image files decoded to the pixels Pillow 13 gives, in Pillow's own colour
//! modes: the mode decides how a picture is enlarged.
//!
//! `parity/stage.sh images` compares every format with Pillow.

mod avif;
mod bmp;
mod bytes;
mod comment;
mod fax_lines;
mod gif;
mod icc;
mod ico;
mod jpeg;
mod jpeg2000;
mod kind;
mod png;
mod psd;
mod resize;
mod tiff;
mod transparent;
mod turn;
mod webp;

use std::fmt;

use imgops::{Gray, Image, Rgb};

pub use comment::comment;
pub use icc::{Profile, profile};
pub use jpeg::open_reduced as open_reduced_jpeg;
pub use kind::{IMAGE_EXTENSIONS, Kind, kind};
pub use resize::{divide_alpha, multiply_alpha};
pub use tiff::orientation as tiff_orientation;
pub use transparent::transparent;
pub use turn::{exif, exif_orientation};

/// Why a file gives no picture.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// Pillow's `UnidentifiedImageError`: the file is no image it can read.
    Unknown,
    /// The file is an image, but its pixels cannot be read.
    Broken(String),
    /// It is a mistake that Pillow does not expect in a file (`ValueError`).
    Unforeseen(String),
    /// It has more pixels than Pillow reads, or than there is memory for.
    TooLarge(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Unknown => f.write_str("cannot identify image file"),
            Error::Broken(why) | Error::Unforeseen(why) | Error::TooLarge(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn broken<T>(why: impl Into<String>) -> Result<T> {
    Err(Error::Broken(why.into()))
}

/// Where Pillow stops: twice its `MAX_IMAGE_PIXELS`.
pub(crate) const MOST_PIXELS: usize = 2 * 89_478_485;

/// Refuses a picture that is too large, before anything is made for its pixels:
/// from the size where Pillow stops, or when there is no memory for it.
pub(crate) fn check_size(w: usize, h: usize) -> Result<()> {
    /// More than any mode here needs, with what decoders keep.
    const PIXEL: usize = 8;
    let pixels = w.saturating_mul(h);
    if pixels > MOST_PIXELS {
        return Err(Error::TooLarge(format!(
            "Image size ({pixels} pixels) exceeds limit of {MOST_PIXELS} pixels, could be decompression bomb DOS attack."
        )));
    }
    cores::memory::check(pixels * PIXEL).map_err(Error::TooLarge)
}

/// Pixels in one of Pillow's modes, named in brackets.
#[derive(Debug, Clone, PartialEq)]
pub enum Pixels {
    /// Black or white, as 0 or 255 (`1`).
    Bits(Gray),
    /// `L`
    Gray(Gray),
    /// `LA`
    GrayAlpha(Image<[u8; 2]>),
    /// Numbers of colours in a table (`P`).
    Indexed(Gray, Vec<[u8; 3]>),
    /// `RGB`
    Rgb(Rgb),
    /// `RGBA`
    Rgba(Image<[u8; 4]>),
    /// `CMYK`, 255 for full ink.
    Cmyk(Image<[u8; 4]>),
    /// `YCbCr`
    YCbCr(Rgb),
    /// `LAB`, with 128 for no colour.
    Lab(Rgb),
    /// `I;16`, or `I;16B` where the file has the higher byte first, see
    /// [`mode_of`].
    Gray16(Image<u16>),
    /// `I`
    Int(Image<i32>),
    /// `F`
    Float(Image<f32>),
}

/// A decoded image file: its first frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub pixels: Pixels,
    /// How many frames or pages the file has.
    pub frames: usize,
}

impl Picture {
    pub fn size(&self) -> (usize, usize) {
        self.pixels.size()
    }
}

pub(crate) fn map<A: Copy, B>(image: &Image<A>, f: impl Fn(A) -> B) -> Image<B> {
    Image { w: image.w, h: image.h, data: image.data.iter().map(|&p| f(p)).collect() }
}

/// `image.mode` of a file's picture, which for 16 bits tells the order of the
/// bytes in a TIFF.
pub fn mode_of(data: &[u8], pixels: &Pixels) -> &'static str {
    match pixels {
        Pixels::Gray16(_) if data.starts_with(b"MM") => "I;16B",
        pixels => pixels.mode(),
    }
}

/// Pillow's `MULDIV255`: `a * b / 255`, rounded.
pub(crate) fn muldiv255(a: u8, b: u8) -> u8 {
    let t = u32::from(a) * u32::from(b) + 128;
    (((t >> 8) + t) >> 8) as u8
}

impl Pixels {
    pub fn size(&self) -> (usize, usize) {
        match self {
            Pixels::Bits(i) | Pixels::Gray(i) | Pixels::Indexed(i, _) => (i.w, i.h),
            Pixels::GrayAlpha(i) => (i.w, i.h),
            Pixels::Rgb(i) | Pixels::YCbCr(i) | Pixels::Lab(i) => (i.w, i.h),
            Pixels::Rgba(i) | Pixels::Cmyk(i) => (i.w, i.h),
            Pixels::Gray16(i) => (i.w, i.h),
            Pixels::Int(i) => (i.w, i.h),
            Pixels::Float(i) => (i.w, i.h),
        }
    }

    /// `image.convert("RGB")`
    pub fn to_rgb(&self) -> Rgb {
        match self {
            Pixels::Bits(i) | Pixels::Gray(i) => map(i, |v| [v; 3]),
            Pixels::GrayAlpha(i) => map(i, |[v, _]| [v; 3]),
            Pixels::Indexed(i, table) => map(i, |v| table.get(usize::from(v)).copied().unwrap_or([0; 3])),
            Pixels::Rgb(i) => i.clone(),
            Pixels::Rgba(i) => map(i, |[r, g, b, _]| [r, g, b]),
            Pixels::Cmyk(i) => map(i, |[c, m, y, k]| {
                let white = 255 - k;
                [c, m, y].map(|ink| white - muldiv255(ink, white))
            }),
            Pixels::YCbCr(i) => map(i, ycbcr_to_rgb),
            Pixels::Lab(i) => lab_to_rgb(i),
            Pixels::Gray16(i) => map(i, |v| [v.min(255) as u8; 3]),
            Pixels::Int(i) => map(i, |v| [v.clamp(0, 255) as u8; 3]),
            Pixels::Float(i) => map(i, |v| [v as u8; 3]),
        }
    }

    /// `image.mode`
    pub fn mode(&self) -> &'static str {
        match self {
            Pixels::Bits(_) => "1",
            Pixels::Gray(_) => "L",
            Pixels::GrayAlpha(_) => "LA",
            Pixels::Indexed(..) => "P",
            Pixels::Rgb(_) => "RGB",
            Pixels::Rgba(_) => "RGBA",
            Pixels::Cmyk(_) => "CMYK",
            Pixels::YCbCr(_) => "YCbCr",
            Pixels::Lab(_) => "LAB",
            Pixels::Gray16(_) => "I;16",
            Pixels::Int(_) => "I",
            Pixels::Float(_) => "F",
        }
    }

    /// `image.resize((w, h), Image.LANCZOS)`
    pub fn resize(&self, w: usize, h: usize) -> Pixels {
        resize::resize(self, w, h)
    }
}

/// Through Little CMS and its own profiles, as Pillow does it.
fn lab_to_rgb(image: &Rgb) -> Rgb {
    use lcms2::{Intent, PixelFormat, Profile, Transform};
    let mut out = Rgb::new(image.w, image.h, [0; 3]);
    // Only a lack of memory makes these fail.
    let d50 = lcms2::CIExyY { x: 0.9642 / (0.9642 + 1.0 + 0.8249), y: 1.0 / (0.9642 + 1.0 + 0.8249), Y: 1.0 };
    let lab = Profile::new_lab2_context(lcms2::GlobalContext::new(), &d50);
    if let Ok(lab) = lab
        && let Ok(transform) =
            Transform::new(&lab, PixelFormat::LabV2_8, &Profile::new_srgb(), PixelFormat::RGB_8, Intent::Perceptual)
    {
        transform.transform_pixels(&image.data, &mut out.data);
    }
    out
}

/// Pillow's own conversion, with tables in 1/64 steps.
fn ycbcr_to_rgb([y, cb, cr]: [u8; 3]) -> [u8; 3] {
    let part = |factor: f64, v: u8| (factor * (f64::from(v) - 128.0) * 64.0 + 0.5) as i32;
    let y = i32::from(y);
    let clip = |v: i32| v.clamp(0, 255) as u8;
    [
        clip(y + (part(1.402, cr) >> 6)),
        clip(y + ((part(-0.34414, cb) + part(-0.71414, cr)) >> 6)),
        clip(y + (part(1.772, cb) >> 6)),
    ]
}

/// `PIL.Image.open`, with the pixels loaded. Pillow tries the formats it knows
/// until one accepts the file, whatever the file is called.
pub fn open(data: &[u8]) -> Result<Picture> {
    let starts = |s: &[u8]| data.starts_with(s);
    let is_tiff = [b"II*\0", b"MM\0*", b"II+\0", b"MM\0+", b"MM*\0", b"II\0*"].iter().any(|s| starts(*s));
    if starts(b"BM") {
        bmp::open(data)
    } else if starts(b"GIF87a") || starts(b"GIF89a") {
        gif::open(data)
    } else if starts(b"\xff\xd8\xff") {
        jpeg::open(data)
    } else if starts(b"\x89PNG\r\n\x1a\n") {
        png::open(data)
    } else if starts(b"\xff\x4f\xff\x51") || starts(b"\0\0\0\x0cjP  \r\n\x87\n") {
        jpeg2000::open(data)
    } else if starts(b"\0\0\x01\0") {
        ico::open(data)
    } else if starts(b"8BPS") {
        psd::open(data)
    } else if starts(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
        webp::open(data)
    } else if is_tiff {
        tiff::open(data)
    } else if is_avif(data) {
        avif::open(data)
    } else {
        Err(Error::Unknown)
    }
}

/// The colour in the table of a GIF file that is transparent.
pub fn transparent_color(data: &[u8], pixels: &Pixels) -> Option<[u8; 3]> {
    match (format(data)?, pixels) {
        ("GIF", Pixels::Indexed(_, table)) => table.get(usize::from(gif::transparent(data)?)).copied(),
        _ => None,
    }
}

/// Files with a general brand are only tried.
fn is_avif(data: &[u8]) -> bool {
    data.get(4..8) == Some(b"ftyp")
        && [b"avif", b"avis", b"mif1", b"msf1"].iter().any(|brand| data.get(8..12) == Some(&brand[..]))
}

/// The name Pillow has for the format of a file (`Image.format`), as far as
/// its first bytes tell.
pub fn format(data: &[u8]) -> Option<&'static str> {
    let starts = |s: &[u8]| data.starts_with(s);
    let is_tiff = [b"II*\0", b"MM\0*", b"II+\0", b"MM\0+", b"MM*\0", b"II\0*"].iter().any(|s| starts(*s));
    Some(if starts(b"BM") {
        "BMP"
    } else if starts(b"GIF87a") || starts(b"GIF89a") {
        "GIF"
    } else if starts(b"\xff\xd8\xff") {
        if jpeg::open(data).is_ok_and(|p| p.frames > 1) { "MPO" } else { "JPEG" }
    } else if starts(b"\x89PNG\r\n\x1a\n") {
        "PNG"
    } else if starts(b"\xff\x4f\xff\x51") || starts(b"\0\0\0\x0cjP  \r\n\x87\n") {
        "JPEG2000"
    } else if starts(b"\0\0\x01\0") {
        "ICO"
    } else if starts(b"8BPS") {
        "PSD"
    } else if starts(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
        "WEBP"
    } else if is_tiff {
        "TIFF"
    } else if is_avif(data) && avif::orientation(data).is_some() {
        "AVIF"
    } else if starts(b"\xd7\xcd\xc6\x9a\0\0") {
        "WMF"
    } else if starts(b"\x01\0\0\0") && data.get(40..44) == Some(b" EMF") {
        "EMF"
    } else {
        return None;
    })
}
