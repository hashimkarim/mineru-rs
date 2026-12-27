//! Text strings of a PDF.

/// `PDFDocEncoding` where it differs from Latin-1: 0x18 to 0x1f, and from 0x80.
const LOW: [char; 8] = ['˘', 'ˇ', 'ˆ', '˙', '˝', '˛', '˚', '˜'];
const HIGH: [char; 31] = [
    '•', '†', '‡', '…', '—', '–', 'ƒ', '⁄', '‹', '›', '−', '‰', '„', '“', '”', '‘', '’', '‚', '™', 'ﬁ', 'ﬂ', 'Ł', 'Œ',
    'Š', 'Ÿ', 'Ž', 'ı', 'ł', 'œ', 'š', 'ž',
];

fn document_char(byte: u8) -> Option<char> {
    Some(match byte {
        0 | 0x16 | 0x7f | 0x9f | 0xad => return None,
        0x18..=0x1f => LOW[usize::from(byte - 0x18)],
        0x80..=0x9e => HIGH[usize::from(byte - 0x80)],
        0xa0 => '€',
        _ => char::from(byte),
    })
}

fn wide(data: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let (units, rest) = data.as_chunks();
    let units: Vec<u16> = units.iter().map(|c| unit(*c)).collect();
    if rest.is_empty() { String::from_utf16(&units).ok() } else { None }
}

/// The text of a string in the encoding that its first bytes tell.
pub fn text(data: &[u8]) -> String {
    let marked = data.strip_prefix(b"\xef\xbb\xbf").and_then(|rest| String::from_utf8(rest.to_vec()).ok());
    let plain = || data.iter().map(|b| document_char(*b)).collect();
    let decoded = marked.or_else(|| match data {
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0, ..] => wide(data, u16::from_be_bytes),
        [_, 0, ..] => wide(data, u16::from_le_bytes),
        _ => plain(),
    });
    decoded.unwrap_or_else(|| String::from_utf8_lossy(data).into_owned())
}

#[cfg(test)]
mod tests {
    use super::text;

    #[test]
    fn encodings() {
        assert_eq!(text(b"\xfe\xff\x00a\x20\x22"), "a•");
        assert_eq!(text(b"\xff\xfea\x00"), "a");
        assert_eq!(text(b"\xef\xbb\xbf\xe2\x80\xa2"), "•");
        assert_eq!(text(b"a\x80\x18\xe9\x9e"), "a•˘éž");
    }
}
