//! Encodings of text, and the small codecs of `codecs`, `base64` and `binascii`.

use crate::*;

/// The name an encoding goes by here.
pub fn normalized(name: &str) -> String {
    let n: String =
        name.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    match n.trim_matches('-') {
        "utf8" | "locale" | "u8" | "utf" | "cp65001" => "utf-8",
        "utf8-sig" | "utf-8-bom" => "utf-8-sig",
        "latin1" | "latin-1" | "latin" | "l1" | "iso8859-1" | "iso-8859-1" | "8859" | "cp819" | "iso8859" => "latin-1",
        "us-ascii" | "646" | "ansi-x3-4-1968" => "ascii",
        "utf16" | "u16" => "utf-16",
        "utf-16le" | "utf16le" => "utf-16-le",
        "utf-16be" | "utf16be" => "utf-16-be",
        "utf32" | "u32" => "utf-32",
        "utf-32le" => "utf-32-le",
        "utf-32be" => "utf-32-be",
        n => return n.to_string(),
    }
    .to_string()
}

fn unicode_error(decode: bool, codec: &str, data: Val, from: usize, to: usize, reason: &str) -> Exc {
    let args = Args::from([Val::str(codec), data, from.into(), to.into(), Val::str(reason)]);
    let t = if decode { T::UnicodeDecodeError } else { T::UnicodeEncodeError };
    match construct(t, args) {
        Ok(v) => raised(v),
        Err(e) => e,
    }
}

fn unknown<V>(name: &str) -> R<V> {
    raise(T::LookupError, format!("unknown encoding: {name}"))
}

