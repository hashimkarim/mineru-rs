//! Stream filters.

use std::io::Read;

use crate::{Dict, File, Object, Stream};

const MAX_OUTPUT: u64 = 512 << 20;

impl File {
    /// The stream's data with every filter undone; `None` for filters that
    /// make images or are unknown.
    pub fn decode(&self, stream: &Stream) -> Option<Vec<u8>> {
        let list = |key: &str, short: &str| match self.get(&stream.dict, key).or_else(|| self.get(&stream.dict, short))
        {
            None | Some(Object::Null) => Vec::new(),
            Some(Object::Array(items)) => items.iter().map(|item| self.resolve(item)).collect(),
            Some(other) => vec![other],
        };
        let filters = list("Filter", "F");
        let parameters = list("DecodeParms", "DP");
        let mut data = stream.raw.clone();
        for (i, filter) in filters.iter().enumerate() {
            let options = parameters.get(i).and_then(|p| p.dict());
            data = match filter.name()? {
                b"FlateDecode" | b"Fl" => self.unpredict(inflate(&data), options)?,
                b"LZWDecode" | b"LZW" => {
                    let early = options.and_then(|o| self.get(o, "EarlyChange")).and_then(|v| v.int()).unwrap_or(1);
                    self.unpredict(lzw(&data, early != 0), options)?
                }
                b"ASCIIHexDecode" | b"AHx" => ascii_hex(&data),
                b"ASCII85Decode" | b"A85" => ascii85(&data),
                b"RunLengthDecode" | b"RL" => run_length(&data),
                b"Crypt" => data,
                _ => return None,
            };
        }
        Some(data)
    }

    fn unpredict(&self, data: Vec<u8>, options: Option<&Dict>) -> Option<Vec<u8>> {
        let Some(options) = options else { return Some(data) };
        let number = |key: &str, default: i64| self.get(options, key).and_then(|v| v.int()).unwrap_or(default);
        let predictor = number("Predictor", 1);
        if predictor < 2 {
            return Some(data);
        }
        let colors = usize::try_from(number("Colors", 1)).ok()?.max(1);
        let bits = usize::try_from(number("BitsPerComponent", 8)).ok()?.max(1);
        let columns = usize::try_from(number("Columns", 1)).ok()?.max(1);
        let pixel = (colors * bits).div_ceil(8);
        let row = (colors * bits).checked_mul(columns)?.div_ceil(8);
        if predictor == 2 {
            let mut data = data;
            if bits == 8 {
                for line in data.chunks_mut(row) {
                    for i in pixel..line.len() {
                        line[i] = line[i].wrapping_add(line[i - pixel]);
                    }
                }
            }
            return Some(data);
        }
        let mut out: Vec<u8> = Vec::with_capacity(data.len());
        for line in data.chunks(row + 1) {
            let start = out.len();
            for (i, &value) in line[1..].iter().enumerate() {
                let left = if i >= pixel { out[start + i - pixel] } else { 0 };
                let up = if start > 0 { out[start - row + i] } else { 0 };
                let corner = if start > 0 && i >= pixel { out[start - row + i - pixel] } else { 0 };
                let guess = match line[0] {
                    1 => left,
                    2 => up,
                    3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                    4 => paeth(left, up, corner),
                    _ => 0,
                };
                out.push(value.wrapping_add(guess));
            }
            if out.len() < start + row {
                out.resize(start + row, 0);
            }
        }
        Some(out)
    }
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let (ia, ib, ic) = (i32::from(a), i32::from(b), i32::from(c));
    let p = ia + ib - ic;
    let (pa, pb, pc) = ((p - ia).abs(), (p - ib).abs(), (p - ic).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

/// As much as can be read: damaged ends are common.
pub fn inflate(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = flate2::read::ZlibDecoder::new(data).take(MAX_OUTPUT).read_to_end(&mut out);
    if out.is_empty() && data.len() > 2 {
        for start in [2, 0] {
            let _ = flate2::read::DeflateDecoder::new(&data[start..]).take(MAX_OUTPUT).read_to_end(&mut out);
            if !out.is_empty() {
                break;
            }
        }
    }
    out
}

fn lzw(data: &[u8], early: bool) -> Vec<u8> {
    let mut table: Vec<(usize, usize)> = Vec::new();
    let mut out: Vec<u8> = Vec::new();
    let (mut bits, mut buffer, mut held) = (9, 0u32, 0);
    let mut previous: Option<(usize, usize)> = None;
    for &byte in data {
        buffer = buffer << 8 | u32::from(byte);
        held += 8;
        if held < bits {
            continue;
        }
        held -= bits;
        let code = (buffer >> held) as usize & ((1 << bits) - 1);
        buffer &= (1 << held) - 1;
        match code {
            256 => {
                table.clear();
                bits = 9;
                previous = None;
                continue;
            }
            257 => break,
            _ => {}
        }
        let start = out.len();
        if code < 256 {
            out.push(code as u8);
        } else if let Some(&(from, length)) = table.get(code - 258) {
            out.extend_from_within(from..from + length);
        } else if let Some((from, length)) = previous {
            out.extend_from_within(from..from + length);
            out.push(out[from]);
        } else {
            break;
        }
        if let Some((from, length)) = previous {
            // The previous text and the first byte of this one lie next to
            // each other in the output.
            table.push((from, length + 1));
        }
        previous = Some((start, out.len() - start));
        let next = table.len() + 258 + usize::from(early);
        // The entry for the current code is added with the next one.
        bits = match next + 1 {
            0..=512 => 9,
            513..=1024 => 10,
            1025..=2048 => 11,
            _ => 12,
        };
        if table.len() + 258 >= 4096 {
            table.pop();
        }
    }
    out
}

fn ascii_hex(data: &[u8]) -> Vec<u8> {
    let mut digits: Vec<u32> =
        data.iter().take_while(|b| **b != b'>').filter_map(|b| (*b as char).to_digit(16)).collect();
    if digits.len() % 2 == 1 {
        digits.push(0);
    }
    digits.chunks(2).map(|pair| (pair[0] * 16 + pair[1]) as u8).collect()
}

pub fn ascii85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut group: Vec<u32> = Vec::with_capacity(5);
    let data = data.strip_prefix(b"<~").unwrap_or(data);
    let mut flush = |group: &mut Vec<u32>| {
        let count = group.len();
        if count < 2 {
            return;
        }
        group.resize(5, 84);
        let value = group.iter().fold(0u32, |sum, d| sum.wrapping_mul(85).wrapping_add(*d));
        out.extend_from_slice(&value.to_be_bytes()[..count - 1]);
        group.clear();
    };
    for &b in data {
        match b {
            b'~' => break,
            b'z' if group.is_empty() => {
                group.resize(5, 0);
                flush(&mut group);
            }
            b'!'..=b'u' => {
                group.push(u32::from(b - b'!'));
                if group.len() == 5 {
                    flush(&mut group);
                }
            }
            _ => {}
        }
    }
    flush(&mut group);
    out
}

fn run_length(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&length) = data.get(at) {
        at += 1;
        match length {
            128 => break,
            0..=127 => {
                let end = (at + usize::from(length) + 1).min(data.len());
                out.extend_from_slice(&data[at..end]);
                at = end;
            }
            _ => {
                let Some(&value) = data.get(at) else { break };
                out.resize(out.len() + 257 - usize::from(length), value);
                at += 1;
            }
        }
    }
    out
}
