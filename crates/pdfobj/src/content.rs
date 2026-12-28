//! Content streams, as `ContentStream` of pypdf reads them. Nothing of a damaged
//! one counts.

use crate::lexer::white;
use crate::parse::{Fault, MOST_BYTES, Read, Reader};
use crate::{Dict, File, Object};

/// The longest operator, and the most parts of a page's content.
const MOST_OPERATOR: usize = 128;
const MOST_PARTS: usize = 10_000;
/// Pieces in which pypdf looks for the end of a picture.
const PIECE: usize = 8192;

/// An operator with its operands. A picture inside of the content is one `BI`.
pub struct Operation<'a> {
    pub operator: &'a [u8],
    pub operands: Vec<Object>,
}

/// All operations of a content stream, or `None` if one of them is damaged.
pub fn operators(data: &[u8]) -> Option<Vec<Operation<'_>>> {
    let mut reader = Reader::detached(data);
    let mut operands = Vec::new();
    let mut out = Vec::new();
    while let Some(b) = reader.next_solid() {
        reader.back(1);
        if b.is_ascii_alphabetic() || matches!(b, b'\'' | b'"') {
            let operator = reader.until_delimiter(MOST_OPERATOR).ok()?;
            let operands = std::mem::take(&mut operands);
            if operator == b"BI" {
                if !operands.is_empty() {
                    return None;
                }
                reader.picture().ok()?;
            }
            out.push(Operation { operator, operands });
        } else if b == b'%' {
            while !matches!(reader.next(), None | Some(b'\r' | b'\n')) {}
        } else {
            operands.push(reader.object().ok()?);
        }
    }
    Some(out)
}

impl File {
    /// The content of a page or a form, its parts ending in line breaks.
    pub fn content(&self, page: &Dict) -> Option<Vec<u8>> {
        match self.get(page, "Contents")? {
            Object::Stream(stream) => self.decode(&stream),
            Object::Array(parts) if parts.len() <= MOST_PARTS => {
                let mut data = Vec::new();
                for part in &parts {
                    match self.resolve(part) {
                        Object::Null => continue,
                        Object::Stream(stream) => data.extend(self.decode(&stream)?),
                        _ => {}
                    }
                    if data.last() != Some(&b'\n') {
                        data.push(b'\n');
                    }
                    if data.len() > MOST_BYTES {
                        return None;
                    }
                }
                Some(data)
            }
            _ => None,
        }
    }
}

fn find(data: &[u8], word: &[u8]) -> Option<usize> {
    data.windows(word.len()).position(|w| w == word)
}