pub fn encode(s: &Str, encoding: &str, errors: &str) -> R<Vec<u8>> {
    let enc = normalized(encoding);
    let chars: Vec<char> = if s.is_ascii() { vec![] } else { s.chars().collect() };
    // What to write for characters that do not fit; strict errors name the whole run.
    let replaced = |i: usize, fits: &dyn Fn(char) -> bool, whole: bool, reason: &str| -> R<Vec<u8>> {
        let n = text::code(chars[i]);
        Ok(match errors {
            "ignore" => vec![],
            "replace" => vec![b'?'],
            "xmlcharrefreplace" => format!("&#{n};").into_bytes(),
            "backslashreplace" => if n < 256 {
                format!("\\x{n:02x}")
            } else if n < 65536 {
                format!("\\u{n:04x}")
            } else {
                format!("\\U{n:08x}")
            }
            .into_bytes(),
            "surrogateescape" if (0xdc80..=0xdcff).contains(&n) => vec![(n - 0xdc00) as u8],
            _ => {
                let end =
                    if whole { chars[i..].iter().position(|c| fits(*c)).map_or(chars.len(), |n| i + n) } else { i + 1 };
                let codec = match &*enc {
                    "utf-8-sig" => "utf-8",
                    e if single_byte(e).is_some() && !matches!(e, "ascii" | "latin-1") => "charmap",
                    e => e,
                };
                return Err(unicode_error(false, codec, Val::Str(s.clone()), i, end, reason));
            }
        })
    };
    let plain = |c: char| !text::is_surrogate(c);
    let mut out = Vec::with_capacity(s.len());
    match &*enc {
        "utf-8" | "utf-8-sig" => {
            if enc == "utf-8-sig" {
                out.extend([0xEF, 0xBB, 0xBF]);
            }
            if s.is_ascii() || chars.iter().all(|c| plain(*c)) {
                out.extend(s.bytes());
                return Ok(out);
            }
            for (i, c) in chars.iter().enumerate() {
                if plain(*c) {
                    out.extend(c.encode_utf8(&mut [0; 4]).bytes());
                } else if errors == "surrogatepass" {
                    let n = text::code(*c);
                    out.extend([0xE0 | (n >> 12) as u8, 0x80 | (n >> 6 & 63) as u8, 0x80 | (n & 63) as u8]);
                } else {
                    out.extend(replaced(i, &plain, true, "surrogates not allowed")?);
                }
            }
        }
        "ascii" | "latin-1" => {
            let top = if enc == "ascii" { 128 } else { 256 };
            if s.is_ascii() {
                return Ok(s.as_bytes().to_vec());
            }
            for (i, c) in chars.iter().enumerate() {
                if (*c as u32) < top {
                    out.push(*c as u8)
                } else {
                    out.extend(replaced(i, &|c| (c as u32) < top, true, &format!("ordinal not in range({top})"))?)
                }
            }
        }
        "utf-16" | "utf-16-le" | "utf-16-be" | "utf-32" | "utf-32-le" | "utf-32-be" => {
            let (wide, big_end) = (enc.starts_with("utf-32"), enc.ends_with("be"));
            match &*enc {
                "utf-16" => out.extend([0xFF, 0xFE]),
                "utf-32" => out.extend([0xFF, 0xFE, 0, 0]),
                _ => {}
            }
            let mut put = |code: u32| {
                let mut unit = |u: u32| match (wide, big_end) {
                    (true, true) => out.extend(u.to_be_bytes()),
                    (true, false) => out.extend(u.to_le_bytes()),
                    (false, true) => out.extend((u as u16).to_be_bytes()),
                    (false, false) => out.extend((u as u16).to_le_bytes()),
                };
                if wide || code < 0x10000 {
                    unit(code);
                } else {
                    unit(0xD800 + ((code - 0x10000) >> 10));
                    unit(0xDC00 + ((code - 0x10000) & 0x3FF));
                }
            };
            for (i, c) in s.chars().enumerate() {
                if plain(c) || errors == "surrogatepass" {
                    put(text::code(c));
                } else {
                    replaced(i, &plain, false, "surrogates not allowed")?.iter().for_each(|b| put(*b as u32));
                }
            }
        }
        _ => {
            let Some(table) = single_byte(&enc) else { return legacy_encode(s, encoding, &enc, errors) };
            let find = |c: char| table.iter().position(|t| *t == Some(c));
            for (i, c) in s.chars().enumerate() {
                match find(c) {
                    Some(b) => out.push(b as u8),
                    None if chars.is_empty() => return raise(T::ValueError, "an encoding without ASCII"),
                    None => out.extend(replaced(i, &|c| find(c).is_some(), true, "character maps to <undefined>")?),
                }
            }
        }
    }
    Ok(out)
}

/// The 256 characters of a one-byte encoding.
fn single_byte(name: &str) -> Option<&'static [Option<char>; 256]> {
    unidata::SINGLE_BYTE.iter().find(|(names, _)| names.contains(&name)).map(|(_, t)| t)
}

fn legacy(name: &str) -> Option<&'static encoding_rs::Encoding> {
    encoding_rs::Encoding::for_label(match name {
        "gbk" | "gb2312" | "cp936" | "936" | "gb18030" => name.as_bytes(),
        "cp932" | "ms932" | "shift-jis" | "sjis" | "s-jis" => b"shift_jis",
        "cp949" | "euc-kr" | "euckr" | "uhc" => b"euc-kr",
        "big5" | "cp950" | "big5-tw" => b"big5",
        "euc-jp" | "eucjp" | "ujis" => b"euc-jp",
        "iso2022-jp" | "iso-2022-jp" => b"iso-2022-jp",
        _ => return None,
    })
}

fn legacy_encode(s: &Str, asked: &str, enc: &str, errors: &str) -> R<Vec<u8>> {
    let Some(e) = legacy(enc) else { return unknown(asked) };
    let mut out = vec![];
    for (i, c) in s.chars().enumerate() {
        let one = c.encode_utf8(&mut [0; 4]).to_string();
        let (data, _, bad) = e.encode(&one);
        if !bad {
            out.extend_from_slice(&data);
        } else {
            match errors {
                "ignore" => {}
                "replace" => out.push(b'?'),
                _ => {
                    return Err(unicode_error(false, enc, Val::Str(s.clone()), i, i + 1, "illegal multibyte sequence"));
                }
            }
        }
    }
    Ok(out)
}

