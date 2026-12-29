//! The size of a picture on paper, as its file says it: the readers of
//! python-docx. They are stricter than those that read the pictures.

/// The usual extension of the format, the width and the height in EMU.
pub fn natural_size(data: &[u8]) -> Option<(&'static str, i64, i64)> {
    let ((width, height), (across, down), format) = if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        let (size, density) = png(data)?;
        (size, density, "png")
    } else if data.get(6..10) == Some(b"JFIF") || data.get(6..10) == Some(b"Exif") {
        let (size, density) = jpeg(data, data[6] == b'E')?;
        (size, density, "jpg")
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        let read = |at| Some(f64::from(u16::from_le_bytes(bytes(data, at)?)));
        ((read(6)?, read(8)?), (72.0, 72.0), "gif")
    } else if data.starts_with(b"MM\0*") || data.starts_with(b"II*\0") {
        let (size, density) = tiff(data)?;
        (size, density, "tiff")
    } else if data.starts_with(b"BM") {
        let read = |at| Some(f64::from(u32::from_le_bytes(bytes(data, at)?)));
        let density = |at| Some(if read(at)? == 0.0 { 96.0 } else { (read(at)? * 0.0254).round_ties_even() });
        ((read(18)?, read(22)?), (density(38)?, density(42)?), "bmp")
    } else {
        return None;
    };
    let length = |pixels: f64, density: f64| (density != 0.0).then_some((pixels / density * 914_400.0) as i64);
    Some((format, length(width, across)?, length(height, down)?))
}

type Pair = (f64, f64);

fn bytes<const N: usize>(data: &[u8], at: usize) -> Option<[u8; N]> {
    data.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn png(data: &[u8]) -> Option<(Pair, Pair)> {
    let read = |at| Some(u32::from_be_bytes(bytes(data, at)?));
    let (mut size, mut density) = (None, None);
    let mut at = 8;
    loop {
        let length = read(at)? as usize;
        let kind: [u8; 4] = bytes(data, at + 4)?;
        match &kind {
            b"IHDR" if size.is_none() => size = Some((f64::from(read(at + 8)?), f64::from(read(at + 12)?))),
            b"pHYs" if density.is_none() => {
                let is_metric = *data.get(at + 16)? == 1;
                let per_inch = |per_meter: u32| match per_meter {
                    0 => 72.0,
                    _ if !is_metric => 72.0,
                    _ => (f64::from(per_meter) * 0.0254).round_ties_even(),
                };
                density = Some((per_inch(read(at + 8)?), per_inch(read(at + 12)?)));
            }
            b"IEND" => return Some((size?, density.unwrap_or((72.0, 72.0)))),
            _ => std::str::from_utf8(&kind).is_ok().then_some(())?,
        }
        at += 12 + length;
    }
}

fn jpeg(data: &[u8], is_exif: bool) -> Option<(Pair, Pair)> {
    let short = |at| Some(u16::from_be_bytes(bytes(data, at)?));
    let (mut size, mut plain, mut exif) = (None, None, None);
    let mut at = 0;
    loop {
        // The next byte that is not 0xFF after one that is, but for a 0.
        let kind = loop {
            at += data.get(at..)?.iter().position(|b| *b == 0xFF)? + 1;
            at += data.get(at..)?.iter().position(|b| *b != 0xFF)?;
            if data[at] != 0 {
                break data[at];
            }
        };
        let part = at + 1;
        let length = match kind {
            0x01 | 0xD0..=0xD9 => 0,
            _ => usize::from(short(part)?),
        };
        match kind {
            0xE0 => {
                let unit = *data.get(part + 9)?;
                let density = |at| {
                    let density = f64::from(short(at)?);
                    Some(match unit {
                        1 => density,
                        2 => (density * 2.54).round_ties_even(),
                        _ => 72.0,
                    })
                };
                plain = plain.or(Some((density(part + 10)?, density(part + 12)?)));
            }
            0xE1 => {
                let density = if data.get(part + 2..part + 8) == Some(b"Exif\0\0") {
                    let end = (part + length).min(data.len());
                    tiff_density(data.get(part + 8..end)?)?
                } else {
                    (72.0, 72.0)
                };
                exif = exif.or(Some(density));
            }
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                size = size.or(Some((f64::from(short(part + 5)?), f64::from(short(part + 3)?))));
            }
            _ => {}
        }
        if matches!(kind, 0xDA | 0xD9) {
            return Some((size?, if is_exif { exif? } else { plain? }));
        }
        at = part + length;
    }
}

