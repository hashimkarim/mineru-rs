//! Looks into a file of llama.cpp's format, as far as this is needed to start
//! its server.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

const STRING: u32 = 8;
const ARRAY: u32 = 9;
const U32: u32 = 4;

/// How long a value of a simple type is.
fn size(kind: u32) -> i64 {
    match kind {
        0 | 1 | 7 => 1,
        2 | 3 => 2,
        4..=6 => 4,
        10..=12 => 8,
        _ => 0,
    }
}

struct Values(BufReader<File>);

impl Values {
    fn u32(&mut self) -> Option<u32> {
        let mut bytes = [0; 4];
        self.0.read_exact(&mut bytes).ok()?;
        Some(u32::from_le_bytes(bytes))
    }

    fn u64(&mut self) -> Option<u64> {
        let mut bytes = [0; 8];
        self.0.read_exact(&mut bytes).ok()?;
        Some(u64::from_le_bytes(bytes))
    }

    fn string(&mut self) -> Option<String> {
        const MOST: u64 = 1 << 20;
        let length = self.u64().filter(|length| *length <= MOST)?;
        let mut bytes = vec![0; length as usize];
        self.0.read_exact(&mut bytes).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn skip(&mut self, length: i64) -> Option<()> {
        // the buffer is kept, which matters for long lists of words
        self.0.seek_relative(length).ok()
    }

    fn skip_value(&mut self, kind: u32) -> Option<()> {
        match kind {
            STRING => {
                let length = self.u64()?;
                self.skip(length.try_into().ok()?)
            }
            ARRAY => {
                let (kind, count) = (self.u32()?, self.u64()?);
                if kind == STRING {
                    return (0..count).try_for_each(|_| self.skip_value(STRING));
                }
                self.skip(i64::try_from(count).ok()?.checked_mul(size(kind))?)
            }
            _ => self.skip(size(kind)),
        }
    }
}

/// How many tokens the model was trained to look at.
pub fn context_length(path: &Path) -> Option<u32> {
    let mut values = Values(BufReader::new(File::open(path).ok()?));
    let end = values.0.seek(SeekFrom::End(0)).ok()?;
    values.0.rewind().ok()?;
    let mut magic = [0; 4];
    values.0.read_exact(&mut magic).ok()?;
    if &magic != b"GGUF" || values.u32()? < 2 {
        return None;
    }
    let (_tensors, count) = (values.u64()?, values.u64()?);
    let mut family = String::new();
    // the family may come after its numbers
    let mut lengths = Vec::new();
    for _ in 0..count {
        let (name, kind) = (values.string()?, values.u32()?);
        match name.strip_suffix(".context_length") {
            Some(family) if kind == U32 => lengths.push((family.to_owned(), values.u32()?)),
            _ if name == "general.architecture" && kind == STRING => family = values.string()?,
            _ => values.skip_value(kind)?,
        }
        if values.0.stream_position().ok()? > end {
            return None;
        }
    }
    lengths.into_iter().rev().find(|(name, _)| *name == family).map(|(_, length)| length).filter(|length| *length > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(out: &mut Vec<u8>, text: &str) {
        out.extend((text.len() as u64).to_le_bytes());
        out.extend(text.as_bytes());
    }

    #[test]
    fn length_before_family() {
        let mut data = b"GGUF".to_vec();
        data.extend(3u32.to_le_bytes());
        data.extend([0u64.to_le_bytes(), 4u64.to_le_bytes()].concat());
        text(&mut data, "words");
        data.extend([ARRAY.to_le_bytes(), STRING.to_le_bytes()].concat());
        data.extend(2u64.to_le_bytes());
        text(&mut data, "a");
        text(&mut data, "bc");
        for (name, length) in [("other", 1u32), ("qwen", 4096)] {
            text(&mut data, &format!("{name}.context_length"));
            data.extend([U32.to_le_bytes(), length.to_le_bytes()].concat());
        }
        text(&mut data, "general.architecture");
        data.extend(STRING.to_le_bytes());
        text(&mut data, "qwen");
        let path = std::env::temp_dir().join(format!("{}.gguf", std::process::id()));
        std::fs::write(&path, &data).unwrap();
        assert_eq!(context_length(&path), Some(4096));
        std::fs::write(&path, &data[..data.len() - 2]).unwrap();
        assert_eq!(context_length(&path), None);
        std::fs::remove_file(&path).unwrap();
    }
}