pub fn decode(data: &[u8], encoding: &str, errors: &str) -> R<String> {
    let enc = normalized(encoding);
    let bad = |out: &mut String, from: usize, to: usize, reason: &str| -> R<()> {
        match errors {
            "ignore" => {}
            "replace" => out.push('\u{fffd}'),
            "backslashreplace" => data[from..to].iter().for_each(|b| out.push_str(&format!("\\x{b:02x}"))),
            "surrogateescape" => data[from..to].iter().for_each(|b| out.extend(text::chr(0xdc00 + *b as u32))),
            _ => {
                return Err(unicode_error(
                    true,
                    if enc == "utf-8-sig" { "utf-8" } else { &enc },
                    Val::bytes(data),
                    from,
                    to,
                    reason,
                ));
            }
        }
        Ok(())
    };
    let mut out = String::with_capacity(data.len());
    match &*enc {
        "utf-8" | "utf-8-sig" => {
            let mut at = if enc == "utf-8-sig" && data.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
            while at < data.len() {
                match std::str::from_utf8(&data[at..]) {
                    Ok(s) => {
                        out.push_str(s);
                        break;
                    }
                    Err(e) => {
                        let ok = at + e.valid_up_to();
                        // SAFETY: `from_utf8` checked this part.
                        out.push_str(unsafe { std::str::from_utf8_unchecked(&data[at..ok]) });
                        let b = data[ok];
                        if errors == "surrogatepass"
                            && b == 0xED
                            && data.len() >= ok + 3
                            && (0xA0..0xC0).contains(&data[ok + 1])
                            && data[ok + 2] & 0xC0 == 0x80
                        {
                            let n = 0xD000 | (data[ok + 1] as u32 & 63) << 6 | data[ok + 2] as u32 & 63;
                            out.extend(text::chr(n));
                            at = ok + 3;
                            continue;
                        }
                        let (n, reason) = match e.error_len() {
                            None => (data.len() - ok, "unexpected end of data"),
                            Some(n) => (
                                n,
                                if n == 1 && !(0xC2..0xF5).contains(&b) {
                                    "invalid start byte"
                                } else {
                                    "invalid continuation byte"
                                },
                            ),
                        };
                        bad(&mut out, ok, ok + n, reason)?;
                        at = ok + n;
                    }
                }
            }
        }
        "ascii" => {
            for (i, b) in data.iter().enumerate() {
                if b.is_ascii() { out.push(*b as char) } else { bad(&mut out, i, i + 1, "ordinal not in range(128)")? }
            }
        }
        "latin-1" => out.extend(data.iter().map(|b| *b as char)),
        "utf-16" | "utf-16-le" | "utf-16-be" => {
            let (mut at, mut big_end) = (0, enc == "utf-16-be");
            if enc == "utf-16" && data.len() >= 2 {
                match data[..2] {
                    [0xFF, 0xFE] => at = 2,
                    [0xFE, 0xFF] => (at, big_end) = (2, true),
                    _ => {}
                }
            }
            let unit = |i: usize| if big_end { u16::from_be_bytes([data[i], data[i + 1]]) } else { u16::from_le_bytes([data[i], data[i + 1]]) } as u32;
            while at < data.len() {
                if at + 1 >= data.len() {
                    bad(&mut out, at, data.len(), "truncated data")?;
                    break;
                }
                let u = unit(at);
                match u {
                    0xD800..0xDC00 => {
                        if at + 3 >= data.len() {
                            bad(&mut out, at, data.len(), "unexpected end of data")?;
                            break;
                        }
                        let v = unit(at + 2);
                        if (0xDC00..0xE000).contains(&v) {
                            out.extend(char::from_u32(0x10000 + ((u - 0xD800) << 10) + (v - 0xDC00)));
                            at += 4;
                        } else {
                            if errors == "surrogatepass" {
                                out.extend(text::chr(u))
                            } else {
                                bad(&mut out, at, at + 2, "illegal UTF-16 surrogate")?
                            }
                            at += 2;
                        }
                    }
                    0xDC00..0xE000 => {
                        if errors == "surrogatepass" {
                            out.extend(text::chr(u))
                        } else {
                            bad(&mut out, at, at + 2, "illegal encoding")?
                        }
                        at += 2;
                    }
                    u => {
                        out.extend(char::from_u32(u));
                        at += 2;
                    }
                }
            }
        }
        "utf-32" | "utf-32-le" | "utf-32-be" => {
            let (mut at, mut big_end) = (0, enc == "utf-32-be");
            if enc == "utf-32" {
                if data.starts_with(&[0xFF, 0xFE, 0, 0]) {
                    at = 4;
                } else if data.starts_with(&[0, 0, 0xFE, 0xFF]) {
                    (at, big_end) = (4, true);
                }
            }
            while at < data.len() {
                let Some(b) = data[at..].first_chunk::<4>() else {
                    bad(&mut out, at, data.len(), "truncated data")?;
                    break;
                };
                let n = if big_end { u32::from_be_bytes(*b) } else { u32::from_le_bytes(*b) };
                match char::from_u32(n) {
                    Some(c) => out.push(c),
                    None => bad(&mut out, at, at + 4, "code point not in range(0x110000)")?,
                }
                at += 4;
            }
        }
        _ => {
            if let Some(table) = single_byte(&enc) {
                for (i, b) in data.iter().enumerate() {
                    match table[*b as usize] {
                        Some(c) => out.push(c),
                        None => bad(&mut out, i, i + 1, "character maps to <undefined>")?,
                    }
                }
                return Ok(out);
            }
            let Some(e) = legacy(&enc) else { return unknown(encoding) };
            let (t, had_errors) = e.decode_without_bom_handling(data);
            if had_errors && !matches!(errors, "replace" | "ignore") {
                return Err(unicode_error(true, &enc, Val::bytes(data), 0, 1, "illegal multibyte sequence"));
            }
            if errors == "ignore" { out.extend(t.chars().filter(|c| *c != '\u{fffd}')) } else { out.push_str(&t) }
        }
    }
    Ok(out)
}

