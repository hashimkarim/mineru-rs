//! Tables as text: the port of `analyzers/native/csv.py`.

use std::collections::HashMap;

use blocks::block::{Block, Content, Kind};
use pyext::re;

use crate::{Error, Pages, Result};

const MAX_BYTES: usize = 200 << 20;
const MAX_ROWS: usize = 1_048_576;
const MAX_COLUMNS: usize = 16_384;
const MAX_CELLS: usize = 250_000;
const MAX_HTML: usize = 256 << 20;
/// What Python's reader takes for one field.
const MAX_FIELD: usize = 131_072;

fn wrong(why: impl Into<String>) -> Error {
    Error::Unusable(why.into())
}

fn is_control(c: char) -> bool {
    matches!(c, '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\x7f')
}

/// Whether the bytes have the form of the Chinese encoding, whose single bytes
/// are all ASCII.
fn is_gb18030(mut data: &[u8]) -> bool {
    while let Some(first) = data.first() {
        let length = match (first, data.get(1)) {
            (..=0x7f, _) => 1,
            (0x81..=0xfe, Some(b'0'..=b'9')) => 4,
            (0x81..=0xfe, Some(_)) => 2,
            _ => return false,
        };
        let Some(rest) = data.get(length..) else { return false };
        data = rest;
    }
    true
}

fn decode(data: &[u8]) -> Result<String> {
    let unknown = || wrong("Unsupported CSV encoding; expected UTF-8, UTF-16, GB18030, or Windows-1252");
    if data.starts_with(b"\xff\xfe\0\0") || data.starts_with(b"\0\0\xfe\xff") {
        return Err(wrong("Unsupported CSV encoding: UTF-32"));
    }
    if let Some(data) = data.strip_prefix(b"\xef\xbb\xbf") {
        return String::from_utf8(data.to_vec()).map_err(|_| unknown());
    }
    let wide: Option<fn([u8; 2]) -> u16> = match data {
        [0xff, 0xfe, ..] => Some(u16::from_le_bytes),
        [0xfe, 0xff, ..] => Some(u16::from_be_bytes),
        _ => None,
    };
    if let Some(unit) = wide {
        let (pairs, rest) = data[2..].as_chunks();
        let units: Vec<u16> = pairs.iter().map(|pair| unit(*pair)).collect();
        return String::from_utf16(&units).ok().filter(|_| rest.is_empty()).ok_or_else(unknown);
    }
    if let Ok(text) = std::str::from_utf8(data) {
        return Ok(text.into());
    }
    let western = !data.iter().any(|b| matches!(b, 0x81 | 0x8d | 0x8f | 0x90 | 0x9d));
    let read = |encoding: &'static encoding_rs::Encoding| {
        encoding.decode_without_bom_handling_and_without_replacement(data).map(|text| text.into_owned())
    };
    let texts = [
        western.then(|| read(encoding_rs::WINDOWS_1252)).flatten(),
        is_gb18030(data).then(|| read(encoding_rs::GB18030)).flatten(),
    ];
    let score = |text: &String| ftfy::badness(text) + 10 * text.chars().filter(|c| is_control(*c)).count();
    texts.into_iter().flatten().min_by_key(score).ok_or_else(unknown)
}

/// The records of a text, as Python's strict `csv.reader` reads them.
struct Records<'a> {
    text: std::iter::Peekable<std::str::Chars<'a>>,
    delimiter: char,
}

/// Where in a record the reader is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Record,
    Field,
    Plain,
    Quoted,
    /// After a quote in a quoted field, which ends it or stands for itself.
    Quote,
}

impl Iterator for Records<'_> {
    type Item = Result<Vec<String>>;

    fn next(&mut self) -> Option<Self::Item> {
        self.text.peek()?;
        let mut record = Vec::new();
        let (mut field, mut length) = (String::new(), 0);
        let mut at = At::Record;
        loop {
            let c = self.text.next();
            at = match (at, c) {
                (At::Quoted, None) => return Some(Err(wrong("unexpected end of data"))),
                (At::Quoted, Some('"')) => At::Quote,
                (At::Record, None | Some('\n' | '\r')) => {
                    self.end_line(c);
                    return Some(Ok(record));
                }
                (At::Field | At::Plain | At::Quote, None | Some('\n' | '\r')) => {
                    self.end_line(c);
                    record.push(field);
                    return Some(Ok(record));
                }
                (At::Record | At::Field, Some('"')) => At::Quoted,
                (At::Record | At::Field | At::Plain | At::Quote, Some(c)) if c == self.delimiter => {
                    record.push(std::mem::take(&mut field));
                    length = 0;
                    At::Field
                }
                (At::Quote, Some(c)) if c != '"' => {
                    return Some(Err(wrong(format!("'{}' expected after '\"'", self.delimiter))));
                }
                (_, Some(c)) => {
                    field.push(c);
                    length += 1;
                    if matches!(at, At::Quoted | At::Quote) { At::Quoted } else { At::Plain }
                }
            };
            if length > MAX_FIELD {
                return Some(Err(wrong("field larger than field limit (131072)")));
            }
        }
    }
}

