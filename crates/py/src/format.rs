//! `format`, f-strings, `str.format` and `%`.

use crate::*;
pub use pyext::float_repr;
use pyext::str_repr;

/// `repr(v)`
pub fn repr(v: &Val) -> R<Str> {
    let mut out = String::new();
    write_repr(&mut out, v, 0)?;
    Ok(Str::new(out))
}

fn list_of(out: &mut String, items: &[Val], depth: usize) -> R<()> {
    for (i, v) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        write_repr(out, v, depth)?;
    }
    Ok(())
}

pub fn bytes_repr(b: &[u8]) -> String {
    let quote = if b.contains(&b'\'') && !b.contains(&b'"') { '"' } else { '\'' };
    let mut out = String::from("b");
    out.push(quote);
    for &c in b {
        match c {
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            c if c as char == quote => out.extend(['\\', quote]),
            0x20..0x7f => out.push(c as char),
            c => out.push_str(&format!("\\x{c:02x}")),
        }
    }
    out.push(quote);
    out
}

/// `str_repr` shows a stored surrogate as the character that stands for it.
fn surrogates_shown(shown: String, s: &str) -> String {
    if !s.chars().any(text::is_surrogate) {
        return shown;
    }
    let mut out = String::with_capacity(shown.len());
    let mut rest = &*shown;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let code = rest
            .strip_prefix("\\U")
            .and_then(|r| r.get(..8))
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .and_then(char::from_u32);
        match code.filter(|c| text::is_surrogate(*c)) {
            Some(c) => {
                out.push_str(&format!("\\u{:04x}", text::code(c)));
                rest = &rest[10..];
            }
            None => {
                let two = rest.char_indices().nth(2).map_or(rest.len(), |(i, _)| i);
                out.push_str(&rest[..two]);
                rest = &rest[two..];
            }
        }
    }
    out + rest
}