pub fn from_hex(s: &str) -> R<Vec<u8>> {
    let b: Vec<u8> = s.bytes().collect();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let digit = |i: usize| b.get(i).and_then(|c| (*c as char).to_digit(16));
        match (digit(i), digit(i + 1)) {
            (Some(x), Some(y)) => out.push((x * 16 + y) as u8),
            (x, _) => {
                return raise(
                    T::ValueError,
                    format!(
                        "non-hexadecimal number found in fromhex() arg at position {}",
                        if x.is_some() { i + 1 } else { i }
                    ),
                );
            }
        }
        i += 2;
    }
    Ok(out)
}

pub fn float_hex(f: f64) -> String {
    if !f.is_finite() {
        return pyext::float_repr(f);
    }
    let sign = if f.is_sign_negative() { "-" } else { "" };
    if f == 0.0 {
        return format!("{sign}0x0.0p+0");
    }
    let bits = f.to_bits();
    let (e, m) = ((bits >> 52 & 0x7ff) as i64, bits & ((1 << 52) - 1));
    let (lead, e) = if e == 0 { (0, -1022) } else { (1, e - 1023) };
    format!("{sign}0x{lead}.{m:013x}p{e:+}")
}

pub fn float_from_hex(s: &str) -> R {
    let bad = || raise(T::ValueError, "invalid hexadecimal floating-point string");
    let t = s.trim().to_ascii_lowercase();
    let (sign, t) = t.strip_prefix('-').map_or((1.0, t.strip_prefix('+').unwrap_or(&t)), |r| (-1.0, r));
    if let "inf" | "infinity" | "nan" = t {
        return Ok(Val::Float(sign * if t == "nan" { f64::NAN } else { f64::INFINITY }));
    }
    let t = t.strip_prefix("0x").unwrap_or(t);
    let (m, e) = t.split_once('p').unwrap_or((t, "0"));
    let (whole, part) = m.split_once('.').unwrap_or((m, ""));
    let Ok(e) = e.parse::<i32>() else { return bad() };
    let mut v = 0f64;
    for c in whole.chars().chain(part.chars()) {
        let Some(d) = c.to_digit(16) else { return bad() };
        v = v * 16.0 + d as f64;
    }
    Ok(Val::Float(sign * v * 2f64.powi(e - 4 * part.len() as i32)))
}

