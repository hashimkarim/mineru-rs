//! Pictures: the port of `docx/assets.py`.

use std::sync::Arc;

use blocks::block::{Image, Picture};
use pyext::re;
use pyext::url::Url;

use super::package::Package;
use super::size::natural_size;
use super::{Error, Result, clean, escape};
use crate::files::Files;

/// The width of a page without its margins, in EMU.
pub const WIDTH: i64 = 6_120_130;
const HEIGHT: i64 = 9_252_000;
const LEAST_WIDTH: i64 = 180_000;

pub struct Prepared {
    data: Arc<[u8]>,
    width: u32,
    height: u32,
    /// What `data` shows in programs that cannot show this.
    drawing: Option<Arc<[u8]>>,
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

/// The run that shows a picture. `share` is how much of the width of the page
/// it took, `most` how wide it may be.
pub fn show(
    picture: Prepared,
    share: Option<f64>,
    most: i64,
    name: &str,
    number: usize,
    package: &mut Package,
) -> Result<String> {
    let whole = |value: f64| value.round_ties_even() as i64;
    let (across, down) = (f64::from(picture.width), f64::from(picture.height));
    let wanted = share.map_or(whole(across / 96.0 * 914_400.0), |share| whole(most as f64 * share.clamp(0.0, 1.0)));
    let mut width = wanted.min(most).max(LEAST_WIDTH.min(most));
    if whole(width as f64 * down / across.max(1.0)) > HEIGHT {
        width = whole(HEIGHT as f64 * across / down.max(1.0));
    }
    let width = width.max(1);
    let Some((format, own_width, own_height)) = natural_size(&picture.data).filter(|(_, width, _)| *width != 0) else {
        return Err(Error::Broken("Word cannot read the picture".into()));
    };
    let height = whole(own_height as f64 * (width as f64 / own_width as f64));
    let relation = package.picture(format, picture.data);
    let blip = match picture.drawing {
        None => format!("<a:blip r:embed=\"{relation}\"/>"),
        Some(drawing) => {
            const NAMES: &str = "http://schemas.microsoft.com/office/drawing/2016/SVG/main";
            let drawing = package.drawing(drawing);
            format!(
                "<a:blip r:embed=\"{relation}\"><a:extLst><a:ext uri=\"{{96DAC541-7B7A-43D3-8B79-37D633B846F1}}\">\
                 <asvg:svgBlip xmlns:asvg=\"{NAMES}\" r:embed=\"{drawing}\"/></a:ext></a:extLst></a:blip>"
            )
        }
    };
    let name = re!(r"\s+").sub(" ", name);
    let name = clean(pyext::slice(pyext::strip(&name), 0, 2048));
    let name = if name.is_empty() { name } else { format!(" descr=\"{}\"", escape(&name)) };
    const MAIN: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
    const PICTURE: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
    let size = format!("cx=\"{width}\" cy=\"{height}\"");
    Ok(format!(
        "<w:r><w:drawing><wp:inline xmlns:a=\"{MAIN}\" xmlns:pic=\"{PICTURE}\"><wp:extent {size}/>\
         <wp:docPr id=\"{number}\" name=\"Picture {number}\"{name}/>\
         <wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr>\
         <a:graphic><a:graphicData uri=\"{PICTURE}\"><pic:pic>\
         <pic:nvPicPr><pic:cNvPr id=\"0\" name=\"image.{format}\"/><pic:cNvPicPr/></pic:nvPicPr>\
         <pic:blipFill>{blip}<a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
         <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext {size}/></a:xfrm><a:prstGeom prst=\"rect\"/></pic:spPr>\
         </pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
    ))
}
