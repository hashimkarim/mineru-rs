//! The JPEG files that Pillow writes by default: baseline, colour
//! at half the resolution, compressed as libjpeg-turbo does it.

use crate::{Gray, Image, Rgb};

/// The order in which coefficients are stored.
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21,
    28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54,
    47, 55, 62, 63,
];

/// The example tables of the standard, for brightness and colour.
const QUANT: [[u32; 64]; 2] = [
    [
        16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29,
        51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92, 49, 64, 78, 87, 103, 121,
        120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
    ],
    [
        17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99, 47, 66, 99, 99,
        99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
        99, 99, 99, 99, 99, 99, 99, 99,
    ],
];

/// Huffman codes: how many there are of each length, and their symbols.
struct Codes {
    counts: [u8; 16],
    symbols: &'static [u8],
}

const DC: [Codes; 2] = [
    Codes {
        counts: [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0],
        symbols: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    },
    Codes {
        counts: [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0],
        symbols: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    },
];

const AC: [Codes; 2] = [
    Codes {
        counts: [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d],
        symbols: b"\x01\x02\x03\x00\x04\x11\x05\x12\x21\x31\x41\x06\x13\x51\x61\x07\x22\x71\x14\x32\x81\x91\xa1\x08\
            \x23\x42\xb1\xc1\x15\x52\xd1\xf0\x24\x33\x62\x72\x82\x09\x0a\x16\x17\x18\x19\x1a\x25\x26\x27\x28\x29\x2a\
            \x34\x35\x36\x37\x38\x39\x3a\x43\x44\x45\x46\x47\x48\x49\x4a\x53\x54\x55\x56\x57\x58\x59\x5a\x63\x64\x65\
            \x66\x67\x68\x69\x6a\x73\x74\x75\x76\x77\x78\x79\x7a\x83\x84\x85\x86\x87\x88\x89\x8a\x92\x93\x94\x95\x96\
            \x97\x98\x99\x9a\xa2\xa3\xa4\xa5\xa6\xa7\xa8\xa9\xaa\xb2\xb3\xb4\xb5\xb6\xb7\xb8\xb9\xba\xc2\xc3\xc4\xc5\
            \xc6\xc7\xc8\xc9\xca\xd2\xd3\xd4\xd5\xd6\xd7\xd8\xd9\xda\xe1\xe2\xe3\xe4\xe5\xe6\xe7\xe8\xe9\xea\xf1\xf2\
            \xf3\xf4\xf5\xf6\xf7\xf8\xf9\xfa",
    },
    Codes {
        counts: [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77],
        symbols: b"\x00\x01\x02\x03\x11\x04\x05\x21\x31\x06\x12\x41\x51\x07\x61\x71\x13\x22\x32\x81\x08\x14\x42\x91\
            \xa1\xb1\xc1\x09\x23\x33\x52\xf0\x15\x62\x72\xd1\x0a\x16\x24\x34\xe1\x25\xf1\x17\x18\x19\x1a\x26\x27\x28\
            \x29\x2a\x35\x36\x37\x38\x39\x3a\x43\x44\x45\x46\x47\x48\x49\x4a\x53\x54\x55\x56\x57\x58\x59\x5a\x63\x64\
            \x65\x66\x67\x68\x69\x6a\x73\x74\x75\x76\x77\x78\x79\x7a\x82\x83\x84\x85\x86\x87\x88\x89\x8a\x92\x93\x94\
            \x95\x96\x97\x98\x99\x9a\xa2\xa3\xa4\xa5\xa6\xa7\xa8\xa9\xaa\xb2\xb3\xb4\xb5\xb6\xb7\xb8\xb9\xba\xc2\xc3\
            \xc4\xc5\xc6\xc7\xc8\xc9\xca\xd2\xd3\xd4\xd5\xd6\xd7\xd8\xd9\xda\xe2\xe3\xe4\xe5\xe6\xe7\xe8\xe9\xea\xf2\
            \xf3\xf4\xf5\xf6\xf7\xf8\xf9\xfa",
    },
];

impl Codes {
    /// The code and its length for each symbol.
    fn table(&self) -> [(u32, u32); 256] {
        let mut out = [(0, 0); 256];
        let mut symbols = self.symbols.iter();
        let mut code = 0;
        for (length, count) in (1..).zip(self.counts) {
            for symbol in symbols.by_ref().take(count as usize) {
                out[*symbol as usize] = (code, length);
                code += 1;
            }
            code <<= 1;
        }
        out
    }
}

