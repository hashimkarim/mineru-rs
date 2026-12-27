//! `unicodedata`

use crate::*;
use unicode_normalization::UnicodeNormalization;

fn one(args: &Args) -> R<char> {
    match args.pos.first() {
        Some(Val::Str(s)) if s.count() == 1 => Ok(s.char_at(0).unwrap_or('\0')),
        Some(Val::Str(_)) => raise(T::TypeError, "need a single Unicode character as parameter"),
        v => raise(
            T::TypeError,
            format!("argument must be a unicode character, not {}", v.map_or("None".into(), type_name)),
        ),
    }
}

fn run<X: Copy>(table: &[(u32, X)], c: char) -> X {
    let at = table.partition_point(|(from, _)| *from <= text::code(c));
    table[at.max(1) - 1].1
}

pub fn category(args: Args) -> R {
    let c = one(&args)?;
    Ok(Val::str(if text::is_surrogate(c) { "Cs" } else { pyext::category(c) }))
}
pub fn east_asian_width(args: Args) -> R {
    Ok(Val::str(run(unidata::WIDTHS, one(&args)?)))
}
pub fn bidirectional(args: Args) -> R {
    Ok(Val::str(run(unidata::BIDI, one(&args)?)))
}
pub fn combining(args: Args) -> R {
    Ok(run(unidata::COMBINING, one(&args)?).into())
}

pub fn normalize(args: Args) -> R {
    let (form, s) = (str(&args.pos[0])?, str(&args.pos[1])?);
    if s.is_ascii() {
        return Ok(Val::Str(s));
    }
    Ok(Val::str(match &*form {
        "NFC" => s.nfc().collect::<String>(),
        "NFD" => s.nfd().collect(),
        "NFKC" => s.nfkc().collect(),
        "NFKD" => s.nfkd().collect(),
        _ => return raise(T::ValueError, "invalid normalization form"),
    }))
}

pub fn digit(args: Args) -> R {
    let c = one(&args)?;
    if let Some(d) = c.to_digit(10) {
        return Ok(d.into());
    }
    match (unidata::DIGITS.binary_search_by_key(&c, |d| d.0), args.pos.get(1)) {
        (Ok(i), _) => Ok(unidata::DIGITS[i].1.into()),
        (_, Some(d)) => Ok(d.clone()),
        _ => raise(T::ValueError, "not a digit"),
    }
}

native_module!("unicodedata"; category, east_asian_width, bidirectional, combining, normalize, digit; unidata_version = Val::str("15.0.0"));
