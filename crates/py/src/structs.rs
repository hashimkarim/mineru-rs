//! `struct`

use crate::*;
use std::collections::HashMap;
use std::rc::Rc;

struct Format {
    source: Str,
    big: bool,
    /// The code, how often it is there, and where it starts.
    items: Vec<(u8, usize, usize)>,
    size: usize,
    count: usize,
}

fn error<V>(message: impl Into<Box<str>>) -> R<V> {
    raise(T::StructError, message)
}

fn width(code: u8, native: bool) -> Option<usize> {
    Some(match code {
        b'x' | b'c' | b'b' | b'B' | b'?' | b's' | b'p' => 1,
        b'h' | b'H' | b'e' => 2,
        b'i' | b'I' | b'f' => 4,
        b'l' | b'L' => {
            if native {
                8
            } else {
                4
            }
        }
        b'q' | b'Q' | b'd' => 8,
        b'n' | b'N' | b'P' if native => 8,
        _ => return None,
    })
}

thread_local! {
    static FORMATS: std::cell::RefCell<HashMap<Box<str>, Rc<Format>>> = Default::default();
}

fn parsed(v: &Val) -> R<Rc<Format>> {
    let source = match v.plain() {
        Val::Str(s) => s,
        v => match buffer(&v) {
            Some(b) => Str::new(String::from_utf8_lossy(&b).into_owned()),
            None => {
                return raise(
                    T::TypeError,
                    format!("Struct() argument 1 must be a str or bytes object, not {}", type_name(&v)),
                );
            }
        },
    };
    if let Some(f) = FORMATS.with(|m| m.borrow().get(&*source).cloned()) {
        return Ok(f);
    }
    let b = source.as_bytes();
    let (native, big, mut i) = match b.first() {
        Some(b'@') => (true, false, 1),
        Some(b'=' | b'<') => (false, false, 1),
        Some(b'>' | b'!') => (false, true, 1),
        _ => (true, false, 0),
    };
    let mut f = Format { source: source.clone(), big, items: vec![], size: 0, count: 0 };
    while i < b.len() {
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let from = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let n = if from == i {
            1
        } else {
            match source[from..i].parse::<usize>() {
                Ok(n) => n,
                Err(_) => return error("total struct size too long"),
            }
        };
        let Some(&code) = b.get(i) else { return error("repeat count given without format specifier") };
        i += 1;
        let Some(w) = width(code, native) else { return error("bad char in struct format") };
        if native && !matches!(code, b'x' | b's' | b'p') {
            f.size = f.size.next_multiple_of(w);
        }
        f.items.push((code, n, f.size));
        f.size += n * w;
        f.count += match code {
            b'x' => 0,
            b's' | b'p' => 1,
            _ => n,
        };
    }
    let f = Rc::new(f);
    FORMATS.with(|m| m.borrow_mut().insert((&*source).into(), f.clone()));
    Ok(f)
}

fn half(bits: u16) -> f64 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let (e, m) = ((bits >> 10 & 31) as i32, (bits & 1023) as f64);
    sign * match e {
        0 => m * 2f64.powi(-24),
        31 if m == 0.0 => f64::INFINITY,
        31 => f64::NAN,
        e => (1.0 + m / 1024.0) * 2f64.powi(e - 15),
    }
}

impl Format {
    fn read(&self, data: &[u8]) -> Tuple {
        let mut out = Vec::with_capacity(self.count);
        for &(code, n, at) in &self.items {
            match code {
                b'x' => continue,
                b's' => {
                    out.push(Val::bytes(&data[at..at + n]));
                    continue;
                }
                b'p' => {
                    let len = if n == 0 { 0 } else { (data[at] as usize).min(n - 1) };
                    out.push(Val::bytes(if n == 0 { &[] } else { &data[at + 1..at + 1 + len] }));
                    continue;
                }
                _ => {}
            }
            let native = !matches!(self.source.as_bytes().first(), Some(b'<' | b'>' | b'!' | b'='));
            let w = width(code, native).unwrap_or(1);
            for d in data[at..at + n * w].chunks_exact(w) {
                let raw = d
                    .iter()
                    .enumerate()
                    .fold(0u64, |a, (i, b)| a | (*b as u64) << (8 * if self.big { w - 1 - i } else { i }));
                let signed = ((raw << (64 - 8 * w)) as i64) >> (64 - 8 * w);
                out.push(match code {
                    b'c' => Val::bytes(d),
                    b'?' => Val::Bool(raw != 0),
                    b'b' | b'h' | b'i' | b'l' | b'q' | b'n' => Val::Int(signed),
                    b'e' => Val::Float(half(raw as u16)),
                    b'f' => Val::Float(f32::from_bits(raw as u32) as f64),
                    b'd' => Val::Float(f64::from_bits(raw)),
                    _ => raw.into(),
                });
            }
        }
        out.into()
    }

