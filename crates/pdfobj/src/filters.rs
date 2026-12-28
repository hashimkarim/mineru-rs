//! Stream filters, as pypdf undoes them.

use std::io::Read as _;

use flate2::{Decompress, FlushDecompress, Status};

use crate::lexer::white;
use crate::parse::{Fault, MOST_BYTES, Read};
use crate::{Dict, File, Object, Stream};

const MOST_FILTERS: usize = 16;
/// The bytes that all filters of a stream may read and write.
const MOST_WORK: usize = 300_000_000;
/// The most bytes of a damaged stream that are looked at.
const MOST_DAMAGED: usize = 5_000_000;
const MOST_COLUMNS: i64 = 250_000;
const MOST_ROW: usize = 4_000_000;

impl File {
    /// The stream's data with every filter undone; `None` for filters that
    /// make images or are unknown, and for data that is damaged too much.
    pub fn decode(&self, stream: &Stream) -> Option<Vec<u8>> {
        let data = self.unpack(stream);
        if data.is_err() {
            self.break_off();
        }
        data.ok()
    }

    pub(crate) fn unpack(&self, stream: &Stream) -> Read<Vec<u8>> {
        let filters = match self.get(&stream.dict, "Filter") {
            None => return Ok(stream.raw.clone()),
            Some(Object::Array(items)) => items,
            Some(filter) => vec![filter],
        };
        if filters.len() > MOST_FILTERS {
            return Err(Fault::Limit);
        }
        // options that are an object of their own belong to the first filter
        let options = match stream.dict.raw("DecodeParms") {
            None => vec![Object::Null; filters.len()],
            Some(Object::Array(items)) => items.clone(),
            Some(options) => vec![options.clone()],
        };
        let mut data = stream.raw.clone();
        if data.is_empty() {
            return Ok(data);
        }
        let mut work = 0;
        let mut check = |size: usize| {
            work += size;
            if work > MOST_WORK { Err(Fault::Limit) } else { Ok(()) }
        };
        for (filter, options) in filters.iter().zip(&options) {
            check(data.len())?;
            let options = self.resolve(options);
            let options = options.dict();
            data = match self.resolve(filter).name().ok_or(Fault::Other)? {
                b"FlateDecode" => self.unpredict(inflate(&data)?, options)?,
                b"LZWDecode" => lzw(&data)?,
                b"ASCIIHexDecode" => ascii_hex(&data)?,
                b"ASCII85Decode" => ascii85_checked(&data)?,
                b"RunLengthDecode" => run_length(&data)?,
                b"Crypt" if !options.is_some_and(|o| o.has("Name") || o.has("Type")) => data,
                _ => return Err(Fault::Other),
            };
            check(data.len())?;
        }
        Ok(data)
    }

    fn unpredict(&self, mut data: Vec<u8>, options: Option<&Dict>) -> Read<Vec<u8>> {
        let Some(options) = options else { return Ok(data) };
        let predictor = match options.raw("Predictor") {
            None | Some(Object::Int(1)) => return Ok(data),
            predictor => predictor.and_then(Object::int).ok_or(Fault::Other)?,
        };
        let number = |key: &str, default: i64| match self.get(options, key) {
            None => Ok(default),
            Some(Object::Int(value @ 1..)) => Ok(value),
            Some(_) => Err(Fault::Wrong),
        };
        let columns = number("Columns", 1)?;
        if columns > MOST_COLUMNS {
            return Err(Fault::Limit);
        }
        let (colors, bits) = (number("Colors", 1)?, number("BitsPerComponent", 8)?);
        if colors > 16 || bits > 16 {
            return Err(Fault::Limit);
        }
        let columns = columns as usize;
        let row = (columns * colors as usize * bits as usize).div_ceil(8);
        // pypdf's, which is 0 for pixels smaller than a byte
        let pixel = row / columns;
        if row >= MOST_ROW {
            return Err(Fault::Limit);
        }
        match predictor {
            2 => {
                for at in 0..data.len() {
                    if at % row >= pixel {
                        data[at] = data[at].wrapping_add(data[at - pixel]);
                    }
                }
                Ok(data)
            }
            10..=15 => unpredict_png(&data, row, pixel),
            _ => Err(Fault::Wrong),
        }
    }
}

fn unpredict_png(data: &[u8], row: usize, pixel: usize) -> Read<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(data.len());
    let mut above = vec![0; row];
    for line in data.chunks(row + 1) {
        let mut now = line[1..].to_vec();
        now.resize(row, 0);
        for i in 0..if line[0] == 0 { 0 } else { row } {
            // with a pixel of 0 bytes, that is the byte itself
            let before = i.checked_sub(pixel);
            let (left, corner) = before.map_or((0, 0), |at| (now[at], above[at]));
            let guess = match line[0] {
                1 => left,
                2 => above[i],
                3 => ((u16::from(left) + u16::from(above[i])) / 2) as u8,
                4 => paeth(left, above[i], corner),
                _ => return Err(Fault::Wrong),
            };
            now[i] = now[i].wrapping_add(guess);
        }
        out.extend(&now);
        above = now;
    }
    Ok(out)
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

