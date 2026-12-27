//! Reads streams of a PDF file up to a limit.

use flate2::{Decompress, FlushDecompress, Status};
use pdfobj::{Dict, File, Object, Stream};

use crate::stop::{Step, Stop, invalid, limit, unmeasured};

pub fn is_name(value: &Option<Object>, name: &str) -> bool {
    value.as_ref().is_some_and(|v| v.is_name(name))
}

/// The dictionary under a key; empty if there is none.
pub fn dict_of(file: &File, dict: &Dict, key: &str) -> Dict {
    file.get_dict(dict, key).unwrap_or_default()
}

/// Whether a value says anything: there is one, and it is not empty.
pub fn is_set(value: Option<Object>) -> bool {
    match value {
        None => false,
        Some(Object::Array(items)) => !items.is_empty(),
        Some(Object::Dict(dict)) => !dict.0.is_empty(),
        Some(Object::Bool(value)) => value,
        Some(Object::Int(value)) => value != 0,
        Some(_) => true,
    }
}

/// The only filter of a stream.
pub fn filter(file: &File, stream: &Stream) -> Step<Option<Object>> {
    let value = match file.get(&stream.dict, "Filter") {
        Some(Object::Array(items)) => match &items[..] {
            [one] => Some(file.resolve(one)),
            _ => return unmeasured("multiple_stream_filters"),
        },
        value => value,
    };
    match value {
        None | Some(Object::Name(_)) => Ok(value),
        Some(_) => unmeasured("unsupported_stream_filter"),
    }
}

/// The data of a stream that is stored as it is or compressed in the usual
/// way.
pub fn read(file: &File, stream: &Stream, most: usize) -> Step<Vec<u8>> {
    if is_set(file.get(&stream.dict, "DecodeParms")) {
        return unmeasured("stream_decode_parameters");
    }
    match filter(file, stream)? {
        None if stream.raw.len() > most => limit("PDF stream exceeds adaptation budget"),
        None => Ok(stream.raw.clone()),
        Some(name) if name.is_name("FlateDecode") => inflate(&stream.raw, most),
        Some(_) => unmeasured("unsupported_stream_filter"),
    }
}

/// Unpacks at most `most` bytes. The data has to end where the stream does.
pub fn inflate(data: &[u8], most: usize) -> Step<Vec<u8>> {
    let mut state = Decompress::new(true);
    let mut out = Vec::with_capacity((data.len() * 3).min(most).saturating_add(64));
    loop {
        let used = state.total_in() as usize;
        let before = (used, out.len());
        let Ok(status) = state.decompress_vec(&data[used..], &mut out, FlushDecompress::None) else {
            return invalid("Invalid compressed PDF stream");
        };
        if out.len() > most {
            return limit("Decoded PDF stream exceeds adaptation budget");
        }
        if status == Status::StreamEnd {
            break;
        }
        if out.len() == out.capacity() {
            out.reserve(out.len().max(4096));
        } else if before == (state.total_in() as usize, out.len()) {
            return invalid("Truncated or trailing PDF stream data");
        }
    }
    if state.total_in() as usize != data.len() {
        return invalid("Truncated or trailing PDF stream data");
    }
    Ok(out)
}

/// Exactly `N` numbers.
pub fn numbers<const N: usize>(values: &[Object]) -> Step<[f64; N]> {
    let values: Option<Vec<f64>> = values.iter().map(Object::number).collect();
    values.and_then(|values| values.try_into().ok()).ok_or(Stop::Broken)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_up_to_a_limit() {
        let packed = crate::image::deflate(&[7; 100_000]);
        assert_eq!(inflate(&packed, 100_000).unwrap(), [7; 100_000]);
        assert!(matches!(inflate(&packed, 99_999), Err(Stop::Fatal(crate::Error::Limit(_)))));
        let more = [&packed[..], b"\n"].concat();
        assert!(matches!(inflate(&more, 100_000), Err(Stop::Fatal(crate::Error::Invalid(_)))));
        assert!(matches!(inflate(&packed[..50], 100_000), Err(Stop::Fatal(crate::Error::Invalid(_)))));
    }
}