    fn write(&self, values: &[Val]) -> R<Vec<u8>> {
        if values.len() != self.count {
            return error(format!("pack expected {} items for packing (got {})", self.count, values.len()));
        }
        let mut out = vec![0; self.size];
        let mut next = values.iter();
        let native = !matches!(self.source.as_bytes().first(), Some(b'<' | b'>' | b'!' | b'='));
        for &(code, n, at) in &self.items {
            if code == b'x' {
                continue;
            }
            if matches!(code, b's' | b'p') {
                let Some(b) = next.next().and_then(buffer) else {
                    return error(format!("argument for '{}' must be a bytes object", code as char));
                };
                if code == b's' {
                    let len = b.len().min(n);
                    out[at..at + len].copy_from_slice(&b[..len]);
                } else if n > 0 {
                    let len = b.len().min(n - 1).min(255);
                    out[at] = len as u8;
                    out[at + 1..at + 1 + len].copy_from_slice(&b[..len]);
                }
                continue;
            }
            let w = width(code, native).unwrap_or(1);
            for (i, v) in next.by_ref().take(n).enumerate() {
                let raw = match code {
                    b'c' => match buffer(v) {
                        Some(b) if b.len() == 1 => b[0] as u64,
                        _ => return error("char format requires a bytes object of length 1"),
                    },
                    b'?' => truthy(v)? as u64,
                    b'e' | b'f' | b'd' => {
                        let Ok(x) = builtins::to_f64(v) else { return error("required argument is not a float") };
                        match code {
                            b'd' => x.to_bits(),
                            b'f' => {
                                if x.is_finite() && (x as f32).is_infinite() {
                                    return raise(T::OverflowError, "float too large to pack with f format");
                                }
                                (x as f32).to_bits() as u64
                            }
                            _ => return raise(T::NotImplementedError, "packing half floats"),
                        }
                    }
                    _ => {
                        let big = match v {
                            Val::Int(i) => *i as i128,
                            Val::Bool(b) => *b as i128,
                            Val::Big(b) => num_traits::ToPrimitive::to_i128(&**b).unwrap_or(i128::MAX),
                            v => match index_of(v) {
                                Ok(i) => i as i128,
                                Err(_) => return error("required argument is not an integer"),
                            },
                        };
                        let bits = 8 * w as u32;
                        let signed = code.is_ascii_lowercase();
                        let (lo, hi) = if signed {
                            (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
                        } else {
                            (0, (1i128 << bits) - 1)
                        };
                        if !(lo..=hi).contains(&big) {
                            return error(format!("'{}' format requires {lo} <= number <= {hi}", code as char));
                        }
                        big as u64
                    }
                };
                for k in 0..w {
                    out[at + i * w + if self.big { w - 1 - k } else { k }] = (raw >> (8 * k)) as u8;
                }
            }
        }
        Ok(out)
    }

    fn unpack(&self, data: &Val) -> R {
        let Some(b) = buffer(data) else {
            return raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(data)));
        };
        if b.len() != self.size {
            return error(format!("unpack requires a buffer of {} bytes", self.size));
        }
        Ok(Val::Tuple(self.read(&b)))
    }

    fn unpack_from(&self, data: &Val, offset: i64) -> R {
        let Some(b) = buffer(data) else {
            return raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(data)));
        };
        let (len, size) = (b.len() as i64, self.size as i64);
        let mut at = offset;
        if at < 0 {
            if at + size > 0 {
                return error(format!("not enough data to unpack {size} bytes at offset {offset}"));
            }
            if at + len < 0 {
                return error(format!("offset {offset} out of range for {len}-byte buffer"));
            }
            at += len;
        }
        if len - at < size {
            return error(format!(
                "unpack_from requires a buffer of at least {} bytes for unpacking {size} bytes at offset {at} (actual buffer size is {len})",
                size + at
            ));
        }
        Ok(Val::Tuple(self.read(&b[at as usize..(at + size) as usize])))
    }

    fn pack_into(&self, target: &Val, offset: i64, values: &[Val]) -> R {
        let new = self.write(values)?;
        let Val::ByteArray(b) = target else { return raise(T::TypeError, "read-write bytes-like object expected") };
        let mut b = b.borrow_mut();
        let at = if offset < 0 { offset + b.len() as i64 } else { offset };
        if at < 0 || at as usize + new.len() > b.len() {
            return error(format!(
                "pack_into requires a buffer of at least {} bytes for packing {} bytes at offset {offset} (actual buffer size is {})",
                at + new.len() as i64,
                new.len(),
                b.len()
            ));
        }
        b[at as usize..at as usize + new.len()].copy_from_slice(&new);
        Ok(Val::None)
    }
}