fn tiff(data: &[u8]) -> Option<(Pair, Pair)> {
    let entries = Entries::read(data)?;
    Some(((entries.number(0x100)?, entries.number(0x101)?), entries.density()?))
}

fn tiff_density(data: &[u8]) -> Option<Pair> {
    Entries::read(data)?.density()
}

/// The values of a directory in a TIFF file, by their tags; `None` for those
/// that are no numbers.
struct Entries(Vec<(u16, Option<f64>)>);

impl Entries {
    fn read(data: &[u8]) -> Option<Entries> {
        let is_big = data.starts_with(b"MM");
        let short = |at| bytes(data, at).map(|b| if is_big { u16::from_be_bytes(b) } else { u16::from_le_bytes(b) });
        let long = |at| bytes(data, at).map(|b| if is_big { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) });
        let start = long(4)? as usize;
        let entry = |number: u16| {
            let at = start + 2 + 12 * usize::from(number);
            let (tag, kind, count, place) = (short(at)?, short(at + 2)?, long(at + 4)?, long(at + 8)? as usize);
            let value = match (kind, count) {
                // The text has to be there.
                (2, _) => {
                    let end = if count == 0 { data.len() } else { place + count as usize - 1 };
                    std::str::from_utf8(data.get(place.min(end)..end)?).ok()?;
                    None
                }
                (3, 1) => Some(f64::from(short(at + 8)?)),
                (4, 1) => Some(f64::from(long(at + 8)?)),
                (5, 1) => {
                    let below = f64::from(long(place + 4)?);
                    Some((below != 0.0).then(|| Some(f64::from(long(place)?) / below))??)
                }
                _ => None,
            };
            Some((tag, value))
        };
        (0..short(start)?).map(entry).collect::<Option<Vec<_>>>().map(Entries)
    }

    /// The last value counts.
    fn find(&self, tag: u16) -> Option<Option<f64>> {
        self.0.iter().rev().find(|(own, _)| *own == tag).map(|(_, value)| *value)
    }

    fn number(&self, tag: u16) -> Option<f64> {
        self.find(tag)?
    }

    fn density(&self) -> Option<Pair> {
        let one = |tag| {
            let Some(value) = self.find(tag) else { return Some(72.0) };
            let unit = self.find(0x128).unwrap_or(Some(2.0));
            if unit == Some(1.0) {
                return Some(72.0);
            }
            Some((value? * if unit == Some(2.0) { 1.0 } else { 2.54 }).round_ties_even())
        };
        Some((one(0x11A)?, one(0x11B)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        let part = |kind: &[u8], data: &[u8]| [&(data.len() as u32).to_be_bytes(), kind, data, &[0; 4]].concat();
        let start = b"\x89PNG\r\n\x1a\n".to_vec();
        let header = part(b"IHDR", &[0, 0, 0, 96, 0, 0, 0, 48, 8, 2, 0, 0, 0]);
        let density = part(b"pHYs", &[0, 0, 0x0E, 0xC4, 0, 0, 0x1D, 0x87, 1]);
        let end = part(b"IEND", b"");
        assert_eq!(
            natural_size(&[start.as_slice(), header.as_slice(), end.as_slice()].concat()),
            Some(("png", 1_219_200, 609_600))
        );
        assert_eq!(
            natural_size(&[start.as_slice(), header.as_slice(), density.as_slice(), end.as_slice()].concat()),
            Some(("png", 914_400, 228_600))
        );
        assert_eq!(natural_size(&[start.as_slice(), header.as_slice()].concat()), None);
        assert_eq!(natural_size(b"GIF89a\x48\0\x24\0"), Some(("gif", 914_400, 457_200)));
    }
}