impl Records<'_> {
    fn end_line(&mut self, c: Option<char>) {
        if c == Some('\r') {
            self.text.next_if_eq(&'\n');
        }
    }
}

fn records(text: &str, delimiter: char) -> Records<'_> {
    Records { text: text.chars().peekable(), delimiter }
}

/// The most frequent value and how often it occurs; of several the largest.
fn most_frequent(values: impl Iterator<Item = usize>) -> (usize, usize) {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    values.for_each(|value| *counts.entry(value).or_default() += 1);
    counts.into_iter().map(|(value, count)| (count, value)).max().map_or((0, 0), |(count, value)| (value, count))
}

/// The character between the fields: the one that gives the most records of
/// the same width.
fn delimiter(text: &str, is_tsv: bool) -> char {
    let mut best = (',', (0, false, 0));
    for delimiter in [',', ';', '\t', '|'] {
        let widths: Result<Vec<usize>> =
            records(text, delimiter).take(20).map(|record| record.map(|r| r.len().max(1))).collect();
        let (width, count) = most_frequent(widths.unwrap_or_default().into_iter());
        let score = (count, is_tsv && delimiter == '\t', width);
        if width >= 2 && score > best.1 {
            best = (delimiter, score);
        }
    }
    best.0
}

fn read(text: &str, delimiter: char) -> Result<Vec<Vec<String>>> {
    let mut rows = Vec::new();
    let mut columns = 0;
    for record in records(text, delimiter) {
        let mut row = record?;
        if row.is_empty() {
            row.push(String::new());
        }
        columns = columns.max(row.len());
        rows.push(row);
        if rows.len() > MAX_ROWS || columns > MAX_COLUMNS || rows.len() * columns > MAX_CELLS {
            return Err(wrong("the table is too large"));
        }
    }
    Ok(rows)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Value {
    Number,
    Boolean,
    Date,
    Text,
}

fn kind(value: &str) -> Option<Value> {
    let value = pyext::strip(value);
    if value.is_empty() {
        return None;
    }
    let number = value.strip_suffix('%').unwrap_or(value).replace([',', ' ', '_', '\u{a0}'], "");
    let is_date = || {
        re!(r"^\d{1,4}[-/.]\d{1,2}[-/.]\d{1,4}(?:[ T]\d{1,2}:\d{2}(?::\d{2})?(?:\.\d+)?Z?)?\Z").is_match(value)
            || re!(r"^\d{1,2}:\d{2}(?::\d{2})?(?:\.\d+)?Z?\Z").is_match(value)
    };
    Some(if number.contains(|c: char| c.is_ascii_digit()) && pyext::parse_float(&number).is_some() {
        Value::Number
    } else if ["true", "false", "yes", "no"].contains(&fold(value).as_str()) {
        Value::Boolean
    } else if is_date() {
        Value::Date
    } else {
        Value::Text
    })
}

fn fold(value: &str) -> String {
    pyext::casefold(pyext::strip(value))
}

/// The kind of nearly all values, if there is one.
fn main_kind(values: &[&str]) -> Option<Value> {
    let kinds: Vec<Value> = values.iter().filter_map(|value| kind(value)).collect();
    let is_main = |kind: &Value| kinds.iter().filter(|k| *k == kind).count() * 10 >= kinds.len() * 9;
    [Value::Number, Value::Boolean, Value::Date, Value::Text].into_iter().find(is_main).filter(|_| !kinds.is_empty())
}

/// Whether the first row names the columns.
fn has_header(rows: &[Vec<String>]) -> bool {
    let Some((header, body)) = rows.split_first().filter(|(_, body)| !body.is_empty()) else { return false };
    let body = &body[..body.len().min(50)];
    if header.len() != most_frequent(body.iter().map(Vec::len)).0 {
        return false;
    }
    let mut seen: Vec<String> = Vec::new();
    for (column, label) in header.iter().enumerate() {
        let folded = fold(label);
        if folded.is_empty() {
            if column == 0 {
                continue;
            }
            return false;
        }
        if label.contains(['\n', '\r']) || pyext::len(label) > 64 || seen.contains(&folded) {
            return false;
        }
        seen.push(folded);
    }
    let (mut header_votes, mut data_votes) = (0, 0);
    for (column, label) in header.iter().enumerate() {
        let values = body.iter().filter_map(|row| row.get(column)).map(|value| pyext::strip(value));
        let values: Vec<&str> = values.filter(|value| !value.is_empty()).collect();
        if values.is_empty() {
            continue;
        }
        let is_empty = pyext::strip(label).is_empty();
        if main_kind(&values).is_some_and(|kind| kind != Value::Text) {
            let is_label = kind(label) == Some(Value::Text) || column == 0 && is_empty;
            *(if is_label { &mut header_votes } else { &mut data_votes }) += 1;
        } else if !is_empty && values.iter().any(|value| fold(value) == fold(label)) {
            data_votes += 1;
        }
    }
    header_votes > data_votes || header_votes == 0 && data_votes == 0
}

fn html(rows: &[Vec<String>], has_header: bool) -> Result<String> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = String::from("<table>");
    for (index, row) in rows.iter().enumerate() {
        let tag = if has_header && index == 0 { "th" } else { "td" };
        out.push_str("\n  <tr>");
        for column in 0..columns {
            let value = row.get(column).map_or("", String::as_str).replace("\r\n", "\n").replace('\r', "\n");
            let value = pyext::html_escape(&value.replace(is_control, "\u{fffd}")).replace('\n', "<br>");
            out.push_str(&format!("\n    <{tag}>{value}</{tag}>"));
            if out.len() > MAX_HTML {
                return Err(wrong("the table is too large"));
            }
        }
        out.push_str("\n  </tr>");
    }
    out.push_str("\n</table>");
    Ok(out)
}

