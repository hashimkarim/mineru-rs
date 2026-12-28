//! Pictures of blocks and of HTML, ready to be put into Word and PDF files:
//! the port of `docx/assets.py` and `pdf/assets.py`.

use std::sync::Arc;

use blocks::block::{Image, Picture};
use pyext::url::Url;

use crate::files::Files;

/// Why something cannot be written.
pub enum Error {
    /// Something else may stand for it.
    Refused(String),
    /// Python stops here.
    Broken(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub struct Prepared {
    pub data: Arc<[u8]>,
    pub width: u32,
    pub height: u32,
    /// What `data` shows in programs that cannot show this.
    pub drawing: Option<Arc<[u8]>>,
}

fn refused<T>(why: &str) -> Result<T> {
    Err(Error::Refused(why.into()))
}

/// The picture of a block.
pub fn of_block(image: &Image, files: Option<&Files>) -> Result<Prepared> {
    match (&image.path, &image.inline) {
        (Some(path), _) => file(path, files),
        (_, Some(picture)) => prepare(&picture.data, Some(&picture.format)),
        _ => refused("the block has no picture"),
    }
}

/// The picture at an address in HTML.
pub fn at(address: &str, files: Option<&Files>) -> Result<Prepared> {
    let address = pyext::strip(address);
    if address.is_empty() {
        return refused("the address of a picture is empty");
    }
    if address.to_lowercase().starts_with("data:") {
        let Some(Picture { format, data }) = media::read_uri(address) else { return refused("not a picture") };
        return prepare(&data, Some(&format));
    }
    file(address, files)
}

fn file(path: &str, files: Option<&Files>) -> Result<Prepared> {
    let Some(url) = Url::split(path) else { return Err(Error::Broken("a wrong address".into())) };
    if !url.scheme.is_empty() || !url.place.is_empty() || !blocks::read::is_safe_path(path) {
        return refused("not the path of an own picture");
    }
    let Some(data) = files.and_then(|files| files.get(path)) else { return refused("the picture is not there") };
    let name = path.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let format = name.rsplit_once('.').filter(|(stem, format)| !stem.is_empty() && !format.is_empty());
    prepare(data, format.map(|(_, format)| format))
}

fn prepare(data: &Arc<[u8]>, declared: Option<&str>) -> Result<Prepared> {
    let declared = declared.map(|name| name.to_lowercase());
    let declared = declared.as_deref().and_then(|name| match name.trim_start_matches('.').split('+').next()? {
        "jpeg" | "jpe" | "jpg" => Some("JPEG"),
        "tif" | "tiff" => Some("TIFF"),
        "bmp" => Some("BMP"),
        "gif" => Some("GIF"),
        "png" => Some("PNG"),
        "webp" => Some("WEBP"),
        "svg" => Some("SVG"),
        _ => None,
    });
    if declared == Some("SVG") || media::looks_like_svg(data) {
        let Some((png, width, height)) = media::generated_png(data) else { return refused("an SVG file of others") };
        let prepared = prepare(&png.into(), Some("png"))?;
        return Ok(Prepared { width, height, drawing: Some(data.clone()), ..prepared });
    }
    let format = pictures::format(data).filter(|f| ["BMP", "GIF", "JPEG", "PNG", "TIFF", "WEBP"].contains(f));
    let Some(format) = format.filter(|format| declared.is_none_or(|declared| declared == *format)) else {
        return refused("a picture of another format");
    };
    let Ok(picture) = pictures::open(data) else { return refused("a broken picture") };
    let (width, height) = picture.size();
    let data =
        if format == "WEBP" { media::encode_png(&picture).map_err(Error::Refused)?.into() } else { data.clone() };
    Ok(Prepared { data, width: width as u32, height: height as u32, drawing: None })
}