/// One channel, padded to whole blocks.
struct Plane {
    /// Blocks in a row, and rows of blocks.
    size: [usize; 2],
    samples: Vec<u8>,
}

impl Plane {
    /// `rows` have the same length; the last sample and row are repeated.
    fn new(rows: &[Vec<u8>]) -> Self {
        let size = [rows[0].len().div_ceil(8), rows.len().div_ceil(8)];
        let mut samples = Vec::with_capacity(size[0] * size[1] * 64);
        for y in 0..size[1] * 8 {
            let row = &rows[y.min(rows.len() - 1)];
            samples.extend_from_slice(row);
            samples.resize((y + 1) * size[0] * 8, row[row.len() - 1]);
        }
        Plane { size, samples }
    }

    /// The quantised coefficients of a block.
    fn block(&self, x: usize, y: usize, quant: &[u32; 64]) -> [i32; 64] {
        let mut out = [0; 64];
        let stride = self.size[0] * 8;
        for (row, line) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let from = &self.samples[(y * 8 + row) * stride + x * 8..][..8];
            for (to, sample) in line.iter_mut().zip(from) {
                *to = *sample as i32 - 128;
            }
        }
        transform(&mut out);
        for (value, quant) in out.iter_mut().zip(quant) {
            // The transform leaves everything 8 times too large.
            let divisor = quant * 8;
            let size = (value.unsigned_abs() + divisor / 2) / divisor;
            *value = size as i32 * value.signum();
        }
        out
    }
}

/// The cosine transform in whole numbers (`jpeg_fdct_islow`).
fn transform(block: &mut [i32; 64]) {
    for row in 0..8 {
        pass(block, row * 8, 1, true);
    }
    for column in 0..8 {
        pass(block, column, 8, false);
    }
}

fn pass(block: &mut [i32; 64], start: usize, step: usize, first: bool) {
    let v: [i32; 8] = std::array::from_fn(|i| block[start + i * step]);
    let descale = |x: i32, n: u32| (x + (1 << (n - 1))) >> n;
    let bits = if first { 13 - 2 } else { 13 + 2 };
    let (t0, t7) = (v[0] + v[7], v[0] - v[7]);
    let (t1, t6) = (v[1] + v[6], v[1] - v[6]);
    let (t2, t5) = (v[2] + v[5], v[2] - v[5]);
    let (t3, t4) = (v[3] + v[4], v[3] - v[4]);
    let (t10, t13) = (t0 + t3, t0 - t3);
    let (t11, t12) = (t1 + t2, t1 - t2);
    let mut out = [0; 8];
    if first {
        out[0] = (t10 + t11) << 2;
        out[4] = (t10 - t11) << 2;
    } else {
        out[0] = descale(t10 + t11, 2);
        out[4] = descale(t10 - t11, 2);
    }
    let z1 = (t12 + t13) * 4433;
    out[2] = descale(z1 + t13 * 6270, bits);
    out[6] = descale(z1 - t12 * 15137, bits);
    let z5 = (t4 + t6 + t5 + t7) * 9633;
    let z1 = (t4 + t7) * -7373;
    let z2 = (t5 + t6) * -20995;
    let z3 = (t4 + t6) * -16069 + z5;
    let z4 = (t5 + t7) * -3196 + z5;
    out[7] = descale(t4 * 2446 + z1 + z3, bits);
    out[5] = descale(t5 * 16819 + z2 + z4, bits);
    out[3] = descale(t6 * 25172 + z2 + z3, bits);
    out[1] = descale(t7 * 12299 + z1 + z4, bits);
    for (i, value) in out.into_iter().enumerate() {
        block[start + i * step] = value;
    }
}