fn write_repr(out: &mut String, v: &Val, depth: usize) -> R<()> {
    if depth > 200 {
        return raise(T::RecursionError, "maximum recursion depth exceeded while getting the repr of an object");
    }
    let depth = depth + 1;
    match v {
        Val::Unbound => out.push_str("<unbound>"),
        Val::None => out.push_str("None"),
        Val::Bool(b) => out.push_str(if *b { "True" } else { "False" }),
        Val::Int(i) => out.push_str(&i.to_string()),
        Val::Big(b) => out.push_str(&b.to_string()),
        Val::Float(f) => out.push_str(&float_repr(*f)),
        Val::Str(s) => out.push_str(&if s.is_ascii() { str_repr(s) } else { surrogates_shown(str_repr(s), s) }),
        Val::Bytes(b) => out.push_str(&bytes_repr(b)),
        Val::ByteArray(b) => out.push_str(&format!("bytearray({})", bytes_repr(&b.borrow()))),
        Val::Tuple(t) => {
            out.push('(');
            list_of(out, t, depth)?;
            out.push_str(if t.len() == 1 { ",)" } else { ")" });
        }
        Val::List(l) => {
            out.push('[');
            list_of(out, &l.borrow().clone(), depth)?;
            out.push(']');
        }
        Val::Dict(d) => {
            let close = match &d.kind {
                DictKind::Plain => "",
                DictKind::Ordered => {
                    out.push_str("OrderedDict(");
                    if d.map.borrow().is_empty() {
                        out.push(')');
                        return Ok(());
                    }
                    ")"
                }
                DictKind::Counter => {
                    out.push_str("Counter(");
                    if d.map.borrow().is_empty() {
                        out.push(')');
                        return Ok(());
                    }
                    ")"
                }
                DictKind::Default(f) => {
                    out.push_str("defaultdict(");
                    let f = f.borrow().clone();
                    write_repr(out, &f, depth)?;
                    out.push_str(", ");
                    ")"
                }
            };
            out.push('{');
            let mut items: Vec<(Val, Val)> = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
            if matches!(d.kind, DictKind::Counter) {
                items = collections::most_common(items)?;
            }
            for (i, (k, v)) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_repr(out, k, depth)?;
                out.push_str(": ");
                write_repr(out, v, depth)?;
            }
            out.push('}');
            out.push_str(close);
        }
        Val::Set(s) => {
            let items: Vec<Val> = s.borrow().iter().cloned().collect();
            if items.is_empty() {
                out.push_str("set()");
            } else {
                out.push('{');
                list_of(out, &items, depth)?;
                out.push('}');
            }
        }
        Val::FrozenSet(s) => {
            let items: Vec<Val> = s.iter().cloned().collect();
            if items.is_empty() {
                out.push_str("frozenset()");
            } else {
                out.push_str("frozenset({");
                list_of(out, &items, depth)?;
                out.push_str("})");
            }
        }
        Val::Range(r) => out.push_str(&match r[2] {
            1 => format!("range({}, {})", r[0], r[1]),
            step => format!("range({}, {}, {step})", r[0], r[1]),
        }),
        Val::Slice(s) => {
            out.push_str("slice(");
            list_of(out, &s[..], depth)?;
            out.push(')');
        }
        Val::Class(c) if c.on_enum() => out.push_str(&format!("<enum '{}'>", &*c.name)),
        Val::Class(c) => out.push_str(&format!("<class '{}'>", c.full_name())),
        Val::Func(f) => out.push_str(&if f.is_builtin() {
            format!("<built-in function {}>", &*f.name())
        } else {
            format!("<function {} at 0x7f0000000000>", f.def.qualname)
        }),
        Val::Method(m) => {
            out.push_str("<bound method ");
            write_repr(out, &m.1, depth)?;
            out.push_str(" of ");
            write_repr(out, &m.0, depth)?;
            out.push('>');
        }
        Val::Iter(_) => out.push_str("<iterator object at 0x7f0000000000>"),
        Val::Module(m) => out.push_str(&format!("<module '{}'>", &*m.name)),
        Val::Ellipsis => out.push_str("Ellipsis"),
        Val::NotImplemented => out.push_str("NotImplemented"),
        Val::Native(n) => out.push_str(&n.repr()?),
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__repr__) {
                out.push_str(&*str(&call1(&f, v.clone())?)?);
            } else if o.cls.on_enum() {
                out.push_str(&enums::shown(o, true)?);
            } else if let Some(s) = dataclass::repr(v)? {
                out.push_str(&s);
            } else if o.cls.derives(T::BaseException) {
                out.push_str(&o.cls.name);
                match &*o.base.borrow() {
                    Val::Tuple(t) if t.len() == 1 => {
                        out.push('(');
                        write_repr(out, &t[0], depth)?;
                        out.push(')');
                    }
                    args => write_repr(out, args, depth)?,
                }
            } else if o.cls.payload.get().is_some() {
                write_repr(out, &v.plain(), depth)?;
            } else {
                out.push_str(&builtins::default_repr(v));
            }
        }
    }
    Ok(())
}

/// `str(v)`
pub fn str(v: &Val) -> R<Str> {
    match v {
        Val::Str(s) => Ok(s.clone()),
        Val::Native(n) => n.str().map(Str::new),
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__str__) {
                return match call1(&f, v.clone())?.plain() {
                    Val::Str(s) => Ok(s),
                    other => raise(T::TypeError, format!("__str__ returned non-string (type {})", type_name(&other))),
                };
            }
            if o.cls.on_enum() {
                return enums::shown(o, false).map(Str::new);
            }
            if o.cls.derives(T::BaseException) {
                return errors::exception_str(o).map(Str::new);
            }
            if o.cls.find(S::__repr__).is_none() && o.cls.payload.get().is_some() && o.cls.fields.borrow().is_none() {
                return str(&v.plain());
            }
            repr(v)
        }
        v => repr(v),
    }
}

#[derive(Default)]
struct Spec {
    fill: Option<char>,
    align: Option<char>,
    sign: Option<char>,
    alternate: bool,
    zero: bool,
    width: usize,
    group: Option<char>,
    precision: Option<usize>,
    kind: Option<char>,
}