impl Reader<'_> {
    /// Goes past a picture inside of the content, after its `BI`.
    fn picture(&mut self) -> Read<()> {
        let mut settings = Dict::default();
        loop {
            let b = self.next_solid().ok_or(Fault::Wrong)?;
            self.back(1);
            if b == b'I' {
                break;
            }
            let key = self.object()?;
            self.skip_space();
            let value = self.object()?;
            // only names can be asked for
            if let Object::Name(key) = key {
                settings.set(&key, value);
            }
        }
        if !self.read(3).starts_with(b"ID") {
            return Err(Fault::Other);
        }
        let start = self.at;
        let filter = settings.raw("F").or(settings.raw("Filter"));
        let filter = match filter {
            Some(Object::Array(filters)) => filters.first(),
            filter => filter,
        };
        let is = |names: [&[u8]; 2]| match filter {
            Some(Object::Name(name) | Object::Str(name)) => names.iter().any(|known| find(name, known).is_some()),
            _ => false,
        };
        if is([b"AHx", b"ASCIIHexDecode"]) {
            self.skip_hex()?;
        } else if is([b"A85", b"ASCII85Decode"]) {
            self.skip_ascii85()?;
        } else if is([b"RL", b"RunLengthDecode"]) {
            self.skip_run_length()?;
        } else if is([b"DCT", b"DCTDecode"]) {
            self.skip_jpeg()?;
        } else if matches!(filter, Some(Object::Name(_) | Object::Str(_))) {
            self.skip_data()?;
        } else {
            self.skip_pixels(&settings)?;
        }
        if !self.takes_end() {
            self.at = start;
            self.skip_data()?;
            if !self.takes_end() {
                return Err(Fault::Stream);
            }
        }
        Ok(())
    }

    /// Goes past `EI` if it is here.
    fn takes_end(&mut self) -> bool {
        let end = self.read(3);
        if end.len() == 3 {
            self.back(1);
        }
        end.starts_with(b"EI") && end.get(2).is_none_or(|b| white(*b))
    }

    /// Whether `EI` comes next.
    fn is_at_end(&mut self) -> Read<()> {
        let start = self.at;
        let first = self.next_solid();
        let rest = self.read(2);
        // white space before it is not gone back over
        self.at = if first.is_some() { self.at - 1 - rest.len() } else { start.max(self.at) };
        let is_end = first == Some(b'E') && rest.first() == Some(&b'I') && rest.get(1).is_none_or(|b| white(*b));
        if is_end { Ok(()) } else { Err(Fault::Wrong) }
    }

    /// The next piece, which starts with no white space.
    fn piece(&mut self) -> Read<&[u8]> {
        let first = self.next_solid();
        let start = self.at - usize::from(first.is_some());
        if self.read(PIECE).is_empty() {
            return Err(Fault::Wrong);
        }
        Ok(&self.data[start..self.at])
    }

    fn skip_hex(&mut self) -> Read<()> {
        loop {
            let piece = self.piece()?;
            let length = piece.len();
            let (end, word) = (piece.iter().position(|b| *b == b'>'), find(piece, b"EI"));
            let start = self.at - length;
            if let Some(end) = end {
                self.at = start + end + 1;
                break;
            }
            if let Some(word) = word {
                // before the white space in front of it
                self.at = (start + word).saturating_sub(1);
                while self.next().is_some_and(white) {
                    self.back(2);
                }
                break;
            }
            if length == 2 {
                return Err(Fault::Wrong);
            }
            self.back(2);
        }
        self.is_at_end()
    }

    fn skip_ascii85(&mut self) -> Read<()> {
        loop {
            let piece = self.piece()?;
            let (length, end) = (piece.len(), find(piece, b"~>"));
            if let Some(end) = end {
                self.at = self.at - length + end + 2;
                break;
            }
            if length == 2 {
                return Err(Fault::Wrong);
            }
            self.back(2);
        }
        self.is_at_end()
    }

    fn skip_run_length(&mut self) -> Read<()> {
        loop {
            let piece = self.read(PIECE);
            if piece.is_empty() {
                return Err(Fault::Wrong);
            }
            let start = self.at - piece.len();
            let Some(end) = piece.iter().position(|b| *b == 128) else { continue };
            let after = &piece[end + 1..piece.len().min(end + 4)];
            if after.starts_with(b"EI") || after.ends_with(b"EI") {
                self.at = start + end + 1;
            } else if let Some(word) = find(piece, b"EI").filter(|at| *at > 0) {
                self.at = start + word - 1;
            }
            break;
        }
        self.is_at_end()
    }

    fn skip_jpeg(&mut self) -> Read<()> {
        loop {
            while self.next().ok_or(Fault::Wrong)? != 0xFF {}
            match self.next().ok_or(Fault::Wrong)? {
                0xFF => self.back(1),
                0xD9 => break,
                0xC0..=0xC7 | 0xC9..=0xCF | 0xDA..=0xEF | 0xFE => {
                    let &[high, low] = self.read(2) else { return Err(Fault::Wrong) };
                    let size = usize::from(high) << 8 | usize::from(low);
                    // pypdf reads all that is left for a size below 2
                    let size = size.checked_sub(2).ok_or(Fault::Wrong)?;
                    if self.read(size).len() != size {
                        return Err(Fault::Wrong);
                    }
                }
                _ => {}
            }
        }
        self.is_at_end()
    }

    /// Goes past pixels, whose number the settings say.
    fn skip_pixels(&mut self, settings: &Dict) -> Read<()> {
        let color = match settings.raw("CS") {
            Some(Object::Array(parts)) => parts.first(),
            color => color,
        };
        let color: &[u8] = match color {
            Some(Object::Name(color) | Object::Str(color)) => color,
            _ => b"",
        };
        let bytes = if find(color, b"RGB").is_some() {
            3.0
        } else if find(color, b"CMYK").is_some() {
            4.0
        } else {
            let is_gray = matches!(color, b"I" | b"G" | b"Indexed" | b"DeviceGray");
            let bits = settings.raw("BPC").map_or(Some(if is_gray { 8.0 } else { -1.0 }), Object::number);
            let Some(bits) = bits.filter(|bits| *bits > 0.0) else {
                self.skip_data()?;
                self.skip_space();
                return Ok(());
            };
            bits / 8.0
        };
        let side = |key: &str| settings.raw(key).and_then(Object::int);
        let size = side("W").zip(side("H")).map_or(-1.0, |(w, h)| (w as f64 * bytes).ceil() * h as f64);
        if size > MOST_BYTES as f64 {
            return Err(Fault::Limit);
        }
        if size > 0.0 && size < (self.data.len() - self.at) as f64 {
            self.read(size as usize);
        } else {
            self.skip_data()?;
        }
        self.skip_space();
        Ok(())
    }

    /// Looks for an `EI` that does not belong to the data.
    fn skip_data(&mut self) -> Read<()> {
        let start = self.at;
        loop {
            let rest = self.data.get(self.at..).unwrap_or_default();
            let at = self.at + rest.iter().position(|b| *b == b'E').ok_or(Fault::Wrong)?;
            self.at = at + 1;
            if self.data.get(at + 1) != Some(&b'I') {
                continue;
            }
            let Some(after) = self.data.get(at + 2) else {
                self.at = at;
                return Ok(());
            };
            if !white(*after) {
                continue;
            }
            // what follows it is an operator or nothing
            let next = at + 2 + self.data[at + 2..].iter().take_while(|b| white(**b)).count();
            let rest = self.data.get(next + 1..).unwrap_or_default();
            let ends = |length: usize| rest.get(length).is_none_or(|b| white(*b));
            let closes = match self.data.get(next) {
                Some(b'Q') => ends(0),
                Some(b'E') => rest.starts_with(b"MC") && ends(2),
                _ => false,
            };
            let is_apart = at > start && white(self.data[at - 1]);
            if (is_apart || closes) && !is_binary(&rest[..rest.len().min(10)]) {
                self.at = at;
                return Ok(());
            }
        }
    }
}

/// Whether what follows an `EI` and one more character is data, not operators.
fn is_binary(data: &[u8]) -> bool {
    let start = data.iter().position(|b| !white(*b));
    let end = start.and_then(|start| data[start..].iter().position(|b| white(*b)).map(|length| start + length));
    let seen = &data[..end.unwrap_or(data.len())];
    if seen.iter().any(|b| *b < 32 && !white(*b)) {
        return true;
    }
    let Some(start) = start else { return false };
    // pypdf takes a word up to the end as if there were 10 characters
    let length = end.unwrap_or(10) - start;
    let word = &seen[start..];
    if word[0] == b'/' && length > 1 {
        return false;
    }
    let mut digits = word.iter().filter(|b| **b != b'.').peekable();
    if digits.peek().is_some() && digits.all(u8::is_ascii_digit) {
        return false;
    }
    length > 3
}