/// A table on one page. Files named `.tsv` have tabs between the fields if
/// nothing speaks against it.
pub fn convert(data: &[u8], is_tsv: bool) -> Result<Pages> {
    if data.len() > MAX_BYTES {
        return Err(wrong("the file is too large"));
    }
    let text = decode(data)?;
    // Excel lets the first line say what stands between the fields.
    let declared = re!(r"\A(?i:sep=)([,;\t|])(?:\r\n|\n|\r|\Z)").captures(&text);
    let (text, delimiter) = match &declared {
        Some(found) => (
            &text[found.get(0).map_or(0, |m| m.end())..],
            found.get(1).and_then(|m| m.as_str().chars().next()).unwrap_or(','),
        ),
        None => (&text[..], delimiter(&text, is_tsv)),
    };
    let rows = read(text, delimiter)?;
    if rows.is_empty() {
        return Ok(vec![Vec::new()]);
    }
    let html = html(&rows, has_header(&rows))?;
    Ok(vec![vec![Block::new(Kind::Table, None, Content::Plain(html))]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str, delimiter: char) -> Vec<Vec<String>> {
        read(text, delimiter).unwrap()
    }

    #[test]
    fn fields() {
        assert_eq!(rows("a,\"b \"\"c\"\"\r\nd\",\n\nx\r", ','), [vec!["a", "b \"c\"\r\nd", ""], vec![""], vec!["x"]]);
        assert_eq!(rows("a b\"c\"\t\"\"", '\t'), [["a b\"c\"", ""]]);
        assert!(read("a,\"b", ',').is_err());
        assert!(read("\"a\"b", ',').is_err());
        assert_eq!(rows("\"\"\n,", ','), [vec![""], vec!["", ""]]);
    }

    #[test]
    fn what_stands_between_fields() {
        assert_eq!(delimiter("a;b\n1,5;2,5\n", false), ';');
        assert_eq!(delimiter("a\tb,c\n1\t2,3\n", true), '\t');
        assert_eq!(delimiter("a\n", true), ',');
    }

    #[test]
    fn headers() {
        assert!(has_header(&rows("name,size\nx,1\ny,2", ',')));
        assert!(!has_header(&rows("x,1\ny,2", ',')));
        assert!(!has_header(&rows("a,a\ny,2", ',')));
    }

    #[test]
    fn encodings() {
        assert_eq!(decode(b"caf\xe9,na\xefve").unwrap(), "café,naïve");
        assert_eq!(decode(b"\xc4\xe3\xba\xc3").unwrap(), "你好");
        assert!(decode(b"\xff\xfe\0\0").is_err());
    }
}