fn parse_spec(spec: &str) -> R<Spec> {
    let chars: Vec<char> = spec.chars().collect();
    let (mut s, mut i) = (Spec::default(), 0);
    let is_align = |c: Option<&char>| matches!(c, Some('<' | '>' | '^' | '='));
    if is_align(chars.get(1)) {
        (s.fill, s.align, i) = (Some(chars[0]), Some(chars[1]), 2);
    } else if is_align(chars.first()) {
        (s.align, i) = (Some(chars[0]), 1);
    }
    let take = |set: &str, i: &mut usize| match chars.get(*i) {
        Some(c) if set.contains(*c) => {
            *i += 1;
            Some(*c)
        }
        _ => None,
    };
    s.sign = take("+- ", &mut i);
    take("z", &mut i);
    s.alternate = take("#", &mut i).is_some();
    s.zero = take("0", &mut i).is_some();
    let number = |i: &mut usize| -> R<Option<usize>> {
        let from = *i;
        while chars.get(*i).is_some_and(char::is_ascii_digit) {
            *i += 1;
        }
        if from == *i {
            return Ok(None);
        }
        match chars[from..*i].iter().collect::<String>().parse::<usize>() {
            Ok(n) if n < i32::MAX as usize => Ok(Some(n)),
            _ => raise(T::ValueError, "Too many decimal digits in format string"),
        }
    };
    s.width = number(&mut i)?.unwrap_or(0);
    s.group = take(",_", &mut i);
    if take(".", &mut i).is_some() {
        s.precision = match number(&mut i)? {
            Some(n) => Some(n),
            None => return raise(T::ValueError, "Format specifier missing precision"),
        };
    }
    s.kind = chars.get(i).copied();
    if chars.len() > i + 1 {
        return raise(T::ValueError, format!("Invalid format specifier '{spec}'"));
    }
    Ok(s)
}

fn padded(body: &str, width: usize, fill: char, align: char) -> String {
    let missing = width.saturating_sub(body.chars().count());
    let left = match align {
        '<' => 0,
        '^' => missing / 2,
        _ => missing,
    };
    let fill = |n| std::iter::repeat_n(fill, n);
    fill(left).chain(body.chars()).chain(fill(missing - left)).collect()
}

/// A sign, digits and the rest, with groups and padding.
fn number(s: &Spec, negative: bool, prefix: &str, digits: &str, tail: &str) -> String {
    let sign = match (negative, s.sign) {
        (true, _) => "-",
        (false, Some('+')) => "+",
        (false, Some(' ')) => " ",
        _ => "",
    };
    let (fill, align) =
        (s.fill.unwrap_or(if s.zero { '0' } else { ' ' }), s.align.unwrap_or(if s.zero { '=' } else { '>' }));
    let size = if matches!(s.kind, Some('b' | 'o' | 'x' | 'X')) { 4 } else { 3 };
    let grouped = |digits: &str| match s.group {
        None => digits.to_string(),
        Some(sep) => {
            let mut out = String::new();
            for (i, c) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i) % size == 0 {
                    out.push(sep);
                }
                out.push(c);
            }
            out
        }
    };
    if align == '=' {
        let fixed = sign.len() + prefix.len() + tail.chars().count();
        let mut body = grouped(digits);
        if s.group.is_some() && fill == '0' && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            let mut all = digits.to_string();
            while body.chars().count() + fixed < s.width {
                all.insert(0, '0');
                body = grouped(&all);
            }
        }
        let missing = s.width.saturating_sub(fixed + body.chars().count());
        return format!("{sign}{prefix}{}{body}{tail}", std::iter::repeat_n(fill, missing).collect::<String>());
    }
    padded(&format!("{sign}{prefix}{}{tail}", grouped(digits)), s.width, fill, align)
}

/// `d.ddde+xx` with a number of digits after the point.
fn exponent(x: f64, precision: usize) -> (String, i32) {
    let s = format!("{x:.precision$e}");
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    (m.to_string(), e.parse().unwrap_or(0))
}

