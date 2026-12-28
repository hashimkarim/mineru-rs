//! Pictures of Office files in formats that every reader knows: the port of
//! `image.py`.

use blocks::block::Picture;
use equations::picture::{Pictures, is_wmf, suffix};
use pictures::Pixels;
use pyext::log::Logger;

use crate::{Result, wrong};

const LOG: Logger = Logger("office");

/// What stands for a drawing (WMF, EMF) that cannot be drawn, and for a
/// picture that is not safe to be read. Pillow drew them.
const DRAWING: &[u8] = include_bytes!("placeholders/drawing.jpg");
const LIMIT: &[u8] = include_bytes!("placeholders/limit.jpg");

fn jpeg(data: impl Into<std::sync::Arc<[u8]>>) -> Picture {
    Picture { format: "jpeg".into(), data: data.into() }
}

pub fn limit_placeholder() -> Picture {
    jpeg(LIMIT)
}

pub fn drawing_placeholder() -> Picture {
    jpeg(DRAWING)
}

pub fn is_emf(data: &[u8]) -> bool {
    data.len() >= 44 && data.starts_with(&[1, 0, 0, 0]) && &data[40..44] == b" EMF"
}

/// Whether the data is a drawing (WMF or EMF).
pub fn is_drawing(data: &[u8]) -> bool {
    is_wmf(data) || is_emf(data)
}

fn plain_type(media_type: &str) -> String {
    pyext::strip(media_type.split(';').next().unwrap_or_default()).to_lowercase()
}

/// Whether a part is a drawing by its name or type.
pub fn is_drawing_part(name: &str, media_type: &str) -> bool {
    let types = ["image/x-wmf", "image/wmf", "image/x-emf", "image/emf", "application/x-msmetafile"];
    matches!(suffix(name).as_str(), ".wmf" | ".emf") || types.contains(&plain_type(media_type).as_str())
}

fn png(image: &imgops::Image<[u8; 4]>) -> Option<Picture> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.w as u32, image.h as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().ok()?.write_image_data(image.data.as_flattened()).ok()?;
    Some(Picture { format: "png".into(), data: out.into() })
}

/// The picture as JPEG, or as PNG if parts of it are transparent. `None` if it
/// cannot be read. Python stops at a few mistakes and at far too many pixels.
pub fn convert(data: &[u8], name: &str, media_type: &str, formulas: &mut Pictures) -> Result<Option<Picture>> {
    if formulas.formula(data, name, media_type).is_err() {
        return Ok(Some(limit_placeholder()));
    }
    convert_checked(data, name, media_type)
}

/// A drawing as SVG, as PNG if that would be too large, or what stands for one
/// that cannot be read.
fn drawing(data: &[u8]) -> Picture {
    let mut format = "svg+xml";
    let mut made = metafile::svg(data, None);
    if let Err(metafile::Error::Limit(why)) = made {
        LOG.warning(&format!("a drawing is kept as PNG: {why}"));
        format = "png";
        made = metafile::png(data, None);
    }
    match made {
        Ok(data) => Picture { format: format.into(), data: data.into() },
        Err(e) => {
            LOG.warning(&format!("a drawing cannot be shown: {e}"));
            drawing_placeholder()
        }
    }
}

/// The same for a picture that is known to be safe.
pub fn convert_checked(data: &[u8], name: &str, media_type: &str) -> Result<Option<Picture>> {
    if is_drawing(data) {
        return Ok(Some(drawing(data)));
    }
    if is_drawing_part(name, media_type) {
        return Ok(Some(drawing_placeholder()));
    }
    if plain_type(media_type) == "image/svg+xml" || suffix(name) == ".svg" || media::looks_like_svg(data) {
        return Ok(media::svg_to_png(data, None));
    }
    let pixels = match pictures::open(data) {
        Ok(picture) => picture.pixels,
        Err(e @ (pictures::Error::Unforeseen(_) | pictures::Error::TooLarge(_))) => return wrong(e.to_string()),
        Err(e) => {
            LOG.warning(&format!("a picture cannot be read: {e}"));
            return Ok(None);
        }
    };
    let clear = match &pixels {
        Pixels::Rgba(image) => return Ok(png(image)),
        Pixels::GrayAlpha(image) => {
            let data = image.data.iter().map(|&[v, a]| [v, v, v, a]).collect();
            Some(imgops::Image::from_vec(image.w, image.h, data))
        }
        Pixels::Indexed(..) => pictures::transparent(data, &pixels),
        _ => None,
    };
    Ok(match clear {
        Some(image) => png(&image),
        None => {
            let file = imgops::encode_jpeg(&pixels.to_rgb());
            Some(jpeg(match pictures::comment(data) {
                Some(comment) => imgops::with_comment(file, &comment),
                None => file,
            }))
        }
    })
}