/// The three channels, the colours at half the size if asked for.
fn planes(image: &Rgb, is_halved: bool) -> [Plane; 3] {
    const HALF: i32 = 1 << 15;
    const CENTER: i32 = (128 << 16) + HALF - 1;
    let rows = |channel: usize| -> Vec<Vec<u8>> {
        let value = |&[r, g, b]: &[u8; 3]| {
            let (r, g, b) = (r as i32, g as i32, b as i32);
            let sum = match channel {
                0 => 19595 * r + 38470 * g + 7471 * b + HALF,
                1 => -11059 * r - 21709 * g + 32768 * b + CENTER,
                _ => 32768 * r - 27439 * g - 5329 * b + CENTER,
            };
            (sum >> 16) as u8
        };
        (0..image.h).map(|y| image.row(y).iter().map(value).collect()).collect()
    };
    let halved = |rows: Vec<Vec<u8>>| -> Vec<Vec<u8>> {
        // Samples up to a whole block count, also those that only repeat.
        let width = image.w.div_ceil(16) * 8;
        let half = |pair: &[Vec<u8>]| {
            let (a, b) = (&pair[0], &pair[pair.len() - 1]);
            let at = |row: &[u8], x: usize| row[x.min(row.len() - 1)] as u32;
            let four = |x: usize| at(a, x * 2) + at(a, x * 2 + 1) + at(b, x * 2) + at(b, x * 2 + 1);
            (0..width).map(|x| ((four(x) + 1 + x as u32 % 2) >> 2) as u8).collect()
        };
        rows.chunks(2).map(half).collect()
    };
    let color = |channel| if is_halved { halved(rows(channel)) } else { rows(channel) };
    [Plane::new(&rows(0)), Plane::new(&color(1)), Plane::new(&color(2))]
}

/// The compressed data, written bit by bit.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    held: u64,
    count: u32,
}

impl Bits {
    fn put(&mut self, value: u32, length: u32) {
        self.held = self.held << length | value as u64;
        self.count += length;
        while self.count >= 8 {
            self.count -= 8;
            let byte = (self.held >> self.count) as u8;
            self.out.push(byte);
            if byte == 0xff {
                self.out.push(0);
            }
        }
    }

    /// A number's length as a symbol of `codes`, after `zeros` zeros, and
    /// then the number.
    fn number(&mut self, value: i32, zeros: u32, codes: &[(u32, u32); 256]) {
        let length = 32 - value.unsigned_abs().leading_zeros();
        let (code, size) = codes[(zeros << 4 | length) as usize];
        self.put(code, size);
        let bits = if value < 0 { value - 1 } else { value } as u32;
        if length > 0 {
            self.put(bits & ((1 << length) - 1), length);
        }
    }

    fn block(&mut self, block: &[i32; 64], previous: i32, [dc, ac]: [&[(u32, u32); 256]; 2]) {
        self.number(block[0] - previous, 0, dc);
        let mut zeros = 0;
        for i in &ZIGZAG[1..] {
            if block[*i] == 0 {
                zeros += 1;
                continue;
            }
            while zeros > 15 {
                self.put(ac[0xf0].0, ac[0xf0].1);
                zeros -= 16;
            }
            self.number(block[*i], zeros, ac);
            zeros = 0;
        }
        if zeros > 0 {
            self.put(ac[0].0, ac[0].1);
        }
    }
}

/// A channel of a file.
struct Channel {
    plane: Plane,
    id: u8,
    /// How many blocks it has in both directions where the others have one.
    factor: usize,
    /// Which tables it uses.
    table: usize,
}

/// `image.save(..., "JPEG")`. The image must have pixels.
pub fn encode_jpeg(image: &Rgb) -> Vec<u8> {
    encode_jpeg_quality(image, 75)
}

/// The same file with a remark, which follows its first header.
pub fn with_comment(mut jpeg: Vec<u8>, comment: &[u8]) -> Vec<u8> {
    const HEADER: usize = 20;
    if let Ok(length) = u16::try_from(comment.len() + 2) {
        let segment = [&[0xff, 0xfe], &length.to_be_bytes()[..], comment].concat();
        jpeg.splice(HEADER..HEADER, segment);
    }
    jpeg
}

/// `image.save(..., "JPEG", quality=quality)`
pub fn encode_jpeg_quality(image: &Rgb, quality: u32) -> Vec<u8> {
    encode_rgb(image, quality, true)
}

/// `image.save(..., "JPEG", quality=quality, subsampling=0)`
pub fn encode_full_jpeg(image: &Rgb, quality: u32) -> Vec<u8> {
    encode_rgb(image, quality, false)
}

fn encode_rgb(image: &Rgb, quality: u32, is_halved: bool) -> Vec<u8> {
    let [y, blue, red] = planes(image, is_halved);
    let channels = [
        Channel { plane: y, id: 1, factor: if is_halved { 2 } else { 1 }, table: 0 },
        Channel { plane: blue, id: 2, factor: 1, table: 1 },
        Channel { plane: red, id: 3, factor: 1, table: 1 },
    ];
    encode([image.w, image.h], &channels, quality, false)
}