fn data_of(v: &Val) -> R<Vec<u8>> {
    match (buffer(v), v) {
        (Some(b), _) => Ok(b.into_owned()),
        (_, Val::Str(s)) if s.is_ascii() => Ok(s.as_bytes().to_vec()),
        (_, Val::Str(_)) => raise(T::ValueError, "string argument should contain only ASCII characters"),
        _ => raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(v))),
    }
}

pub fn to_base64(data: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { SET[(n >> (18 - 6 * i) & 63) as usize] } else { b'=' });
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

/// `binascii.a2b_base64`
pub fn from_base64(data: &[u8], strict: bool) -> R<Vec<u8>> {
    let bad = |m: &str| raise(T::BinasciiError, m);
    let (mut out, mut quad, mut left, mut pads, mut chars) = (vec![], 0usize, 0u32, 0usize, 0usize);
    if strict && data.first() == Some(&b'=') {
        return bad("Leading padding not allowed");
    }
    for (i, &b) in data.iter().enumerate() {
        if b == b'=' {
            pads += 1;
            if quad >= 2 && quad + pads >= 4 {
                if strict && i + 1 < data.len() {
                    return bad("Excess data after padding");
                }
                return Ok(out);
            }
            continue;
        }
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ if strict => return bad("Only base64 data is allowed"),
            _ => continue,
        } as u32;
        if strict && pads > 0 {
            return bad("Discontinuous padding not allowed");
        }
        pads = 0;
        chars += 1;
        match quad {
            0 => left = v,
            1 => {
                out.push((left << 2 | v >> 4) as u8);
                left = v & 15;
            }
            2 => {
                out.push((left << 4 | v >> 2) as u8);
                left = v & 3;
            }
            _ => {
                out.push((left << 6 | v) as u8);
                left = 0;
            }
        }
        quad = (quad + 1) % 4;
    }
    match quad {
        0 => Ok(out),
        1 => bad(&format!(
            "Invalid base64-encoded string: number of data characters ({chars}) cannot be 1 more than a multiple of 4"
        )),
        _ => bad("Incorrect padding"),
    }
}

pub fn lookup(args: Args) -> R {
    let name = str(&args.pos[0])?;
    encode(&Str::new("a"), &name, "strict")?;
    let mut d = Dict::new();
    d.insert("name".into(), Val::str(normalized(&name)))?;
    Ok(namespace(d))
}

/// `codecs.encode` and `codecs.decode`
pub fn encode_(args: Args) -> R {
    let [v, enc, errors] = args.bind("encode", ["obj", "encoding", "errors"], 1)?;
    let or = |v: &Val, d: &str| if matches!(v, Val::Unbound) { Ok(Str::new(d)) } else { str(v) };
    encode(&str(&v)?, &or(&enc, "utf-8")?, &or(&errors, "strict")?).map(Val::bytes)
}

