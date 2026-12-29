//! Python behaviour that the port has to reproduce exactly.

mod argsort;
mod casefold_data;
pub mod date;
pub mod difflib;
pub mod env;
pub mod log;
mod num;
pub mod path;
pub mod re;
mod text;
mod unicode_data;
pub mod url;

pub use argsort::argsort;
pub use num::*;
pub use text::*;

/// The order in which CPython iterates `{*range(n)} - other`, given the
/// numbers that remain, in rising order, and the sizes of both sets.
pub fn set_difference_order(rest: &[usize], len: usize, other_len: usize) -> Vec<usize> {
    if len >> 2 > other_len {
        // CPython copies the range and removes the others, which keeps it
        // in order.
        return rest.to_vec();
    }
    const PROBES: usize = 9;
    let insert = |table: &mut Vec<Option<usize>>, value: usize| {
        let mask = table.len() - 1;
        let (mut i, mut perturb) = (value & mask, value);
        loop {
            let last = if i + PROBES <= mask { i + PROBES } else { i };
            if let Some(slot) = (i..=last).find(|&k| table[k].is_none()) {
                table[slot] = Some(value);
                return;
            }
            perturb >>= 5;
            i = (i * 5 + 1 + perturb) & mask;
        }
    };
    let mut table = vec![None; 8];
    for (used, value) in (1..).zip(rest) {
        insert(&mut table, *value);
        if used * 5 >= (table.len() - 1) * 3 {
            let wanted = if used > 50000 { used * 2 } else { used * 4 };
            let mut grown = vec![None; (wanted + 1).next_power_of_two()];
            table.iter().flatten().for_each(|v| insert(&mut grown, *v));
            table = grown;
        }
    }
    table.into_iter().flatten().collect()
}

/// `data.decode("utf-8")`, or the text of the exception.
pub fn decode_utf8(data: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(data).map_err(|e| {
        let at = e.valid_up_to();
        let (len, why) = match e.error_len() {
            None => (data.len() - at, "unexpected end of data"),
            Some(1) if !matches!(data[at], 0xc2..=0xf4) => (1, "invalid start byte"),
            Some(len) => (len, "invalid continuation byte"),
        };
        match len {
            1 => format!("'utf-8' codec can't decode byte {:#04x} in position {at}: {why}", data[at]),
            _ => format!("'utf-8' codec can't decode bytes in position {at}-{}: {why}", at + len - 1),
        }
    })
}

/// `urllib.parse.quote`, which leaves `/` as it is.
pub fn quote(text: &[u8]) -> String {
    let mut out = String::new();
    for byte in text {
        if byte.is_ascii_alphanumeric() || b"_.-~/".contains(byte) {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `urllib.parse.unquote`
pub fn unquote(text: &str) -> String {
    String::from_utf8_lossy(&unquote_bytes(text)).into_owned()
}

/// `urllib.parse.unquote_to_bytes`
pub fn unquote_bytes(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let hex = |i: usize| bytes.get(i).and_then(|b| (*b as char).to_digit(16));
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(high), Some(low)) => {
                out.push((high * 16 + low) as u8);
                i += 3;
            }
            (byte, ..) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    out
}