fn each(f: Rc<Format>, data: &Val) -> R {
    let Some(b) = buffer(data).map(|b| b.into_owned()) else {
        return raise(T::TypeError, "a bytes-like object is required");
    };
    if f.size == 0 {
        return error("cannot iteratively unpack with a struct of length 0");
    }
    if b.len() % f.size != 0 {
        return error(format!("iterative unpacking requires a buffer of a multiple of {} bytes", f.size));
    }
    let mut at = 0;
    Ok(Val::iter(It::Fn(Box::new(move || {
        if at >= b.len() {
            return Ok(None);
        }
        at += f.size;
        Ok(Some(Val::Tuple(f.read(&b[at - f.size..at]))))
    }))))
}

pub fn calcsize(args: Args) -> R {
    Ok(parsed(&args.pos[0])?.size.into())
}
pub fn pack(args: Args) -> R {
    parsed(&args.pos[0])?.write(&args.pos[1..]).map(Val::bytes)
}
pub fn pack_into(args: Args) -> R {
    parsed(&args.pos[0])?.pack_into(&args.pos[1], index_of(&args.pos[2])?, &args.pos[3..])
}
pub fn unpack(args: Args) -> R {
    let [f, data] = args.bind("unpack", ["format", "buffer"], 2)?;
    parsed(&f)?.unpack(&data)
}
pub fn unpack_from(args: Args) -> R {
    let [f, data, offset] = args.bind("unpack_from", ["format", "buffer", "offset"], 2)?;
    parsed(&f)?.unpack_from(&data, if matches!(offset, Val::Unbound) { 0 } else { index_of(&offset)? })
}
pub fn iter_unpack(args: Args) -> R {
    each(parsed(&args.pos[0])?, &args.pos[1])
}

struct Struct(Rc<Format>);

impl Native for Struct {
    fn class(&self) -> Rc<Class> {
        thread_class!("Struct", "_struct")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::size => Some(self.0.size.into()),
            S::format => Some(Val::Str(self.0.source.clone())),
            _ => None,
        })
    }
    fn methods(&self) -> &'static [&'static str] {
        &["pack", "unpack", "unpack_from", "iter_unpack", "pack_into"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(Some(match name {
            S::pack => Val::bytes(self.0.write(&args.pos)?),
            S::unpack => self.0.unpack(&args.pos[0])?,
            S::unpack_from => {
                let [data, offset] = std::mem::take(args).bind("unpack_from", ["buffer", "offset"], 1)?;
                self.0.unpack_from(&data, if matches!(offset, Val::Unbound) { 0 } else { index_of(&offset)? })?
            }
            S::iter_unpack => each(self.0.clone(), &args.pos[0])?,
            S::pack_into => self.0.pack_into(&args.pos[0], index_of(&args.pos[1])?, &args.pos[2..])?,
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<_struct.Struct object at 0x7f{:010x}>", Rc::as_ptr(&self.0) as usize & 0xff_ffff_ffff))
    }
}

#[allow(non_snake_case)]
pub fn Struct_(args: Args) -> R {
    Ok(Val::native(Struct(parsed(&args.pos[0])?)))
}

native_module!("struct"; calcsize, pack, pack_into, unpack, unpack_from, iter_unpack, Struct_ as Struct; error = tval(T::StructError));
