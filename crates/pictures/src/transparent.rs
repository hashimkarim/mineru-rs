//! Pictures in which one colour, or some of a table, are transparent.

use imgops::Image;

use crate::{Pixels, gif, map};

/// What a file says about it (`image.info["transparency"]`).
enum Transparency {
    /// The alpha of each colour in a table.
    Alphas(Vec<u8>),
    Color([u8; 3]),
}

fn of_png(data: &[u8]) -> Option<Transparency> {
    let mut rest = data.get(8..)?;
    let mut kind = 0;
    loop {
        let length = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?) as usize;
        let name = rest.get(4..8)?;
        if name == b"IDAT" {
            return None;
        }
        let content = rest.get(8..)?.get(..length)?;
        if name == b"IHDR" {
            kind = *content.get(9)?;
        } else if name == b"tRNS" {
            // Pillow compares the lower half of each number.
            let part = |i: usize| content.get(2 * i + 1).copied();
            return match kind {
                3 => Some(Transparency::Alphas(content.to_vec())),
                0 => Some(Transparency::Color([part(0)?; 3])),
                2 => Some(Transparency::Color([part(0)?, part(1)?, part(2)?])),
                _ => None,
            };
        }
        rest = rest.get(12 + length..)?;
    }
}

fn of_gif(data: &[u8], pixels: &Pixels) -> Option<Transparency> {
    let index = gif::transparent(data)?;
    Some(match pixels {
        Pixels::Indexed(..) => {
            let mut alphas = vec![255; usize::from(index) + 1];
            alphas[usize::from(index)] = 0;
            Transparency::Alphas(alphas)
        }
        _ => Transparency::Color([index; 3]),
    })
}

/// `image.convert("RGBA")` for the pixels of a file with transparent colours,
/// and `None` for others.
pub fn transparent(data: &[u8], pixels: &Pixels) -> Option<Image<[u8; 4]>> {
    let found = match crate::format(data)? {
        "PNG" => of_png(data)?,
        "GIF" => of_gif(data, pixels)?,
        _ => return None,
    };
    match (found, pixels) {
        (Transparency::Alphas(alphas), Pixels::Indexed(image, table)) => Some(map(image, |v| {
            let [r, g, b] = table.get(usize::from(v)).copied().unwrap_or([0; 3]);
            [r, g, b, alphas.get(usize::from(v)).copied().unwrap_or(255)]
        })),
        (Transparency::Color(color), Pixels::Bits(_) | Pixels::Gray(_) | Pixels::Rgb(_)) => {
            let alpha = |pixel| if pixel == color { 0 } else { 255 };
            Some(map(&pixels.to_rgb(), |[r, g, b]| [r, g, b, alpha([r, g, b])]))
        }
        _ => None,
    }
}
