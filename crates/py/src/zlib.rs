//! `zlib`, through the library that CPython uses.

use crate::*;
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn data(v: &Val) -> R<std::borrow::Cow<'_, [u8]>> {
    match buffer(v) {
        Some(b) => Ok(b),
        None => raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(v))),
    }
}

pub fn crc32(args: Args) -> R {
    let mut h = crc32fast::Hasher::new_with_initial(args.pos.get(1).map_or(Ok(0), index_of)? as u32);
    h.update(&data(&args.pos[0])?);
    Ok(h.finalize().into())
}

pub fn adler32(args: Args) -> R {
    let start = args.pos.get(1).map_or(Ok(1), index_of)? as u32;
    let (mut a, mut b) = (start & 0xffff, start >> 16);
    for chunk in data(&args.pos[0])?.chunks(5552) {
        for x in chunk {
            a += *x as u32;
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    Ok((b << 16 | a).into())
}

fn compressor(level: i64, bits: i64) -> R<Compress> {
    let level = if level < 0 { 6 } else { level as u32 };
    if level > 9 {
        return raise(T::ZlibError, "Bad compression level");
    }
    let level = Compression::new(level);
    Ok(match bits {
        -15..=-9 => Compress::new_with_window_bits(level, false, -bits as u8),
        9..=15 => Compress::new_with_window_bits(level, true, bits as u8),
        25..=31 => Compress::new_gzip(level, (bits - 16) as u8),
        _ => return raise(T::ValueError, "Invalid initialization option"),
    })
}

fn squeeze(c: &mut Compress, mut input: &[u8], flush: FlushCompress) -> R<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(input.len() / 2 + 64);
    loop {
        out.reserve(4096);
        let before = c.total_in();
        let status = c
            .compress_vec(input, &mut out, flush)
            .map_err(|e| exc(T::ZlibError, format!("Error -2 while compressing data: {e}")))?;
        input = &input[(c.total_in() - before) as usize..];
        match (flush, status) {
            (FlushCompress::Finish, Status::StreamEnd) => return Ok(out),
            (FlushCompress::Finish, _) => {}
            _ if input.is_empty() && out.len() < out.capacity() => return Ok(out),
            _ => {}
        }
    }
}

pub fn compress(args: Args) -> R {
    let [d, level, bits] = args.bind("compress", ["data", "level", "wbits"], 1)?;
    let int = |v: &Val, d: i64| if matches!(v, Val::Unbound) { Ok(d) } else { index_of(v) };
    let mut c = compressor(int(&level, -1)?, int(&bits, 15)?)?;
    squeeze(&mut c, &data(&d)?, FlushCompress::Finish).map(Val::bytes)
}

enum Wrap {
    Set(Decompress),
    /// `wbits` + 32: decided by the first two bytes.
    Look(u8),
}

fn decompressor(bits: i64) -> R<Wrap> {
    Ok(Wrap::Set(match bits {
        -15..=-8 => Decompress::new_with_window_bits(false, -bits as u8),
        0 => Decompress::new(true),
        8..=15 => Decompress::new_with_window_bits(true, bits as u8),
        24..=31 => Decompress::new_gzip((bits - 16) as u8),
        40..=47 => return Ok(Wrap::Look((bits - 32) as u8)),
        _ => return raise(T::ValueError, "Invalid initialization option"),
    }))
}

impl Wrap {
    fn get(&mut self, input: &[u8]) -> &mut Decompress {
        if let Wrap::Look(bits) = *self {
            *self = Wrap::Set(if input.starts_with(&[0x1f]) {
                Decompress::new_gzip(bits)
            } else {
                Decompress::new_with_window_bits(true, bits)
            });
        }
        match self {
            Wrap::Set(d) => d,
            Wrap::Look(_) => unreachable!("set above"),
        }
    }
}

/// The output, how much of the input was used, and whether the stream ended.
fn expand(d: &mut Decompress, input: &[u8], most: usize) -> R<(Vec<u8>, usize, bool)> {
    let mut out = Vec::new();
    let mut used = 0;
    loop {
        if out.len() >= most {
            return Ok((out, used, false));
        }
        out.reserve_exact((input.len() * 2).clamp(1024, 1 << 24).max(out.len() / 2).min(most - out.len()));
        let (i, o) = (d.total_in(), out.len());
        let status = match d.decompress_vec(&input[used..], &mut out, FlushDecompress::Sync) {
            Ok(s) => s,
            Err(e) if e.needs_dictionary().is_some() => return raise(T::ZlibError, "Error 2 while decompressing data"),
            Err(e) => {
                return raise(
                    T::ZlibError,
                    match e.message() {
                        Some(m) => format!("Error -3 while decompressing data: {m}"),
                        None => "Error -3 while decompressing data".into(),
                    },
                );
            }
        };
        used += (d.total_in() - i) as usize;
        match status {
            Status::StreamEnd => return Ok((out, used, true)),
            _ if out.len() == o && used >= input.len() => return Ok((out, used, false)),
            Status::BufError if out.len() == o => return Ok((out, used, false)),
            _ => {}
        }
    }
}

pub fn decompress(args: Args) -> R {
    let [d, bits, _] = args.bind("decompress", ["data", "wbits", "bufsize"], 1)?;
    let input = data(&d)?;
    let mut w = decompressor(if matches!(bits, Val::Unbound) { 15 } else { index_of(&bits)? })?;
    let (out, _, end) = expand(w.get(&input), &input, usize::MAX)?;
    if !end {
        return raise(T::ZlibError, "Error -5 while decompressing data: incomplete or truncated stream");
    }
    Ok(Val::bytes(out))
}

struct Deflater(RefCell<Compress>);

impl Native for Deflater {
    fn class(&self) -> Rc<Class> {
        thread_class!("Compress", "zlib")
    }
    fn methods(&self) -> &'static [&'static str] {
        &["compress", "flush"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let mut c = self.0.borrow_mut();
        Ok(Some(match name {
            S::compress => Val::bytes(squeeze(&mut c, &data(&args.pos[0])?, FlushCompress::None)?),
            S::flush => {
                let how = match args.pos.first().map_or(Ok(4), index_of)? {
                    0 => return Ok(Some(Val::bytes([]))),
                    2 => FlushCompress::Sync,
                    3 => FlushCompress::Full,
                    _ => FlushCompress::Finish,
                };
                Val::bytes(squeeze(&mut c, &[], how)?)
            }
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok("<zlib.Compress object at 0x7f0000000000>".into())
    }
}

pub fn compressobj(args: Args) -> R {
    let [level, _, bits, ..] =
        args.bind("compressobj", ["level", "method", "wbits", "memLevel", "strategy", "zdict"], 0)?;
    let int = |v: &Val, d: i64| if matches!(v, Val::Unbound) { Ok(d) } else { index_of(v) };
    Ok(Val::native(Deflater(RefCell::new(compressor(int(&level, -1)?, int(&bits, 15)?)?))))
}

struct Inflater {
    state: RefCell<Wrap>,
    unused: RefCell<Val>,
    tail: RefCell<Val>,
    end: Cell<bool>,
}

impl Inflater {
    fn feed(&self, input: &[u8], most: usize) -> R {
        if self.end.get() {
            let all = [&buffer(&self.unused.borrow()).unwrap_or_default()[..], input].concat();
            *self.unused.borrow_mut() = Val::bytes(all);
            return Ok(Val::bytes([]));
        }
        if input.is_empty() {
            return Ok(Val::bytes([]));
        }
        let (out, used, end) = expand(self.state.borrow_mut().get(input), input, most)?;
        let rest = Val::bytes(&input[used..]);
        self.end.set(end);
        if end {
            *self.unused.borrow_mut() = rest;
            *self.tail.borrow_mut() = Val::bytes([]);
        } else {
            *self.tail.borrow_mut() = rest;
        }
        Ok(Val::bytes(out))
    }
}

impl Native for Inflater {
    fn class(&self) -> Rc<Class> {
        thread_class!("Decompress", "zlib")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::unused_data => Some(self.unused.borrow().clone()),
            S::unconsumed_tail => Some(self.tail.borrow().clone()),
            S::eof => Some(Val::Bool(self.end.get())),
            _ => None,
        })
    }
    fn methods(&self) -> &'static [&'static str] {
        &["decompress", "flush"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(Some(match name {
            S::decompress => {
                let [d, most] = std::mem::take(args).bind("decompress", ["data", "max_length"], 1)?;
                let most = if matches!(most, Val::Unbound) { 0 } else { index_of(&most)? };
                if most < 0 {
                    return raise(T::ValueError, "max_length must be non-negative");
                }
                self.feed(&data(&d)?, if most == 0 { usize::MAX } else { most as usize })?
            }
            S::flush => {
                let rest = self.tail.borrow().clone();
                self.feed(&data(&rest)?, usize::MAX)?
            }
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok("<zlib.Decompress object at 0x7f0000000000>".into())
    }
}

pub fn decompressobj(args: Args) -> R {
    let [bits, _] = args.bind("decompressobj", ["wbits", "zdict"], 0)?;
    let w = decompressor(if matches!(bits, Val::Unbound) { 15 } else { index_of(&bits)? })?;
    Ok(Val::native(Inflater {
        state: RefCell::new(w),
        unused: RefCell::new(Val::bytes([])),
        tail: RefCell::new(Val::bytes([])),
        end: Cell::new(false),
    }))
}

native_module!("zlib"; crc32, adler32, compress, decompress, compressobj, decompressobj;
    error = tval(T::ZlibError), MAX_WBITS = Val::Int(15), DEFLATED = Val::Int(8), DEF_MEM_LEVEL = Val::Int(8), Z_DEFAULT_COMPRESSION = Val::Int(-1),
    Z_BEST_COMPRESSION = Val::Int(9), Z_BEST_SPEED = Val::Int(1), Z_NO_COMPRESSION = Val::Int(0), Z_FINISH = Val::Int(4), Z_SYNC_FLUSH = Val::Int(2),
    Z_FULL_FLUSH = Val::Int(3), Z_NO_FLUSH = Val::Int(0), Z_DEFAULT_STRATEGY = Val::Int(0), ZLIB_VERSION = Val::str("1.4"));
