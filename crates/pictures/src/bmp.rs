use imgops::{Gray, Image};

use crate::bytes::{Reader, unpack};
use crate::{Error, Picture, Pixels, Result, broken};

pub fn open(data: &[u8]) -> Result<Picture> {
    let mut reader = Reader::little(data);
    reader.at = 10;
    let offset = reader.u32()? as usize;
    let bitmap = Bitmap::read(&mut reader, offset, false)?;
    Ok(Picture { pixels: bitmap.pixels(data)?, frames: 1 })
}

/// How the pixels of a BMP are stored. Icons use it too.
pub struct Bitmap {
    pub w: usize,
    pub h: usize,
    pub bits: u32,
    /// Where the pixels start.
    pub offset: usize,
    is_top_down: bool,
    compression: u32,
    /// Where red, green, blue and alpha are in a pixel.
    masks: [u32; 4],
    table: Option<Vec<[u8; 3]>>,
    is_gray: bool,
}

const RLE8: u32 = 1;
const RLE4: u32 = 2;
const BITFIELDS: u32 = 3;

/// The layouts Pillow takes, by bits: red, green, blue, alpha.
const LAYOUTS: [(u32, [u32; 4]); 11] = [
    (32, [0xff0000, 0xff00, 0xff, 0]),
    (32, [0xff000000, 0xff0000, 0xff00, 0]),
    (32, [0xff000000, 0xff00, 0xff, 0]),
    (32, [0xff000000, 0xff0000, 0xff00, 0xff]),
    (32, [0xff, 0xff00, 0xff0000, 0xff000000]),
    (32, [0xff0000, 0xff00, 0xff, 0xff000000]),
    (32, [0xff000000, 0xff00, 0xff, 0xff0000]),
    (32, [0, 0, 0, 0]),
    (24, [0xff0000, 0xff00, 0xff, 0]),
    (16, [0xf800, 0x7e0, 0x1f, 0]),
    (16, [0x7c00, 0x3e0, 0x1f, 0]),
];

impl Bitmap {
    /// Reads the header. `offset` is where the file says the pixels are; an
    /// icon does not say, they follow the header.
    pub fn read(reader: &mut Reader, offset: usize, is_icon: bool) -> Result<Self> {
        let size = reader.u32()? as usize;
        let after = reader.at + size.saturating_sub(4);
        let (w, h, bits, mut compression, mut colors, is_top_down, padding);
        let mut masks = [0; 4];
        match size {
            12 => {
                (w, h) = (reader.u16()? as usize, reader.u16()? as usize);
                reader.u16()?;
                bits = u32::from(reader.u16()?);
                (compression, colors, is_top_down, padding) = (0, 0, false, 3);
            }
            40 | 52 | 56 | 64 | 108 | 124 => {
                w = reader.u32()? as usize;
                let height = reader.u32()?;
                is_top_down = height >> 24 == 0xff;
                h = if is_top_down { height.wrapping_neg() } else { height } as usize;
                reader.u16()?;
                bits = u32::from(reader.u16()?);
                compression = reader.u32()?;
                reader.take(12)?;
                colors = reader.u32()? as usize;
                padding = 4;
                if compression == BITFIELDS {
                    // Behind the header, or in it.
                    reader.at = if size == 40 { after } else { after - (size - 4) + 36 };
                    let count = if size >= 56 { 4 } else { 3 };
                    for mask in &mut masks[..count] {
                        *mask = reader.u32()?;
                    }
                }
            }
            _ => return Err(Error::Unknown),
        }
        reader.at = if compression == BITFIELDS && size == 40 { after + 12 } else { after };
        if colors == 0 {
            colors = 1 << bits.min(31);
        }
        let mut offset = offset;
        if offset == 14 + size && bits <= 8 {
            offset += padding * colors;
        }
        match compression {
            0 => {
                masks = match bits {
                    16 => [0x7c00, 0x3e0, 0x1f, 0],
                    _ => [0xff0000, 0xff00, 0xff, 0],
                };
            }
            BITFIELDS if LAYOUTS.contains(&(bits, masks)) => {
                if masks == [0; 4] {
                    masks = [0xff0000, 0xff00, 0xff, 0xff000000];
                }
                compression = 0;
            }
            RLE8 | RLE4 => {}
            // Pillow raises an OSError here, which it does not take for "not this format".
            BITFIELDS => return broken("Unsupported BMP bitfields layout"),
            _ => return broken(format!("Unsupported BMP compression ({compression})")),
        }
        let (mut table, mut is_gray) = (None, false);
        match bits {
            1 | 4 | 8 => {
                if !(1..=65536).contains(&colors) {
                    return broken(format!("Unsupported BMP Palette size ({colors})"));
                }
                let rest = &reader.data[reader.at.min(reader.data.len())..];
                let bytes = &rest[..rest.len().min(padding * colors)];
                reader.at += bytes.len();
                let level = |i: usize| if colors == 2 { [0, 255][i] } else { i as u8 };
                is_gray = colors <= 256
                    && bytes.len() >= padding * (colors - 1) + 3
                    && bytes.chunks(padding).enumerate().all(|(i, c)| c[..3] == [level(i); 3]);
                table = Some(bytes.chunks_exact(padding).map(|c| [c[2], c[1], c[0]]).collect());
            }
            16 | 24 | 32 => {}
            _ => return broken(format!("Unsupported BMP pixel depth ({bits})")),
        }
        if offset == 0 || is_icon {
            offset = reader.at;
        }
        if w == 0 || h == 0 {
            return Err(Error::Unknown);
        }
        crate::check_size(w, h)?;
        Ok(Bitmap { w, h, bits, offset, is_top_down, compression, masks, table, is_gray })
    }

