//! Where the objects of a file are: the tables that the file has, or the
//! objects themselves if those are damaged. This is `PdfReader.read` of pypdf.

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::lexer::white;
use crate::parse::{Fault, MOST_BYTES, Read, Reader, int};
use crate::{Dict, File, Object};

/// How many lines before the end may be searched for `startxref`.
const MOST_LINES: usize = 1000;
const MOST_ENTRIES: usize = 2_000_000;
const TRAILER: [&str; 5] = ["Root", "Encrypt", "Info", "ID", "Size"];

/// Where objects are.
#[derive(Default)]
pub struct Places {
    /// By generation and number.
    pub offsets: IndexMap<i64, IndexMap<u32, i64>>,
    /// Objects in object streams: the number of the stream.
    pub packed: IndexMap<u32, u32>,
    /// Entries that say that there is no such object.
    free: HashSet<(i64, i64)>,
    /// What the numbers of a table are too large by.
    pub shift: i64,
    /// Entries in tables that are streams.
    streamed: usize,
}

impl Places {
    pub fn get(&self, generation: i64, number: u32) -> Option<i64> {
        self.offsets.get(&generation)?.get(&number).copied()
    }

    pub fn set(&mut self, generation: i64, number: u32, at: usize) {
        self.offsets.entry(generation).or_default().insert(number, at as i64);
    }

    pub fn is_free(&self, generation: i64, number: u32) -> bool {
        self.free.contains(&(generation, i64::from(number)))
    }
}

/// Goes back by a line: its text, and where the line breaks before it start.
fn line_before(data: &[u8], end: usize) -> Read<(&[u8], usize)> {
    if end == 0 {
        return Err(Fault::Stream);
    }
    let is_break = |b: &u8| matches!(b, b'\r' | b'\n');
    let start = data[..end].iter().rposition(is_break).map_or(0, |at| at + 1);
    let before = data[..start].iter().rposition(|b| !is_break(b)).map_or(0, |at| at + 1);
    Ok((&data[start..end], before))
}

fn find(data: &[u8], word: &[u8]) -> Option<usize> {
    data.windows(word.len()).position(|w| w == word)
}

/// Numbers and places of all that looks like the start of an object.
pub fn objects(data: &[u8]) -> impl Iterator<Item = (u32, i64, usize)> {
    let digits = |end: usize| end - data[..end].iter().rev().take_while(|b| b.is_ascii_digit()).count();
    let spaces = |end: usize| end - data[..end].iter().rev().take_while(|b| white(**b)).count();
    let mut from = 0;
    std::iter::from_fn(move || {
        loop {
            let at = from + find(data.get(from..)?, b" obj")?;
            from = at + 4;
            let end = spaces(at);
            let start = digits(end);
            let number_end = spaces(start);
            let number_start = digits(number_end);
            let is_good = |length: usize| (1..=64).contains(&length);
            if is_good(number_end - number_start) && is_good(end - start) {
                let generation = int(&data[start..end])?;
                // no reference can have a number that does not fit
                if let Some(number) = int(&data[number_start..number_end]).and_then(|n| u32::try_from(n).ok()) {
                    return Some((number, generation, number_start));
                }
            }
        }
    })
}

/// The number of a word that is one.
fn count(word: &[u8]) -> Option<i64> {
    word.iter().all(u8::is_ascii_digit).then(|| int(word)).flatten()
}

/// Up to eight bytes as a number.
fn big_endian(bytes: &[u8]) -> i64 {
    bytes.iter().fold(0, |sum, b| sum << 8 | i64::from(*b))
}

