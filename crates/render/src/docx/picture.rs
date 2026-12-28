//! Pictures: the port of `docx/assets.py`.

use pyext::re;

use super::package::Package;
use super::size::natural_size;
use super::{Error, Result, clean, escape};
use crate::prepared::Prepared;

/// The width of a page without its margins, in EMU.
pub const WIDTH: i64 = 6_120_130;
const HEIGHT: i64 = 9_252_000;
const LEAST_WIDTH: i64 = 180_000;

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
