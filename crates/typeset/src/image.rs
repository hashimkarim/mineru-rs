//! Pictures as they are put into PDF files.

use md5::{Digest, Md5};
use pictures::Pixels as Decoded;

/// The samples of a picture with what a PDF file says about them.
pub(crate) struct Pixels {
    pub size: (usize, usize),
    pub colors: &'static str,
    /// The samples, or the whole file for JPEG.
    pub data: Vec<u8>,
    pub is_jpeg: bool,
    /// A colour that is not drawn.
    pub transparent: Option<[u8; 3]>,
    /// The name and the samples of the mask.
    pub alpha: Option<(String, Vec<u8>)>,
}

fn digest(parts: &[&[u8]]) -> String {
    let mut digest = Md5::new();
    parts.iter().for_each(|part| digest.update(part));
    digest.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A picture with its name, which tells pictures with other samples from it.
/// Nothing if the file cannot be read.
pub(crate) fn read(file: &[u8]) -> Option<(String, Pixels)> {
    let picture = pictures::open(file).ok()?;
    let size = picture.size();
    let flat = |rows: &[[u8; 3]]| rows.as_flattened().to_vec();
    let mut alpha = None;
    let pixels = picture.pixels;
    let (colors, data) = match &pixels {
        Decoded::Gray(image) => ("DeviceGray", image.data.clone()),
        Decoded::Rgb(image) => ("DeviceRGB", flat(&image.data)),
        Decoded::Cmyk(image) => ("DeviceCMYK", image.data.as_flattened().to_vec()),
        Decoded::GrayAlpha(image) => {
            alpha = Some(image.data.iter().map(|pixel| pixel[1]).collect());
            ("DeviceGray", image.data.iter().map(|pixel| pixel[0]).collect())
        }
        Decoded::Rgba(image) => {
            alpha = Some(image.data.iter().map(|pixel| pixel[3]).collect());
            ("DeviceRGB", flat(&pixels.to_rgb().data))
        }
        Decoded::Indexed(..) if pictures::format(file) == Some("PNG") => match pictures::transparent(file, &pixels) {
            Some(image) => {
                alpha = Some(image.data.iter().map(|pixel| pixel[3]).collect());
                ("DeviceRGB", image.data.iter().flat_map(|&[r, g, b, _]| [r, g, b]).collect())
            }
            None => ("DeviceRGB", flat(&pixels.to_rgb().data)),
        },
        _ => ("DeviceRGB", flat(&pixels.to_rgb().data)),
    };
    let name = digest(&[&data, alpha.as_deref().unwrap_or(b"auto")]);
    let is_jpeg = pictures::format(file) == Some("JPEG");
    let alpha: Option<Vec<u8>> = alpha.filter(|_| !is_jpeg);
    Some((
        name,
        Pixels {
            size,
            colors,
            transparent: if alpha.is_none() { pictures::transparent_color(file, &pixels) } else { None },
            data: if is_jpeg { file.to_vec() } else { data },
            is_jpeg,
            alpha: alpha.map(|data| (digest(&[&data]), data)),
        },
    ))
}