/// Pillow's file for an image of mode `L`.
pub fn encode_gray_jpeg(image: &Gray, quality: u32) -> Vec<u8> {
    let rows: Vec<Vec<u8>> = (0..image.h).map(|y| image.row(y).to_vec()).collect();
    encode([image.w, image.h], &[Channel { plane: Plane::new(&rows), id: 1, factor: 1, table: 0 }], quality, false)
}

/// Pillow's file for an image of mode `CMYK`. Its colours are inverted, as
/// Adobe's programs write them.
pub fn encode_cmyk_jpeg(image: &Image<[u8; 4]>, quality: u32) -> Vec<u8> {
    let channels = (*b"CMYK").into_iter().enumerate().map(|(i, id)| {
        let rows: Vec<Vec<u8>> = (0..image.h).map(|y| image.row(y).iter().map(|p| 255 - p[i]).collect()).collect();
        Channel { plane: Plane::new(&rows), id, factor: 1, table: 0 }
    });
    encode([image.w, image.h], &channels.collect::<Vec<_>>(), quality, true)
}

fn encode([width, height]: [usize; 2], channels: &[Channel], quality: u32, is_adobe: bool) -> Vec<u8> {
    let quality = quality.clamp(1, 100);
    let percent = if quality < 50 { 5000 / quality } else { 200 - 2 * quality };
    let quant = QUANT.map(|table| table.map(|q| ((q * percent + 50) / 100).clamp(1, 255)));
    let tables = channels.iter().map(|channel| channel.table).max().unwrap_or(0) + 1;
    let count = channels.len() as u8;
    let mut out = b"\xff\xd8".to_vec();
    out.extend(if is_adobe {
        &b"\xff\xee\x00\x0eAdobe\x00\x64\x00\x00\x00\x00\x00"[..]
    } else {
        b"\xff\xe0\x00\x10JFIF\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00"
    });
    for (i, table) in quant.iter().enumerate().take(tables) {
        out.extend([0xff, 0xdb, 0, 67, i as u8]);
        out.extend(ZIGZAG.map(|z| table[z] as u8));
    }
    out.extend([0xff, 0xc0, 0, 8 + 3 * count, 8]);
    out.extend((height as u16).to_be_bytes());
    out.extend((width as u16).to_be_bytes());
    out.push(count);
    out.extend(channels.iter().flat_map(|c| [c.id, c.factor as u8 * 0x11, c.table as u8]));
    for (codes, id) in [(&DC[0], 0u8), (&AC[0], 0x10), (&DC[1], 1), (&AC[1], 0x11)].into_iter().take(2 * tables) {
        out.extend([0xff, 0xc4, 0, 19 + codes.symbols.len() as u8, id]);
        out.extend(codes.counts);
        out.extend(codes.symbols);
    }
    out.extend([0xff, 0xda, 0, 6 + 2 * count, count]);
    out.extend(channels.iter().flat_map(|c| [c.id, c.table as u8 * 0x11]));
    out.extend([0, 63, 0]);

    let (dc, ac) = (DC.map(|c| c.table()), AC.map(|c| c.table()));
    let mut bits = Bits::default();
    let mut previous = [0; 4];
    let unit = 8 * channels.iter().map(|channel| channel.factor).max().unwrap_or(1);
    for row in 0..height.div_ceil(unit) {
        for column in 0..width.div_ceil(unit) {
            for (Channel { plane, factor: count, table, .. }, previous) in channels.iter().zip(&mut previous) {
                for (y, x) in (0..*count).flat_map(|y| (0..*count).map(move |x| (y, x))) {
                    let (x, y) = (column * count + x, row * count + y);
                    let mut block = [0; 64];
                    if x < plane.size[0] && y < plane.size[1] {
                        block = plane.block(x, y, &quant[*table]);
                    } else {
                        // Beyond the image: nothing that takes space.
                        block[0] = *previous;
                    }
                    bits.block(&block, *previous, [&dc[*table], &ac[*table]]);
                    *previous = block[0];
                }
            }
        }
    }
    if bits.count > 0 {
        let left = 8 - bits.count;
        bits.put((1 << left) - 1, left);
    }
    out.extend(bits.out);
    out.extend([0xff, 0xd9]);
    out
}