    pub fn pixels(&self, data: &[u8]) -> Result<Pixels> {
        let (w, h) = (self.w, self.h);
        let stride = (w * self.bits as usize).div_ceil(32) * 4;
        let rest = data.get(self.offset..).unwrap_or(&[]);
        let turn = |y: usize| if self.is_top_down { y } else { h - 1 - y };
        if let Some(table) = &self.table {
            let mut bits = self.bits;
            let indexes = if self.compression == 0 {
                // A black-to-white table is dropped, whatever the depth: Pillow
                // then reads the bytes as they are.
                if self.is_gray {
                    bits = if table.len() <= 2 { 1 } else { 8 };
                }
                // The last row may lack its padding.
                let last = (w * bits as usize).div_ceil(8);
                if last > stride {
                    return broken("codec configuration error when reading image file");
                }
                if rest.len() < stride * (h - 1) + last {
                    return broken("image file is truncated");
                }
                (0..h).flat_map(|y| unpack(&rest[turn(y) * stride..], bits, w)).collect()
            } else {
                let rows = run_lengths(rest, w, h, self.compression == RLE4, self.offset)?;
                (0..h).flat_map(|y| rows[turn(y) * w..][..w].iter().copied()).collect()
            };
            let image = Gray::from_vec(w, h, indexes);
            return Ok(match (self.is_gray, table.len()) {
                (false, _) => Pixels::Indexed(image, table.clone()),
                (true, 0..=2) => Pixels::Bits(crate::map(&image, |v| if v != 0 { 255 } else { 0 })),
                (true, _) => Pixels::Gray(image),
            });
        }
        let bytes = self.bits as usize / 8;
        if rest.len() < stride * (h - 1) + w * bytes {
            return broken("image file is truncated");
        }
        let part = |pixel: u32, mask: u32| {
            if mask == 0 {
                return 0;
            }
            let full = mask >> mask.trailing_zeros();
            (((pixel & mask) >> mask.trailing_zeros()) * 255 / full) as u8
        };
        let at = |x: usize, y: usize| {
            let bytes = &rest[turn(y) * stride + x * bytes..][..bytes];
            let pixel = bytes.iter().rev().fold(0u32, |sum, b| sum << 8 | u32::from(*b));
            self.masks.map(|m| part(pixel, m))
        };
        let all = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
        Ok(if self.masks[3] != 0 {
            Pixels::Rgba(Image::from_vec(w, h, all.map(|(x, y)| at(x, y)).collect()))
        } else {
            let rgb = |(x, y)| {
                let [r, g, b, _] = at(x, y);
                [r, g, b]
            };
            Pixels::Rgb(Image::from_vec(w, h, all.map(rgb).collect()))
        })
    }
}

/// Run-length coded rows, from the bottom one up. `start` is where the data is
/// in the file: runs are padded to even places in it.
fn run_lengths(data: &[u8], w: usize, h: usize, is_rle4: bool, start: usize) -> Result<Vec<u8>> {
    let total = w * h;
    let mut out: Vec<u8> = Vec::with_capacity(total);
    let mut x = 0;
    let mut at = 0;
    while out.len() < total {
        let Some(&[count, byte]) = data.get(at..at + 2) else { break };
        at += 2;
        let nibbles = [byte >> 4, byte & 15];
        match (count, byte) {
            (0, 0) => {
                out.resize(out.len().next_multiple_of(w), 0);
                x = 0;
            }
            (0, 1) => break,
            (0, 2) => {
                let Some(&[right, up]) = data.get(at..at + 2) else { break };
                at += 2;
                out.resize((out.len() + right as usize + up as usize * w).min(total), 0);
                x = out.len() % w;
            }
            (0, n) => {
                let n = usize::from(n);
                let count = n.min(total - out.len());
                let len = if is_rle4 { count.div_ceil(2) } else { count };
                let bytes = &data[at..(at + len).min(data.len())];
                at += bytes.len();
                if is_rle4 {
                    out.extend(bytes.iter().flat_map(|b| [b >> 4, b & 15]).take(count));
                } else {
                    out.extend(bytes);
                }
                if bytes.len() < len || out.len() == total {
                    break;
                }
                x += n;
                at += (start + at) % 2;
            }
            (n, _) => {
                let n = if x + n as usize > w { w.saturating_sub(x) } else { n as usize };
                out.extend((0..n).map(|i| if is_rle4 { nibbles[i % 2] } else { byte }));
                x += n;
            }
        }
    }
    if out.len() < total {
        return broken("not enough image data");
    }
    out.truncate(total);
    Ok(out)
}