fn shown_exponent(e: i32) -> String {
    format!("e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
}

/// `%g`: the number of significant digits decides between two forms.
pub fn general(x: f64, precision: usize, keep_zeros: bool) -> String {
    let p = precision.max(1);
    let (mantissa, e) = exponent(x, p - 1);
    let trim = |s: String| {
        if s.contains('.') && !keep_zeros { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
    };
    if (-4..p as i32).contains(&e) {
        trim(format!("{x:.*}", (p as i32 - 1 - e) as usize))
    } else {
        trim(mantissa) + &shown_exponent(e)
    }
}

fn float_format(x: f64, s: &Spec) -> R<String> {
    let kind = s.kind;
    if let Some(k) = kind.filter(|k| !"fFeEgGn%".contains(*k)) {
        return raise(T::ValueError, format!("Unknown format code '{k}' for object of type 'float'"));
    }
    let negative = x.is_sign_negative() && !x.is_nan();
    let a = x.abs();
    let upper = matches!(kind, Some('E' | 'F' | 'G'));
    let mut text = if !x.is_finite() {
        let t = if x.is_nan() { "nan" } else { "inf" };
        if kind == Some('%') { format!("{t}%") } else { t.to_string() }
    } else {
        match kind {
            Some('f' | 'F') => format!("{a:.*}", s.precision.unwrap_or(6)),
            Some('e' | 'E') => {
                let (m, e) = exponent(a, s.precision.unwrap_or(6));
                m + &shown_exponent(e)
            }
            Some('g' | 'G' | 'n') => general(a, s.precision.unwrap_or(6), s.alternate),
            Some('%') => format!("{:.*}%", s.precision.unwrap_or(6), a * 100.0),
            None => match s.precision {
                None => float_repr(a),
                Some(p) => {
                    let p = p.max(1);
                    // Like `g`, but with a digit after the point, and the
                    // exponent begins one digit earlier.
                    let (m, e) = exponent(a, p - 1);
                    let trim = |s: String| {
                        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
                    };
                    if a == 0.0 || (-4..p as i32 - 1).contains(&e) {
                        let t = trim(format!("{a:.*}", (p as i32 - 1 - e).max(0) as usize));
                        if t.contains('.') { t } else { t + ".0" }
                    } else {
                        trim(m) + &shown_exponent(e)
                    }
                }
            },
            Some(k) => return raise(T::ValueError, format!("Unknown format code '{k}' for object of type 'float'")),
        }
    };
    if upper {
        text = text.to_uppercase();
    }
    let split = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
    let (digits, tail) = text.split_at(split);
    Ok(number(s, negative, "", digits, tail))
}

/// The character of `%c`.
fn code_char(v: &Val) -> R<char> {
    match v {
        Val::Big(_) => raise(T::OverflowError, "Python int too large to convert to C long"),
        Val::Int(_) | Val::Bool(_) => {
            builtins::to_char(index_of(v)?).map_err(|_| exc(T::OverflowError, "%c arg not in range(0x110000)"))
        }
        _ => raise(T::TypeError, "%c requires int or char"),
    }
}

fn int_format(v: &Val, s: &Spec) -> R<String> {
    if s.precision.is_some() && !matches!(s.kind, Some('e' | 'E' | 'f' | 'F' | 'g' | 'G' | '%')) {
        return raise(T::ValueError, "Precision not allowed in integer format specifier");
    }
    let big = match v {
        Val::Big(b) => (**b).clone(),
        v => index_of(v)?.into(),
    };
    let negative = big.sign() == num_bigint::Sign::Minus;
    let a = big.magnitude();
    let (prefix, digits) = match s.kind {
        None | Some('d' | 'n') => ("", a.to_string()),
        Some('b') => ("0b", a.to_str_radix(2)),
        Some('o') => ("0o", a.to_str_radix(8)),
        Some('x') => ("0x", a.to_str_radix(16)),
        Some('X') => ("0X", a.to_str_radix(16).to_uppercase()),
        Some('c') => {
            return Ok(padded(&code_char(v)?.to_string(), s.width, s.fill.unwrap_or(' '), s.align.unwrap_or('<')));
        }
        Some('e' | 'E' | 'f' | 'F' | 'g' | 'G' | '%') => return float_format(builtins::to_f64(v)?, s),
        Some(k) => {
            return raise(T::ValueError, format!("Unknown format code '{k}' for object of type '{}'", type_name(v)));
        }
    };
    Ok(number(s, negative, if s.alternate { prefix } else { "" }, &digits, ""))
}

/// `format(v, spec)`
pub fn format(v: &Val, spec: &str) -> R<String> {
    match v {
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__format__) {
                return call(&f, Args::from([v.clone(), Val::str(spec)])).and_then(|r| str(&r)).map(|s| s.to_string());
            }
            if o.cls.payload.get().is_some() && !o.cls.derives(T::BaseException) {
                // Enums that derive from `str` show their name and value as `str` does.
                return if o.cls.find(S::__str__).is_some() || o.cls.on_enum() {
                    format(&Val::Str(str(v)?), spec)
                } else {
                    format(&v.plain(), spec)
                };
            }
        }
        Val::Native(n) => {
            if let Some(r) = n.call_method(v, S::__format__, &mut Args::from([Val::str(spec)]))? {
                return Ok(str(&r)?.to_string());
            }
        }
        _ => {}
    }
    if spec.is_empty() {
        return str(v).map(|s| s.to_string());
    }
    let s = parse_spec(spec)?;
    match v {
        Val::Int(_) | Val::Big(_) | Val::Bool(_) => int_format(v, &s),
        Val::Float(f) => float_format(*f, &s),
        Val::Str(t) => {
            if let Some(k) = s.kind.filter(|k| *k != 's') {
                return raise(T::ValueError, format!("Unknown format code '{k}' for object of type 'str'"));
            }
            if s.sign.is_some() {
                return raise(
                    T::ValueError,
                    if s.sign == Some(' ') {
                        "Space not allowed in string format specifier"
                    } else {
                        "Sign not allowed in string format specifier"
                    },
                );
            }
            if s.alternate {
                return raise(T::ValueError, "Alternate form (#) not allowed in string format specifier");
            }
            if let Some(g) = s.group {
                return raise(T::ValueError, format!("Cannot specify '{g}' with 's'."));
            }
            if s.align == Some('=') {
                return raise(T::ValueError, "'=' alignment not allowed in string format specifier");
            }
            let t: String = t.chars().take(s.precision.unwrap_or(usize::MAX)).collect();
            Ok(padded(&t, s.width, s.fill.unwrap_or(if s.zero { '0' } else { ' ' }), s.align.unwrap_or('<')))
        }
        _ => raise(T::TypeError, format!("unsupported format string passed to {}.__format__", type_name(v))),
    }
}

