//! Protocol Buffers, as far as models need them: ONNX files are written in it.

use crate::Result;

pub enum Value<'a> {
    Number(u64),
    Bytes(&'a [u8]),
    /// Four or eight bytes, which nothing here needs.
    Fixed,
}

pub struct Field<'a> {
    pub number: u64,
    pub value: Value<'a>,
    /// All of it, with number and length.
    pub whole: &'a [u8],
}

impl<'a> Field<'a> {
    pub fn bytes(&self) -> Result<&'a [u8]> {
        match self.value {
            Value::Bytes(bytes) => Ok(bytes),
            _ => Err("a model has a number where it should have a text".into()),
        }
    }

    pub fn text(&self) -> Result<&'a str> {
        Ok(std::str::from_utf8(self.bytes()?)?)
    }

    pub fn number(&self) -> Result<u64> {
        match self.value {
            Value::Number(n) => Ok(n),
            _ => Err("a model has a text where it should have a number".into()),
        }
    }

    /// A list of numbers, or a part of it.
    pub fn numbers(&self) -> Result<Vec<u64>> {
        let Value::Bytes(mut bytes) = self.value else { return Ok(vec![self.number()?]) };
        let mut out = Vec::new();
        while !bytes.is_empty() {
            out.push(take_number(&mut bytes).ok_or("a model is cut off")?);
        }
        Ok(out)
    }
}

fn take_number(bytes: &mut &[u8]) -> Option<u64> {
    let mut out = 0;
    for shift in (0..64).step_by(7) {
        let byte = *bytes.split_off_first()?;
        out |= u64::from(byte & 127) << shift;
        if byte < 128 {
            return Some(out);
        }
    }
    None
}

/// The fields of a message.
pub fn fields(message: &[u8]) -> Result<Vec<Field<'_>>> {
    let mut rest = message;
    let mut next = || {
        let start = rest;
        let tag = take_number(&mut rest)?;
        let value = match tag & 7 {
            0 => Value::Number(take_number(&mut rest)?),
            1 => rest.split_off(..8).map(|_| Value::Fixed)?,
            2 => {
                let len = usize::try_from(take_number(&mut rest)?).ok()?;
                Value::Bytes(rest.split_off(..len)?)
            }
            5 => rest.split_off(..4).map(|_| Value::Fixed)?,
            _ => return None,
        };
        Some((Field { number: tag >> 3, value, whole: &start[..start.len() - rest.len()] }, rest.is_empty()))
    };
    let mut out = Vec::new();
    while !message.is_empty() {
        let (field, is_last) = next().ok_or("a model is cut off")?;
        out.push(field);
        if is_last {
            break;
        }
    }
    Ok(out)
}

fn put_number(out: &mut Vec<u8>, mut value: u64) {
    while value >= 128 {
        out.push(value as u8 | 128);
        value >>= 7;
    }
    out.push(value as u8);
}

/// A field that holds bytes.
pub fn field(number: u64, bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 12);
    put_number(&mut out, number << 3 | 2);
    put_number(&mut out, bytes.len() as u64);
    out.extend(bytes);
    out
}

/// A field that holds a number.
pub fn number(number: u64, value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    put_number(&mut out, number << 3);
    put_number(&mut out, value);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        let message = [number(1, 300), field(200, b"abc"), number(3, u64::MAX), field(4, &[172, 2, 5])].concat();
        let read = fields(&message).unwrap();
        assert_eq!(read[0].number().unwrap(), 300);
        assert_eq!((read[1].number, read[1].text().unwrap()), (200, "abc"));
        assert_eq!(read[2].number().unwrap(), u64::MAX);
        assert_eq!(read[3].numbers().unwrap(), [300, 5]);
        assert_eq!(read.iter().map(|f| f.whole).collect::<Vec<_>>().concat(), message);
        assert!(fields(&message[..message.len() - 1]).is_err());
        assert!(fields(&[]).unwrap().is_empty());
    }
}