/// All that can be read before the first error.
fn inflate(data: &[u8]) -> Read<Vec<u8>> {
    let mut out = Vec::new();
    if data.starts_with(&[0x1F, 0x8B]) {
        let most = MOST_BYTES as u64 + 1;
        let _ = flate2::read::GzDecoder::new(data).take(most).read_to_end(&mut out);
        return if out.len() > MOST_BYTES { Err(Fault::Limit) } else { Ok(out) };
    }
    let mut stream = Decompress::new(true);
    loop {
        let (read, written) = (stream.total_in(), stream.total_out());
        out.reserve(data.len().clamp(1 << 12, 1 << 20));
        let rest = data.get(read as usize..).unwrap_or_default();
        let status = stream.decompress_vec(rest, &mut out, FlushDecompress::None);
        if out.len() > MOST_BYTES {
            return Err(Fault::Limit);
        }
        match status {
            Err(_) if data.len() > MOST_DAMAGED => return Err(Fault::Limit),
            Err(_) | Ok(Status::StreamEnd) => return Ok(out),
            Ok(_) if stream.total_in() == read && stream.total_out() == written => return Ok(out),
            Ok(_) => {}
        }
    }
}

fn lzw(data: &[u8]) -> Read<Vec<u8>> {
    const CLEAR: usize = 256;
    const END: usize = 257;
    const MOST_CODES: usize = 4096;
    // texts are places in what is written so far
    let mut table: Vec<(usize, usize)> = Vec::new();
    let mut out: Vec<u8> = Vec::new();
    let (mut bits, mut buffer, mut held, mut at) = (9, 0u32, 0, 0);
    let mut code_of = |bits: u32| {
        while held < bits {
            let Some(byte) = data.get(at) else { return END };
            buffer = buffer << 8 | u32::from(*byte);
            at += 1;
            held += 8;
        }
        held -= bits;
        let code = buffer >> held & ((1 << bits) - 1);
        buffer &= (1 << held) - 1;
        code as usize
    };
    let mut previous: Option<(usize, usize)> = None;
    loop {
        let mut code = code_of(bits);
        let start = out.len();
        if code == CLEAR {
            table.clear();
            bits = 9;
            code = code_of(bits);
            previous = None;
            if code < CLEAR {
                out.push(code as u8);
            } else if code == CLEAR {
                continue;
            }
        } else if code < CLEAR {
            out.push(code as u8);
        } else if code != END {
            let (from, length) = match table.get(code - END - 1) {
                Some(text) => *text,
                None => previous.filter(|text| text.1 > 0).ok_or(Fault::Stream)?,
            };
            out.extend_from_within(from..from + length);
            if code - END > table.len() {
                out.push(out[from]);
            }
        }
        if code == END {
            return Ok(out);
        }
        if let Some((from, length)) = previous
            && table.len() + END + 1 < MOST_CODES
        {
            // the text before and the first byte of this one lie next to each
            // other
            table.push((from, length + 1));
            bits = match table.len() + END + 1 {
                511 => 10,
                1023 => 11,
                2047 => 12,
                _ => bits,
            };
        }
        // a code that is too large stands for no text, though it wrote one
        let has_text = code < CLEAR || code - END <= table.len();
        previous = Some(if has_text { (start, out.len() - start) } else { (out.len(), 0) });
        if out.len() > MOST_BYTES {
            return Err(Fault::Limit);
        }
    }
}

fn ascii_hex(data: &[u8]) -> Read<Vec<u8>> {
    let digits = data.iter().take_while(|b| **b != b'>').filter(|b| !white(**b));
    let digits: Option<Vec<u32>> = digits.map(|b| (*b as char).to_digit(16)).collect();
    let digits = digits.ok_or(Fault::Stream)?;
    Ok(digits.chunks(2).map(|pair| (pair[0] * 16 + pair.get(1).unwrap_or(&0)) as u8).collect())
}

/// Whether five letters stand for four bytes and not for more.
fn check_group(group: &mut Vec<u64>) -> Read<()> {
    group.resize(5, 84);
    let value = group.drain(..).fold(0, |sum, digit| sum * 85 + digit);
    if value > u64::from(u32::MAX) { Err(Fault::Other) } else { Ok(()) }
}

/// The same as `ascii85`, but for wrong letters, which are an error.
fn ascii85_checked(data: &[u8]) -> Read<Vec<u8>> {
    let trimmed = |mut data: &[u8]| {
        while let Some((last, rest)) = data.split_last().filter(|(b, _)| white(**b)) {
            let _ = last;
            data = rest;
        }
        data.to_vec()
    };
    let start = data.iter().position(|b| !white(*b)).unwrap_or(data.len());
    let mut data = trimmed(&data[start..]);
    if data.len() > 2 && data.last() == Some(&b'>') {
        data.pop();
        data = trimmed(&data);
        data.push(b'>');
    }
    let body = match data.strip_suffix(b"~>") {
        Some(body) => body.strip_prefix(b"<~").unwrap_or(body),
        None => &data,
    };
    let mut group = Vec::new();
    for &b in body {
        match b {
            b'!'..=b'u' => group.push(u64::from(b - b'!')),
            b'z' if group.is_empty() => {}
            b if white(b) => {}
            _ => return Err(Fault::Other),
        }
        if group.len() == 5 {
            check_group(&mut group)?;
        }
    }
    if !group.is_empty() {
        check_group(&mut group)?;
    }
    Ok(ascii85(body))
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

fn run_length(data: &[u8]) -> Read<Vec<u8>> {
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
        if out.len() > MOST_BYTES {
            return Err(Fault::Limit);
        }
    }
    Ok(out)
}