/// One piece of an f-string: `{v}`, `{v!r}`, `{v:spec}`.
pub fn piece(out: &mut String, v: &Val, conversion: char, spec: &str) -> R<()> {
    match (conversion, spec, v) {
        ('s' | ' ', "", Val::Str(s)) => out.push_str(s),
        ('r', "", v) => out.push_str(&*repr(v)?),
        (' ', spec, v) => out.push_str(&format(v, spec)?),
        (c, spec, v) => {
            let t = match c {
                'r' => repr(v)?,
                'a' => Str::new(builtins::ascii(v)?),
                _ => str(v)?,
            };
            out.push_str(&format(&Val::Str(t), spec)?);
        }
    }
    Ok(())
}

/// `template.format(...)`
pub fn format_method(template: &str, args: &[Val], kw: &[(Sym, Val)]) -> R<String> {
    let mut auto = 0;
    format_part(template, args, kw, &mut auto, 0)
}

fn format_part(template: &str, args: &[Val], kw: &[(Sym, Val)], auto: &mut usize, depth: usize) -> R<String> {
    if depth > 2 {
        return raise(T::ValueError, "Max string recursion exceeded");
    }
    let chars: Vec<char> = template.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < chars.len() {
        match (chars[i], chars.get(i + 1)) {
            ('{', Some('{')) | ('}', Some('}')) => {
                out.push(chars[i]);
                i += 2;
            }
            ('}', _) => return raise(T::ValueError, "Single '}' encountered in format string"),
            ('{', _) => {
                let (mut level, from) = (1, i + 1);
                i += 1;
                while i < chars.len() && level > 0 {
                    match chars[i] {
                        '{' => level += 1,
                        '}' => level -= 1,
                        _ => {}
                    }
                    i += 1;
                }
                if level > 0 {
                    return raise(T::ValueError, "expected '}' before end of string");
                }
                let field: String = chars[from..i - 1].iter().collect();
                let at = field
                    .char_indices()
                    .scan(0, |square, (i, c)| {
                        match c {
                            '[' => *square += 1,
                            ']' => *square -= 1,
                            _ => {}
                        }
                        Some((i, c, *square))
                    })
                    .find(|(_, c, square)| *square == 0 && matches!(c, ':' | '!'))
                    .map(|(i, ..)| i);
                let (name, rest) = field.split_at(at.unwrap_or(field.len()));
                let (conversion, spec) = match rest.strip_prefix('!') {
                    Some(r) => (r.chars().next().unwrap_or('s'), r.get(1..).unwrap_or("").trim_start_matches(':')),
                    None => (' ', rest.strip_prefix(':').unwrap_or("")),
                };
                let value = field_value(name, args, kw, auto)?;
                let spec =
                    if spec.contains('{') { format_part(spec, args, kw, auto, depth + 1)? } else { spec.to_string() };
                piece(&mut out, &value, conversion, &spec)?;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    Ok(out)
}

fn field_value(name: &str, args: &[Val], kw: &[(Sym, Val)], auto: &mut usize) -> R {
    let end = name.find(['.', '[']).unwrap_or(name.len());
    let (first, mut rest) = name.split_at(end);
    let positional = |i: usize| match args.get(i) {
        Some(v) => Ok(v.clone()),
        None => raise(T::IndexError, format!("Replacement index {i} out of range for positional args tuple")),
    };
    let mut v = if first.is_empty() {
        *auto += 1;
        positional(*auto - 1)?
    } else if let Ok(i) = first.parse::<usize>() {
        positional(i)?
    } else {
        match kw.iter().find(|(n, _)| &*n.name() == first) {
            Some((_, v)) => v.clone(),
            None => return key_error(&Val::str(first)),
        }
    };
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            let end = r.find(['.', '[']).unwrap_or(r.len());
            v = attr(&v, Sym::new(&r[..end]))?;
            rest = &r[end..];
        } else {
            let Some(end) = rest.find(']') else { return raise(T::ValueError, "Missing ']' in format string") };
            let key = &rest[1..end];
            v = getitem(&v, &key.parse::<i64>().map_or_else(|_| Val::str(key), Val::Int))?;
            rest = &rest[end + 1..];
        }
    }
    Ok(v)
}

/// `template % values`
pub fn percent(template: &str, values: &Val) -> R<String> {
    let all = match values {
        Val::Tuple(t) => t.to_vec(),
        v => vec![v.clone()],
    };
    let (mut next, mut named) = (all.iter(), false);
    let chars: Vec<char> = template.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    let few = || exc(T::TypeError, "not enough arguments for format string");
    while i < chars.len() {
        if chars[i] != '%' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        i += 1;
        let mut key = None;
        if chars.get(i) == Some(&'(') {
            let Some(end) = chars[i..].iter().position(|c| *c == ')') else {
                return raise(T::ValueError, "incomplete format key");
            };
            key = Some(chars[i + 1..i + end].iter().collect::<String>());
            named = true;
            i += end + 1;
        }
        let mut s = Spec::default();
        while let Some(c) = chars.get(i).filter(|c| "-+ #0".contains(**c)) {
            match c {
                '-' => s.align = Some('<'),
                '+' => s.sign = Some('+'),
                ' ' => s.sign = s.sign.or(Some(' ')),
                '#' => s.alternate = true,
                _ => s.zero = true,
            }
            i += 1;
        }
        let mut count = |i: &mut usize| -> R<usize> {
            if chars.get(*i) == Some(&'*') {
                *i += 1;
                return Ok(index_of(next.next().ok_or_else(few)?)?.max(0) as usize);
            }
            let from = *i;
            while chars.get(*i).is_some_and(char::is_ascii_digit) {
                *i += 1;
            }
            Ok(chars[from..*i].iter().collect::<String>().parse().unwrap_or(0))
        };
        s.width = count(&mut i)?;
        if chars.get(i) == Some(&'.') {
            i += 1;
            s.precision = Some(count(&mut i)?);
        }
        while chars.get(i).is_some_and(|c| "hlL".contains(*c)) {
            i += 1;
        }
        let Some(kind) = chars.get(i).copied() else { return raise(T::ValueError, "incomplete format") };
        i += 1;
        if kind == '%' {
            out.push('%');
            continue;
        }
        let v = match key {
            Some(k) => getitem(values, &Val::str(k))?,
            None => next.next().ok_or_else(few)?.clone(),
        };
        if s.align.is_some() {
            s.zero = false;
        }
        let text = |t: String, s: &Spec| {
            let t: String = t.chars().take(s.precision.unwrap_or(usize::MAX)).collect();
            padded(&t, s.width, ' ', s.align.unwrap_or('>'))
        };
        out.push_str(&match kind {
            's' if matches!(v, Val::Bytes(_)) => {
                text(String::from_utf8_lossy(&buffer(&v).unwrap_or_default()).into_owned(), &s)
            }
            's' => text(str(&v)?.to_string(), &s),
            'r' => text(repr(&v)?.to_string(), &s),
            'a' => text(builtins::ascii(&v)?, &s),
            'c' => match &v {
                Val::Str(t) if t.chars().nth(1).is_none() && !t.is_empty() => text(str(&v)?.to_string(), &s),
                v => text(code_char(v)?.to_string(), &s),
            },
            'd' | 'i' | 'u' | 'x' | 'X' | 'o' => {
                let n = match &v {
                    Val::Float(f) if matches!(kind, 'd' | 'i' | 'u') => builtins::float_to_int(*f)?,
                    Val::Int(_) | Val::Big(_) | Val::Bool(_) => v.clone(),
                    Val::Obj(_) | Val::Native(_) => builtins::to_int(&v)?,
                    v => {
                        let wanted = if matches!(kind, 'd' | 'i' | 'u') { "a real number" } else { "an integer" };
                        return raise(
                            T::TypeError,
                            format!("%{kind} format: {wanted} is required, not {}", type_name(v)),
                        );
                    }
                };
                s.kind = Some(if matches!(kind, 'i' | 'u') { 'd' } else { kind });
                let least = s.precision.take();
                match least {
                    None => int_format(&n, &s)?,
                    Some(p) => {
                        let plain = int_format(&n, &Spec { kind: s.kind, ..Default::default() })?;
                        let (sign, digits) = plain.strip_prefix('-').map_or(("", &*plain), |d| ("-", d));
                        padded(
                            &format!("{sign}{}{digits}", "0".repeat(p.saturating_sub(digits.len()))),
                            s.width,
                            ' ',
                            s.align.unwrap_or('>'),
                        )
                    }
                }
            }
            'e' | 'E' | 'f' | 'F' | 'g' | 'G' => {
                s.kind = Some(kind);
                float_format(builtins::to_f64(&v)?, &s)?
            }
            c => {
                return raise(
                    T::ValueError,
                    format!("unsupported format character '{c}' (0x{:x}) at index {}", c as u32, i - 1),
                );
            }
        });
    }
    if !named && next.next().is_some() && !matches!(values, Val::Dict(_)) {
        return raise(T::TypeError, "not all arguments converted during string formatting");
    }
    Ok(out)
}