pub fn decode_(args: Args) -> R {
    let [v, enc, errors] = args.bind("decode", ["obj", "encoding", "errors"], 1)?;
    let or = |v: &Val, d: &str| if matches!(v, Val::Unbound) { Ok(Str::new(d)) } else { str(v) };
    decode(&data_of(&v)?, &or(&enc, "utf-8")?, &or(&errors, "strict")?).map(Val::str)
}

native_module!("codecs"; lookup, encode_ as encode, decode_ as decode;
    BOM_UTF8 = Val::bytes([0xEF, 0xBB, 0xBF]), BOM_UTF16_LE = Val::bytes([0xFF, 0xFE]), BOM_UTF16_BE = Val::bytes([0xFE, 0xFF]),
    BOM_UTF32_LE = Val::bytes([0xFF, 0xFE, 0, 0]), BOM_UTF32_BE = Val::bytes([0, 0, 0xFE, 0xFF]));

pub mod base64 {
    use super::*;

    pub fn b64encode(args: Args) -> R {
        Ok(Val::bytes(to_base64(&data_of(&args.pos[0])?)))
    }

    pub fn urlsafe_b64encode(args: Args) -> R {
        Ok(Val::bytes(to_base64(&data_of(&args.pos[0])?).replace('+', "-").replace('/', "_")))
    }

    pub fn b64decode(args: Args) -> R {
        let [s, _, validate] = args.bind("b64decode", ["s", "altchars", "validate"], 1)?;
        let strict = !matches!(validate, Val::Unbound) && truthy(&validate)?;
        from_base64(&data_of(&s)?, strict).map(Val::bytes)
    }

    pub fn a85decode(args: Args) -> R {
        let mut args = args;
        let adobe = args.take(S::adobe).map_or(Ok(false), |v| truthy(&v))?;
        let data = data_of(&args.pos[0])?;
        let mut b = &data[..];
        if adobe {
            let Some(r) = b.strip_suffix(b"~>") else {
                return raise(T::ValueError, "Ascii85 encoded byte sequences must end with b'~>'");
            };
            b = r.strip_prefix(b"<~").unwrap_or(r);
        }
        let (mut out, mut group) = (vec![], vec![]);
        for &c in b.iter().chain(b"uuuu") {
            match c {
                b'!'..=b'u' => {
                    group.push(c);
                    if group.len() == 5 {
                        let n = group.iter().fold(0u64, |a, c| a * 85 + (*c - 33) as u64);
                        let Ok(n) = u32::try_from(n) else { return raise(T::ValueError, "Ascii85 overflow") };
                        out.extend(n.to_be_bytes());
                        group.clear();
                    }
                }
                b'z' if group.is_empty() => out.extend([0; 4]),
                b'z' => return raise(T::ValueError, "z inside Ascii85 5-tuple"),
                b' ' | b'\t' | b'\n' | b'\r' | 0x0b => {}
                c => return raise(T::ValueError, format!("Non-Ascii85 digit found: {}", c as char)),
            }
        }
        // The added digits complete a last short group.
        out.truncate(out.len() - (4 - group.len()));
        Ok(Val::bytes(out))
    }

    native_module!("base64"; b64encode, b64decode, urlsafe_b64encode, a85decode);
}

pub mod binascii {
    use super::*;

    pub fn hexlify(args: Args) -> R {
        Ok(Val::bytes(data_of(&args.pos[0])?.iter().map(|b| format!("{b:02x}")).collect::<String>()))
    }

    pub fn unhexlify(args: Args) -> R {
        from_hex(&String::from_utf8_lossy(&data_of(&args.pos[0])?))
            .map(Val::bytes)
            .map_err(|_| exc(T::BinasciiError, "Non-hexadecimal digit found"))
    }

    pub fn a2b_base64(args: Args) -> R {
        from_base64(&data_of(&args.pos[0])?, false).map(Val::bytes)
    }

    pub fn crc32(args: Args) -> R {
        zlib::crc32(args)
    }

    native_module!("binascii"; hexlify, unhexlify, a2b_base64, crc32; Error = tval(T::BinasciiError));
}
