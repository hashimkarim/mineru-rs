//! Pictures inside documents: their formats, data URIs, and SVG as PNG.

use base64::Engine;
use base64::alphabet::STANDARD;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig};
use blocks::block::Picture;
use pictures::Pixels;
use png::ColorType;
use pyext::log::Logger;
use pyext::round0;

mod drawing;

pub use drawing::generated_png;

const LOG: Logger = Logger("media");

/// How large a picture may be, in bytes.
pub const MAX_BYTES: usize = 64 << 20;
const MAX_SIDE: f64 = 8192.0;
const MAX_PIXELS: f64 = 16_000_000.0;
/// Small drawings are made larger, or they would be blurred.
const MIN_LONG_SIDE: i64 = 512;

/// The usual extension for the last part of a MIME type.
pub fn extension(subtype: &str) -> String {
    let lower = subtype.to_lowercase();
    let name = lower.split('+').next().unwrap_or_default();
    if name == "jpeg" { "jpg".into() } else { name.into() }
}

fn read_svg(data: &[u8]) -> Option<xml::Element> {
    let document = xml::read(data, xml::Options::default()).ok()?;
    (!document.has_doctype && document.root.name.to_lowercase() == "svg").then_some(document.root)
}

/// Whether the data begins as its format demands.
pub fn is_valid(data: &[u8], extension: &str) -> bool {
    if data.is_empty() || data.len() > MAX_BYTES {
        return false;
    }
    match extension {
        "svg" => read_svg(data).is_some(),
        "jpg" => data.starts_with(b"\xff\xd8\xff"),
        "png" => data.starts_with(b"\x89PNG\r\n\x1a\n"),
        "gif" => data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a"),
        "webp" => data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP"),
        "bmp" => data.starts_with(b"BM"),
        "tiff" => data.starts_with(b"II*\0") || data.starts_with(b"MM\0*"),
        _ => false,
    }
}

/// The picture by what its data begins with.
pub fn recognize(data: &[u8]) -> Option<Picture> {
    let formats = [("jpg", "jpeg"), ("png", "png"), ("gif", "gif"), ("webp", "webp"), ("bmp", "bmp"), ("tiff", "tiff")];
    let (_, format) = formats.into_iter().find(|(extension, _)| is_valid(data, extension))?;
    Some(Picture { format: format.into(), data: data.into() })
}

/// The picture, if the data is of the kind that the last part of a MIME type
/// names.
pub fn named(format: &str, data: Vec<u8>) -> Option<Picture> {
    let extension = extension(format);
    let is_good = !format.is_empty()
        && !format.contains(';')
        && (extension != "svg" || format.to_lowercase() == "svg+xml")
        && is_valid(&data, &extension);
    is_good.then(|| Picture { format: format.into(), data: data.into() })
}

/// The picture in a data URI, if the URI is correct and the data is of the
/// kind that it names.
pub fn read_uri(uri: &str) -> Option<Picture> {
    let engine = GeneralPurpose::new(&STANDARD, GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true));
    let (format, code) = uri.strip_prefix("data:image/")?.split_once(";base64,")?;
    if code.len() > MAX_BYTES.div_ceil(3) * 4 {
        return None;
    }
    named(format, engine.decode(code).ok()?)
}

pub fn is_size_allowed((w, h): (usize, usize)) -> bool {
    w.min(h) > 0 && w.max(h) as f64 <= MAX_SIDE && (w * h) as f64 <= MAX_PIXELS
}

/// Any picture as a PNG file.
pub fn to_png(data: &[u8]) -> Result<Vec<u8>, String> {
    let picture = pictures::open(data).map_err(|error| error.to_string())?;
    let (w, h) = picture.size();
    if !is_size_allowed((w, h)) {
        return Err(format!("Decoded raster image exceeds limits: {w}x{h}"));
    }
    encode_png(&picture)
}

/// A picture as a PNG file.
pub fn encode_png(picture: &pictures::Picture) -> Result<Vec<u8>, String> {
    let (w, h) = picture.size();
    match &picture.pixels {
        Pixels::Rgba(image) => write_png(w, h, ColorType::Rgba, image.data.as_flattened()),
        Pixels::Gray(image) => write_png(w, h, ColorType::Grayscale, &image.data),
        Pixels::GrayAlpha(image) => write_png(w, h, ColorType::GrayscaleAlpha, image.data.as_flattened()),
        pixels => write_png(w, h, ColorType::Rgb, pixels.to_rgb().data.as_flattened()),
    }
}

fn write_png(w: usize, h: usize, colors: ColorType, data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(colors);
    let written = encoder.write_header().and_then(|mut writer| writer.write_image_data(data));
    written.map_err(|error| error.to_string())?;
    Ok(out)
}

pub fn looks_like_svg(data: &[u8]) -> bool {
    let head = data[..data.len().min(4096)].trim_ascii_start();
    let has_svg = || head.windows(4).any(|part| part == b"<svg");
    head.starts_with(b"<svg") || head.starts_with(b"<?xml") && has_svg()
}

/// A length in pixels, unless it depends on something else.
fn pixels(length: Option<&str>) -> Option<f64> {
    let found = pyext::re!(r"(?i)^([0-9]*\.?[0-9]+)\s*(px|pt|pc|mm|cm|in|q|%)?$").captures(pyext::strip(length?))?;
    let factor = match found.get(2).map_or("", |unit| unit.as_str()).to_ascii_lowercase().as_str() {
        "" | "px" => 1.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "mm" => 96.0 / 25.4,
        "cm" => 96.0 / 2.54,
        "in" => 96.0,
        "q" => 96.0 / 101.6,
        _ => return None,
    };
    Some(pyext::parse_float(&found[1])? * factor)
}