impl File {
    fn at(&self, at: i64) -> Read<Reader<'_>> {
        Ok(Reader::new(&self.data, usize::try_from(at).map_err(|_| Fault::Other)?, self))
    }

    pub(crate) fn read_tables(&mut self) -> Read<()> {
        if self.data.is_empty() {
            return Err(Fault::Wrong);
        }
        if !self.data.starts_with(b"%PDF-") {
            self.flaw();
        }
        let start = self.start()?;
        self.follow_tables(start)?;
        self.correct_numbers()?;
        self.drop_wrong_places()
    }

    /// The place of the last table, which is written before `%%EOF`.
    fn start(&self) -> Read<i64> {
        let mut end = self.data.len();
        let mut last = end;
        let mut is_first = true;
        let mut line: &[u8] = b"";
        loop {
            match find(line, b"%%EOF") {
                Some(0) => break,
                Some(at) if is_first => {
                    if line[..at].iter().any(|b| !white(*b)) {
                        // the table's place can be in the same line
                        end = last - line.len() + at;
                    }
                    break;
                }
                _ => {}
            }
            if !line.is_empty() && is_first {
                let text = line.trim_ascii_end();
                if [&b"%%EO"[..], b"%%E", b"%%", b"%"].iter().any(|cut| text.ends_with(cut)) {
                    break;
                }
                is_first = false;
            }
            if end < 8 {
                self.flaw();
            }
            last = end;
            (line, end) = line_before(&self.data, end)?;
        }

        (line, end) = line_before(&self.data, end)?;
        let mut again = 0;
        while line.starts_with(b"%%EOF") && end > 0 && again < MOST_LINES {
            (line, end) = line_before(&self.data, end)?;
            again += 1;
        }
        if let Some(start) = int(line) {
            (line, end) = line_before(&self.data, end)?;
            if line.starts_with(b"startxref") {
                return Ok(start);
            }
            self.flaw();
            return self.earlier_start(end);
        }
        line.strip_prefix(b"startxref").and_then(|rest| int(rest.trim_ascii())).ok_or(Fault::Wrong)
    }

    /// The place of the table before a damaged one.
    fn earlier_start(&self, mut end: usize) -> Read<i64> {
        let mut found = None;
        for _ in 0..MOST_LINES {
            if end == 0 {
                break;
            }
            let line;
            (line, end) = line_before(&self.data, end)?;
            match line.strip_prefix(b"startxref") {
                None => found = int(line),
                Some(b"") => return found.ok_or(Fault::Wrong),
                Some(rest) => {
                    if let Some(start) = int(rest.trim_ascii()) {
                        return Ok(start);
                    }
                }
            }
        }
        Err(Fault::Wrong)
    }

    /// Whether there is a table at `start`.
    fn is_table(&self, start: i64) -> Read<bool> {
        if start == 0 {
            return Ok(false);
        }
        let mut reader = self.at(start - 1)?;
        let mut b = reader.next();
        if b == Some(b'j') {
            b = reader.next();
        }
        if b.is_some_and(|b| !matches!(b, b'\r' | b'\n' | b' ' | b'\t')) {
            return Ok(false);
        }
        if reader.read(4) == b"xref" {
            return Ok(true);
        }
        let first = loop {
            match reader.next() {
                None => return Ok(false),
                Some(b'0'..=b'9' | b' ' | b'\t') => {}
                Some(b) => break b,
            }
        };
        let rest = reader.read(2);
        Ok(first.eq_ignore_ascii_case(&b'o') && rest.eq_ignore_ascii_case(b"bj"))
    }

    fn follow_tables(&mut self, start: i64) -> Read<()> {
        let start = if start < 0 { 0 } else { start };
        let is_table = self.is_table(start)?;
        if !is_table {
            self.flaw();
        }
        let mut seen = HashSet::new();
        let mut next = Some(start);
        while let Some(start) = next {
            if !seen.insert(start) {
                break;
            }
            let mut reader = self.at(start)?;
            let mut b = reader.next();
            if matches!(b, None | Some(b'\r' | b'\n')) {
                b = reader.next();
            }
            let at = reader.at;
            next = if b == Some(b'x') {
                self.read_table(at)?
            } else if !is_table {
                let _ = self.rebuild();
                break;
            } else if b.is_some_and(|b| b.is_ascii_digit()) {
                match self.read_stream(at) {
                    Ok(table) => self.take_stream(&table)?,
                    Err(_) if self.trailer.has("Root") => break,
                    Err(fault) => return Err(fault),
                }
            } else {
                self.look_near(start, at)?
            };
        }
        Ok(())
    }

    /// Reads a table after its `x`; the place of the one before it.
    fn read_table(&mut self, at: usize) -> Read<Option<i64>> {
        let at = self.read_entries(at)?;
        let mut reader = Reader::new(&self.data, at, self);
        if reader.next().is_none() {
            return Ok(None);
        }
        reader.back(1);
        reader.skip_space();
        let Object::Dict(trailer) = reader.object()? else { return Err(Fault::Other) };
        for (key, value) in &trailer.0 {
            if !self.trailer.0.iter().any(|(known, _)| known == key) {
                self.trailer.0.push((key.clone(), value.clone()));
            }
        }
        if let Some(at) = trailer.raw("XRefStm") {
            let at = at.int().and_then(|at| usize::try_from(at + 1).ok()).ok_or(Fault::Other)?;
            if self.read_stream(at) == Err(Fault::Limit) {
                return Err(Fault::Limit);
            }
        }
        trailer.raw("Prev").map(|at| at.int().ok_or(Fault::Other)).transpose()
    }

    /// Reads the entries of a table up to its trailer, and returns the place of
    /// that.
    fn read_entries(&mut self, at: usize) -> Read<usize> {
        // taken out, so that reading and noting can go together
        let mut places = self.places.take();
        let mut reader = Reader::new(&self.data, at, self);
        let result = (|| {
            if reader.read(3) != b"ref" {
                return Err(Fault::Wrong);
            }
            reader.skip_space();
            let (mut is_first, mut before) = (true, None);
            loop {
                let number = reader.object()?;
                let mut number = number.int();
                if std::mem::take(&mut is_first) && number != Some(0) {
                    places.shift = number.unwrap_or(0);
                }
                reader.skip_space();
                let Some(size) = reader.object()?.int() else { return Ok(None) };
                if size > (self.data.len() / 20) as i64 {
                    return Err(Fault::Limit);
                }
                reader.skip_space();
                for _ in 0..size {
                    let mut line = reader.read(20);
                    if line.is_empty() {
                        return Err(Fault::Wrong);
                    }
                    while matches!(line[0], b'\r' | b'\n') {
                        reader.back(19);
                        line = reader.read(20);
                        if line.len() != 20 {
                            return Err(Fault::Wrong);
                        }
                    }
                    if matches!(line.last(), Some(b'0'..=b'9' | b't')) {
                        reader.back(1);
                    }
                    let at = number.ok_or(Fault::Other)?;
                    number = Some(at + 1);
                    let mut parts = line[..line.len().min(16)].split(|b| *b == b' ').map(int);
                    let (Some(Some(offset)), Some(Some(generation)), None) = (parts.next(), parts.next(), parts.next())
                    else {
                        // pypdf looks for the object, but mixes up its place and
                        // its generation, so that it is not found here
                        continue;
                    };
                    let kind = line.get(17);
                    let Ok(id) = u32::try_from(at) else { continue };
                    let known = places.offsets.entry(generation).or_default();
                    if known.contains_key(&id) {
                        continue;
                    }
                    if kind == Some(&b'n') {
                        known.insert(id, offset);
                    }
                    for generation in [generation, 65535] {
                        if kind == Some(&b'f') {
                            places.free.insert((generation, at));
                        } else {
                            places.free.remove(&(generation, at));
                        }
                    }
                }
                reader.skip_space();
                while reader.next() == Some(b'%') {
                    reader.back(1);
                    reader.skip_comment()?;
                    reader.skip_space();
                }
                reader.back(1);
                let word = reader.read(7);
                if word == b"trailer" {
                    return Ok(Some(reader.at));
                }
                reader.back(7);
                if before.replace(reader.at) == Some(reader.at) {
                    return Err(Fault::Wrong);
                }
            }
        })();
        self.places.replace(places);
        if let Some(at) = result? {
            return Ok(at);
        }
        self.rebuild()?;
        Ok(self.data.len())
    }

    /// Reads a table that is a stream, whose number starts before `at`.
    fn read_stream(&self, at: usize) -> Read<Dict> {
        let mut reader = Reader::new(&self.data, at.saturating_sub(1), self);
        let (number, generation) = reader.header()?;
        let Object::Stream(stream) = reader.object()? else { return Err(Fault::Other) };
        let dict = &stream.dict;
        if !self.get(dict, "Type").ok_or(Fault::Other)?.is_name("XRef") {
            return Err(Fault::Wrong);
        }
        self.keep(number, generation, Object::Stream(stream.clone()));
        let size = self.get(dict, "Size").ok_or(Fault::Wrong)?;
        let whole = |items: &[Object]| -> Read<Vec<i64>> {
            items.iter().map(|item| item.number().map(|n| n as i64).ok_or(Fault::Other)).collect()
        };
        let ranges = match dict.raw("Index") {
            None => whole(&[Object::Int(0), size])?,
            Some(Object::Array(items)) => whole(items)?,
            Some(_) => return Err(Fault::Other),
        };
        let Some(Object::Array(widths)) = dict.raw("W") else { return Err(Fault::Other) };
        let widths = whole(widths)?;
        let [first, second, third, ..] = widths[..] else { return Err(Fault::Other) };
        if widths.len() > 3 || widths[..3].iter().any(|width| *width > 8) {
            self.flaw();
        }
        let row = first + second + third;
        let data = self.unpack(&stream)?;
        let most = if row > 0 { data.len() as i64 / row + 1 } else { 0 };
        let mut at = 0;
        let mut value = |width: i64, otherwise: i64| {
            if width <= 0 {
                return Ok(otherwise);
            }
            let bytes = &data[at..data.len().min(at + width as usize)];
            at += bytes.len();
            if width > 8 { Err(Fault::Wrong) } else { Ok(big_endian(bytes)) }
        };
        let mut places = self.places.borrow_mut();
        let mut total = 0;
        for range in if row > 0 { ranges.as_chunks::<2>().0 } else { &[] } {
            let [start, count] = *range;
            if count < 0 || total + count > most {
                self.flaw();
            }
            let count = count.max(0).min(most - total);
            total += count;
            places.streamed += count as usize;
            if places.streamed > MOST_ENTRIES {
                return Err(Fault::Limit);
            }
            for number in start..start + count {
                let kind = value(first, 1)?;
                if !matches!(kind, 0..=2) {
                    self.flaw();
                    continue;
                }
                let (place, more) = (value(second, 0)?, value(third, 0)?);
                let Ok(id) = u32::try_from(number) else { continue };
                let generation = if kind == 1 { more } else { 0 };
                if kind == 0 || places.packed.contains_key(&id) || places.get(generation, id).is_some() {
                    continue;
                }
                if kind == 1 {
                    places.offsets.entry(generation).or_default().insert(id, place);
                } else {
                    places.packed.insert(id, u32::try_from(place).unwrap_or(u32::MAX));
                }
            }
        }
        Ok(stream.dict)
    }

    /// Takes the trailer out of a table's stream; the place of the table before.
    fn take_stream(&mut self, table: &Dict) -> Read<Option<i64>> {
        for key in TRAILER {
            if let Some(value) = table.raw(key).filter(|_| !self.trailer.has(key)) {
                self.trailer.0.push((key.into(), value.clone()));
            }
        }
        let place = |key: &str| self.get(table, key).map(|at| at.int().ok_or(Fault::Other)).transpose();
        if let Some(at) = place("XRefStm")? {
            self.read_stream(usize::try_from(at + 1).map_err(|_| Fault::Other)?)?;
        }
        place("Prev")
    }

    /// Looks for a table around the place where it should be.
    fn look_near(&mut self, start: i64, at: usize) -> Read<Option<i64>> {
        if start == 0 {
            self.flaw();
            return Ok(None);
        }
        let mut reader = Reader::new(&self.data, at, self);
        reader.back(11);
        if let Some(found) = find(reader.read(20), b"xref") {
            return Ok(Some(start - (10 - found as i64)));
        }
        let near = self.at(start)?.read(25);
        if let Some(look) = near.iter().position(u8::is_ascii_digit) {
            return Ok(Some(start + look as i64));
        }
        self.flaw();
        if !self.trailer.has("Root") {
            return Err(Fault::Wrong);
        }
        self.rebuild()?;
        Ok(None)
    }

    /// Finds the objects themselves.
    fn rebuild(&mut self) -> Read<()> {
        let mut places = Places { offsets: IndexMap::new(), ..self.places.take() };
        if self.data.len() > MOST_BYTES {
            return Err(Fault::Limit);
        }
        let mut count = 0;
        for (number, generation, at) in objects(&self.data) {
            count += 1;
            if count > MOST_ENTRIES {
                return Err(Fault::Limit);
            }
            places.set(generation, number, at);
        }
        let found: Vec<(u32, i64)> =
            places.offsets.values().flat_map(|numbers| numbers.iter().map(|(number, at)| (*number, *at))).collect();
        self.places.replace(places);
        let mut trailers = Vec::new();
        for (number, at) in found {
            match self.look_into(number, at, &mut count) {
                Ok(Some(trailer)) => trailers.push((at, trailer)),
                Err(Fault::Limit) => return Err(Fault::Limit),
                _ => {}
            }
        }
        let mut from = 0;
        while let Some(at) = find(&self.data[from..], b"trailer") {
            from += at + 7;
            let at = from + self.data[from..].iter().take_while(|b| white(**b)).count();
            if self.data[at..].starts_with(b"<<") && at + 2 < self.data.len() {
                let trailer = Reader::new(&self.data, at, self).object()?;
                trailers.push((at as i64, trailer.dict().ok_or(Fault::Other)?.clone()));
            }
        }
        trailers.sort_by_key(|(at, _)| *at);
        for (key, value) in trailers.into_iter().flat_map(|(_, trailer)| trailer.0) {
            self.trailer.set(&key, value);
        }
        Ok(())
    }

    /// What the object at `at` says about others: a trailer, or the objects that
    /// are in it.
    fn look_into(&self, number: u32, at: i64, count_of_all: &mut usize) -> Read<Option<Dict>> {
        let mut reader = self.at(at)?;
        reader.header()?;
        let object = reader.object()?;
        let dict = object.dict().ok_or(Fault::Other)?;
        if dict.raw("Type").is_some_and(|kind| kind.is_name("XRef")) {
            let entries = TRAILER.iter().filter_map(|key| Some(((*key).into(), dict.raw(key)?.clone())));
            return Ok(Some(Dict(entries.collect())));
        }
        if !dict.raw("Type").is_some_and(|kind| kind.is_name("ObjStm")) {
            return Ok(None);
        }
        let data = self.unpack(object.stream().ok_or(Fault::Other)?)?;
        let mut reader = Reader::new(&data, 0, self);
        while let Some(inner) = count(reader.word(64)) {
            reader.skip_space();
            if count(reader.word(64)).is_none() {
                break;
            }
            if let Ok(inner) = u32::try_from(inner) {
                self.places.borrow_mut().packed.insert(inner, number);
            }
            *count_of_all += 1;
            if *count_of_all > MOST_ENTRIES {
                return Err(Fault::Limit);
            }
        }
        Ok(None)
    }

    /// Repairs a table whose first number is wrong.
    fn correct_numbers(&mut self) -> Read<()> {
        let shift = self.places.borrow().shift;
        if shift == 0 {
            return Ok(());
        }
        let generations: Vec<i64> = self.places.borrow().offsets.keys().copied().filter(|g| *g != 65535).collect();
        for generation in generations {
            let mut entries: Vec<(u32, i64)> =
                self.places.borrow().offsets[&generation].iter().map(|(number, at)| (*number, *at)).collect();
            entries.sort_unstable();
            for (number, at) in entries {
                match self.at(at)?.header() {
                    Ok((right, _)) if right == i64::from(number) - shift => {
                        self.flaw();
                        let mut places = self.places.borrow_mut();
                        let numbers = places.offsets.entry(generation).or_default();
                        numbers.swap_remove(&number);
                        numbers.insert(right as u32, at);
                    }
                    Err(Fault::Number) => return self.rebuild(),
                    Err(fault) => return Err(fault),
                    Ok(_) => {}
                }
            }
        }
        Ok(())
    }

    /// Forgets places where no object starts.
    fn drop_wrong_places(&self) -> Read<()> {
        let mut places = self.places.take();
        let mut result = Ok(());
        for (_, numbers) in places.offsets.iter_mut().filter(|(generation, _)| **generation != 65535) {
            numbers.retain(|_, at| match self.at(*at).and_then(|mut reader| reader.header()) {
                Err(Fault::Number) => false,
                Err(fault) => {
                    result = Err(fault);
                    true
                }
                Ok(_) => true,
            });
        }
        self.places.replace(places);
        result
    }
}