fn own_size(root: &xml::Element) -> Option<(i64, i64)> {
    let whole = |width: f64, height: f64| {
        (width > 0.0 && height > 0.0).then(|| ((round0(width) as i64).max(1), (round0(height) as i64).max(1)))
    };
    let sides = (pixels(root.attr("width")), pixels(root.attr("height")));
    if let (Some(width), Some(height)) = sides
        && let Some(size) = whole(width, height)
    {
        return Some(size);
    }
    let view = root.attr("viewBox")?.replace(',', " ");
    let parts: Vec<&str> = pyext::split_ws(&view).collect();
    let [_, _, width, height] = parts[..] else { return None };
    whole(pyext::parse_float(width)?, pyext::parse_float(height)?)
}

fn within_limits(width: i64, height: i64) -> (i64, i64) {
    let (w, h) = (width as f64, height as f64);
    let scale = (MAX_SIDE / w).min(MAX_SIDE / h).min((MAX_PIXELS / (w * h)).sqrt());
    if scale >= 1.0 {
        return (width, height);
    }
    ((round0(w * scale) as i64).max(1), (round0(h * scale) as i64).max(1))
}

/// Draws an SVG file without the text that needs fonts. `None` if that is not
/// possible or shows nothing.
pub fn svg_to_png(data: &[u8], size: Option<(i64, i64)>) -> Option<Picture> {
    if data.len() > MAX_BYTES {
        return None;
    }
    let Some(root) = read_svg(data) else {
        LOG.warning("an SVG picture cannot be read safely");
        return None;
    };
    let size = match (size.filter(|(width, height)| *width > 0 && *height > 0), own_size(&root)) {
        (Some((width, height)), _) => Some(within_limits(width, height)),
        (None, Some((width, height))) => {
            let long = width.max(height);
            let larger = |side: i64| (round0((side * MIN_LONG_SIDE) as f64 / long as f64) as i64).max(1);
            let (width, height) = if long < MIN_LONG_SIDE { (larger(width), larger(height)) } else { (width, height) };
            Some(within_limits(width, height))
        }
        (None, None) => None,
    };
    match draw(&xml::text(data).ok()?, size) {
        Ok(png) => png.map(|png| Picture { format: "png".into(), data: png.into() }),
        Err(e) => {
            LOG.warning(&format!("an SVG picture cannot be drawn: {e}"));
            None
        }
    }
}

/// Draws an SVG document without text on white, as PNG. `None` if nothing can be
/// seen.
pub fn draw_page(text: &str) -> Result<Option<Vec<u8>>, String> {
    let pixels = paint(text, None, true)?;
    let is_blank = pixels.pixels().iter().all(|pixel| [pixel.red(), pixel.green(), pixel.blue()] == [255; 3]);
    if is_blank { Ok(None) } else { pixels.encode_png().map(Some).map_err(|e| e.to_string()) }
}

fn draw(text: &str, size: Option<(i64, i64)>) -> Result<Option<Vec<u8>>, String> {
    let pixels = paint(text, size, false)?;
    if pixels.pixels().iter().all(|pixel| pixel.alpha() == 0) {
        return Ok(None);
    }
    pixels.encode_png().map(Some).map_err(|e| e.to_string())
}

fn paint(text: &str, size: Option<(i64, i64)>, is_white: bool) -> Result<resvg::tiny_skia::Pixmap, String> {
    use resvg::tiny_skia::{IntSize, Pixmap, Transform};
    use resvg::usvg::{ImageHrefResolver, Options, Size, Tree};
    let size = size.and_then(|(width, height)| IntSize::from_wh(width as u32, height as u32));
    let options = Options {
        // As `resvg_py` sets it: lengths in points and the like count nothing.
        dpi: 0.0,
        font_size: 16.0,
        languages: Vec::new(),
        default_size: size.map_or(Size::from_wh(100.0, 100.0).expect("a size"), |size| size.to_size()),
        // Files on this computer stay out of documents.
        image_href_resolver: ImageHrefResolver {
            resolve_data: ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _| None),
        },
        style_sheet: Some(String::new()),
        ..Options::default()
    };
    let tree = Tree::from_str(text.trim(), &options).map_err(|e| e.to_string())?;
    let own = tree.size().to_int_size();
    let target = size.map_or(own, |size| own.scale_to(size));
    let mut pixels = Pixmap::new(target.width(), target.height()).ok_or("the picture is too large")?;
    if is_white {
        pixels.fill(resvg::tiny_skia::Color::WHITE);
    }
    let (from, to) = (own.to_size(), target.to_size());
    let transform = Transform::from_scale(to.width() / from.width(), to.height() / from.height());
    resvg::render(&tree, transform, &mut pixels.as_mut());
    Ok(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_uris_are_checked() {
        assert_eq!(read_uri("data:image/PNG;base64,iVBORw0KGgo=").unwrap().format, "PNG");
        assert!(read_uri("data:image/gif;base64,iVBORw0KGgo=").is_none());
        assert!(read_uri("data:image/png;base64,iVBORw0KGgo").is_none());
    }

    #[test]
    fn drawings_get_a_size() {
        let svg = |inner: &str| format!("<svg xmlns='http://www.w3.org/2000/svg' {inner}</svg>");
        let png = svg_to_png(svg("width='10' height='5'><rect width='9' height='4'/>").as_bytes(), None).unwrap();
        assert_eq!(png.data[16..24], [0, 0, 2, 0, 0, 0, 1, 0]);
        assert!(svg_to_png(svg("width='10' height='5'>").as_bytes(), None).is_none());
        assert!(svg_to_png(b"<!DOCTYPE svg><svg/>", None).is_none());
    }
}
