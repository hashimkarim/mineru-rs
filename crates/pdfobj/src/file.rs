//! Cross-reference tables and the page tree.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::crypt::Crypt;
use crate::lexer::{Lexer, white};
use crate::{Dict, Id, Object, Stream};

#[derive(Clone, Copy, Debug)]
enum Place {
    Offset(usize, u16),
    /// Number of the object stream and the position in it.
    Packed(u32, usize),
}

/// The numbers of a object stream's members and where they start.
type Packed = Rc<(Vec<u8>, Vec<(u32, usize)>)>;

pub struct File {
    data: Vec<u8>,
    places: HashMap<u32, Place>,
    pub trailer: Dict,
    crypt: Option<Crypt>,
    objects: RefCell<HashMap<u32, Rc<Object>>>,
    packed: RefCell<HashMap<u32, Option<Packed>>>,
    pub pages: Vec<Page>,
    is_flawed: Cell<bool>,
    /// Objects with flaws, by their numbers.
    flawed: RefCell<HashSet<u32>>,
}

/// A page with what it inherits.
#[derive(Clone, Debug)]
pub struct Page {
    /// `None` for a page that is not an object of its own.
    pub id: Option<Id>,
    pub dict: Dict,
}

const INHERITED: [&str; 4] = ["Resources", "MediaBox", "CropBox", "Rotate"];

/// Whether the last `%%EOF` comes after the place of the cross-reference table.
/// Otherwise the file was cut off, and is read as one without objects.
fn has_end(data: &[u8]) -> bool {
    let mut lines = data.rsplit(|b| matches!(b, b'\r' | b'\n')).filter(|line| !line.is_empty()).peekable();
    let Some(last) = lines.peek().copied() else { return false };
    let mut before: &[u8] = &[];
    if let Some(at) = find(last, b"%%EOF") {
        before = &last[..at];
        lines.next();
    } else if [&b"%%EO"[..], b"%%E", b"%%", b"%"].iter().any(|cut| last.trim_ascii_end().ends_with(cut)) {
        lines.next();
    } else if !lines.any(|line| line.starts_with(b"%%EOF")) {
        return false;
    }
    let mut line = before.trim_ascii();
    if line.is_empty() {
        let Some(above) = lines.find(|line| !line.starts_with(b"%%EOF")) else { return false };
        line = above.trim_ascii();
    }
    let number = line.strip_prefix(b"startxref").unwrap_or(line).trim_ascii();
    !number.is_empty() && number.iter().all(u8::is_ascii_digit)
}

impl File {
    /// `None` if the file's end is missing, there is no page tree or a password
    /// is needed.
    pub fn open(data: Vec<u8>) -> Option<Self> {
        if !has_end(&data) {
            return None;
        }
        let mut file = File {
            data,
            places: HashMap::new(),
            trailer: Dict::default(),
            crypt: None,
            objects: RefCell::default(),
            packed: RefCell::default(),
            pages: Vec::new(),
            is_flawed: Cell::new(false),
            flawed: RefCell::default(),
        };
        let complete = file.read_tables().is_some() && file.prepare().is_some() && !file.pages.is_empty();
        if !complete {
            file.is_flawed.set(true);
            file.rebuild();
            file.prepare()?;
        }
        Some(file)
    }

    fn prepare(&mut self) -> Option<()> {
        self.objects.borrow_mut().clear();
        self.flawed.borrow_mut().clear();
        self.packed.borrow_mut().clear();
        self.crypt = None;
        if let Some(Object::Dict(dict)) = self.get(&self.trailer, "Encrypt") {
            let id = match self.get(&self.trailer, "ID") {
                Some(Object::Array(items)) => match items.first().map(|i| self.resolve(i)) {
                    Some(Object::Str(id)) => id,
                    _ => Vec::new(),
                },
                _ => Vec::new(),
            };
            self.crypt = Some(Crypt::new(&dict, &id, |d, k| self.get(d, k))?);
            self.objects.borrow_mut().clear();
            self.packed.borrow_mut().clear();
        }
        let root = self.get(&self.trailer, "Root")?;
        let root = root.dict()?;
        let mut pages = Vec::new();
        self.collect_pages(root.raw("Pages")?, &Dict::default(), &mut HashSet::new(), &mut pages, 0);
        self.pages = pages;
        Some(())
    }

    fn collect_pages(
        &self,
        node: &Object,
        inherited: &Dict,
        seen: &mut HashSet<Id>,
        pages: &mut Vec<Page>,
        depth: usize,
    ) {
        let id = if let Object::Ref(id) = node { Some(*id) } else { None };
        if depth > 200 || id.is_some_and(|id| !seen.insert(id)) {
            return;
        }
        let Object::Dict(mut dict) = self.resolve(node) else { return };
        let kids = self.get(&dict, "Kids");
        for key in INHERITED {
            if !dict.has(key)
                && let Some(value) = inherited.raw(key)
            {
                dict.set(key.as_bytes(), value.clone());
            }
        }
        match kids {
            Some(Object::Array(kids)) if !dict.raw("Type").is_some_and(|t| t.is_name("Page")) => {
                for kid in &kids {
                    self.collect_pages(kid, &dict, seen, pages, depth + 1);
                }
            }
            _ => pages.push(Page { id, dict }),
        }
    }

    // ---- objects ----

    pub fn object(&self, id: Id) -> Rc<Object> {
        if let Some(object) = self.objects.borrow().get(&id.0) {
            if self.flawed.borrow().contains(&id.0) {
                self.is_flawed.set(true);
            }
            return object.clone();
        }
        let was = self.is_flawed.replace(false);
        let object = Rc::new(self.load(id).unwrap_or(Object::Null));
        if self.is_flawed.get() {
            self.flawed.borrow_mut().insert(id.0);
        }
        self.is_flawed.set(was || self.is_flawed.get());
        self.objects.borrow_mut().insert(id.0, object.clone());
        object
    }

    /// Whether the file has an object with this number, be it null.
    pub fn has(&self, id: Id) -> bool {
        self.places.contains_key(&id.0)
    }

    /// Whether something read so far breaks the rules: a key with two values,
    /// a reference to an object that is not there, a stream without a length or
    /// tables that had to be made anew.
    pub fn is_flawed(&self) -> bool {
        self.is_flawed.get()
    }

    /// Reads something whose flaws do not count.
    pub fn leniently<T>(&self, read: impl FnOnce(&Self) -> T) -> T {
        let was = self.is_flawed.get();
        let out = read(self);
        self.is_flawed.set(was);
        out
    }

    fn read_object(&self, lexer: &mut Lexer) -> Option<Object> {
        let object = lexer.object();
        if lexer.has_repeated_key {
            self.is_flawed.set(true);
        }
        object
    }

    fn load(&self, id: Id) -> Option<Object> {
        let Some(place) = self.places.get(&id.0) else {
            self.is_flawed.set(true);
            return None;
        };
        match *place {
            Place::Offset(at, generation) => {
                let (found, mut object) = self.indirect(at)?;
                if found != id.0 {
                    return None;
                }
                if let Some(crypt) = &self.crypt {
                    crypt.open((id.0, generation), &mut object);
                }
                Some(object)
            }
            Place::Packed(container, index) => {
                let packed = self.unpack(container)?;
                let (data, members) = &*packed;
                let member =
                    members.get(index).filter(|m| m.0 == id.0).or_else(|| members.iter().find(|m| m.0 == id.0))?;
                self.read_object(&mut Lexer::new(data, member.1))
            }
        }
    }

    fn unpack(&self, id: u32) -> Option<Packed> {
        if let Some(packed) = self.packed.borrow().get(&id) {
            return packed.clone();
        }
        let packed = (|| {
            if !matches!(self.places.get(&id)?, Place::Offset(..)) {
                return None;
            }
            let object = self.object((id, 0));
            let stream = object.stream()?;
            let count = self.get(&stream.dict, "N")?.int()?;
            let first = usize::try_from(self.get(&stream.dict, "First")?.int()?).ok()?;
            let data = self.decode(stream)?;
            let mut lexer = Lexer::new(&data, 0);
            let mut members = Vec::new();
            for _ in 0..count {
                let Some(number) = lexer.unsigned() else { break };
                let Some(offset) = lexer.unsigned() else { break };
                members.push((number as u32, first + offset as usize));
            }
            Some(Rc::new((data, members)))
        })();
        self.packed.borrow_mut().insert(id, packed.clone());
        packed
    }

    /// Reads `12 0 obj … endobj` at an offset.
    fn indirect(&self, at: usize) -> Option<(u32, Object)> {
        let mut lexer = Lexer::new(&self.data, at);
        let number = u32::try_from(lexer.unsigned()?).ok()?;
        lexer.unsigned()?;
        if !lexer.eat(b"obj") {
            return None;
        }
        let object = self.read_object(&mut lexer).unwrap_or(Object::Null);
        let Object::Dict(dict) = object else { return Some((number, object)) };
        if !lexer.eat(b"stream") {
            return Some((number, Object::Dict(dict)));
        }
        if lexer.peek() == Some(b'\r') {
            lexer.at += 1;
        }
        if lexer.peek() == Some(b'\n') {
            lexer.at += 1;
        }
        let start = lexer.at;
        let length = self.get(&dict, "Length").and_then(|v| v.int());
        if length.is_none() {
            self.is_flawed.set(true);
        }
        let length = length.and_then(|v| usize::try_from(v).ok());
        let end = length
            .and_then(|n| start.checked_add(n))
            .filter(|end| *end <= self.data.len() && Lexer::new(&self.data, *end).eat(b"endstream"));
        let end = end.unwrap_or_else(|| {
            let rest = &self.data[start..];
            let mut end = start + find(rest, b"endstream").or_else(|| find(rest, b"endobj")).unwrap_or(rest.len());
            if end > start && self.data[end - 1] == b'\n' {
                end -= 1;
            }
            if end > start && self.data[end - 1] == b'\r' {
                end -= 1;
            }
            end
        });
        Some((number, Object::Stream(Stream { dict, raw: self.data[start..end].to_vec() })))
    }

    /// Follows references until there is a value.
    pub fn resolve(&self, object: &Object) -> Object {
        let mut object = object.clone();
        for _ in 0..32 {
            let Object::Ref(id) = object else { return object };
            object = (*self.object(id)).clone();
        }
        Object::Null
    }

    /// The resolved value of a key.
    pub fn get(&self, dict: &Dict, key: &str) -> Option<Object> {
        dict.raw(key).map(|value| self.resolve(value))
    }

    /// A key's value if it is a dictionary (or a stream's).
    pub fn get_dict(&self, dict: &Dict, key: &str) -> Option<Dict> {
        self.get(dict, key)?.dict().cloned()
    }

    /// The numbers of an array.
    pub fn numbers(&self, dict: &Dict, key: &str) -> Option<Vec<f64>> {
        self.get(dict, key)?.array()?.iter().map(|v| self.resolve(v).number()).collect()
    }

    /// The content of a page or a form, its parts ending in line breaks.
    pub fn content(&self, page: &Dict) -> Option<Vec<u8>> {
        match self.get(page, "Contents")? {
            Object::Stream(stream) => self.decode(&stream),
            Object::Array(parts) => {
                let mut data = Vec::new();
                for part in &parts {
                    if let Object::Stream(stream) = self.resolve(part) {
                        data.extend(self.decode(&stream)?);
                    }
                    if data.last() != Some(&b'\n') {
                        data.push(b'\n');
                    }
                }
                Some(data)
            }
            _ => None,
        }
    }

    // ---- cross-reference tables ----

    fn read_tables(&mut self) -> Option<()> {
        let tail = self.data.len().saturating_sub(2048);
        let at = tail + rfind(&self.data[tail..], b"startxref")?;
        let mut next = Lexer::new(&self.data, at + 9).unsigned().map(|v| v as usize);
        let mut seen = HashSet::new();
        // Offsets count from the header, which some files have rubbish before.
        let shift = find(&self.data[..self.data.len().min(1024)], b"%PDF-").unwrap_or(0);
        while let Some(at) = next {
            if !seen.insert(at) {
                break;
            }
            let at = if self.is_table(at) { at } else { at.checked_add(shift).filter(|at| self.is_table(*at))? };
            let (trailer, previous) = self.read_table(at, shift)?;
            for (key, value) in trailer.0 {
                if !self.trailer.0.iter().any(|(k, _)| *k == key) {
                    self.trailer.0.push((key, value));
                }
            }
            next = previous;
        }
        self.trailer.has("Root").then_some(())
    }

    fn is_table(&self, at: usize) -> bool {
        if at >= self.data.len() {
            return false;
        }
        let mut lexer = Lexer::new(&self.data, at);
        lexer.eat(b"xref") || (lexer.unsigned().is_some() && lexer.unsigned().is_some() && lexer.eat(b"obj"))
    }

    fn read_table(&mut self, at: usize, shift: usize) -> Option<(Dict, Option<usize>)> {
        let mut lexer = Lexer::new(&self.data, at);
        let mut found = Vec::new();
        let trailer = if lexer.eat(b"xref") {
            while !lexer.eat(b"trailer") {
                let mut first = lexer.unsigned()? as u32;
                let count = lexer.unsigned()?;
                for i in 0..count {
                    let offset = lexer.unsigned()? as usize;
                    let generation = lexer.unsigned()?;
                    lexer.skip_space();
                    let used = lexer.peek()? == b'n';
                    lexer.at += 1;
                    // Tables that start at 1 though their first entry is that of 0.
                    if i == 0 && first == 1 && !used && generation == 65535 {
                        first = 0;
                    }
                    if used {
                        found.push((first + i as u32, Place::Offset(offset + shift, generation as u16)));
                    }
                }
            }
            let Object::Dict(trailer) = lexer.object()? else { return None };
            trailer
        } else {
            let (_, Object::Stream(stream)) = self.indirect(at)? else { return None };
            let data = self.decode(&stream)?;
            self.read_stream(&stream.dict, &data, shift, &mut found)?;
            stream.dict
        };
        for (number, place) in found {
            self.places.entry(number).or_insert(place);
        }
        if let Some(Object::Int(at)) = trailer.raw("XRefStm")
            && let Ok(at) = usize::try_from(*at)
            && at < self.data.len()
        {
            let _ = self.read_table(at, shift);
        }
        let previous = trailer.raw("Prev").and_then(|v| v.number()).filter(|v| *v > 0.0).map(|v| v as usize);
        Some((trailer, previous))
    }

    fn read_stream(&self, dict: &Dict, data: &[u8], shift: usize, found: &mut Vec<(u32, Place)>) -> Option<()> {
        let widths: Vec<usize> = self.numbers(dict, "W")?.iter().map(|w| *w as usize).collect();
        let [kind, second, third] = widths[..] else { return None };
        let size = self.get(dict, "Size")?.int()? as f64;
        let index = self.numbers(dict, "Index").unwrap_or_else(|| vec![0.0, size]);
        let mut rows = data.chunks_exact((kind + second + third).max(1));
        for range in index.as_chunks::<2>().0 {
            for number in range[0] as u32..(range[0] + range[1]) as u32 {
                let Some(row) = rows.next() else { return Some(()) };
                let value = |from: usize, width: usize| {
                    row[from..from + width].iter().fold(0usize, |sum, b| sum << 8 | usize::from(*b))
                };
                match if kind == 0 { 1 } else { value(0, kind) } {
                    1 => {
                        let at = value(kind, second) + shift;
                        found.push((number, Place::Offset(at, value(kind + second, third) as u16)));
                    }
                    2 => {
                        let container = value(kind, second) as u32;
                        found.push((number, Place::Packed(container, value(kind + second, third))));
                    }
                    _ => {}
                }
            }
        }
        Some(())
    }

    /// Finds the objects of a file whose tables are damaged.
    fn rebuild(&mut self) {
        self.places.clear();
        self.trailer = Dict::default();
        self.objects.borrow_mut().clear();
        self.packed.borrow_mut().clear();
        let mut containers = Vec::new();
        let mut trailers = Vec::new();
        let mut at = 0;
        while let Some(found) = find(&self.data[at..], b"obj") {
            let word = at + found;
            at = word + 3;
            if word >= 3 && &self.data[word - 3..word] == b"end" {
                continue;
            }
            // Go back over `12 0 `.
            let mut start = word;
            let mut fields = 0;
            while fields < 2 {
                let before = start;
                while start > 0 && white(self.data[start - 1]) {
                    start -= 1;
                }
                if start == before && (fields > 0 || word == start) && fields > 0 {
                    break;
                }
                let end = start;
                while start > 0 && self.data[start - 1].is_ascii_digit() {
                    start -= 1;
                }
                if start == end {
                    break;
                }
                fields += 1;
            }
            if fields < 2 {
                continue;
            }
            let mut lexer = Lexer::new(&self.data, start);
            let (Some(number), Some(generation)) = (lexer.unsigned(), lexer.unsigned()) else { continue };
            self.places.insert(number as u32, Place::Offset(start, generation as u16));
            lexer.at = word + 3;
            if lexer.eat(b"<<") {
                lexer.at -= 2;
                if let Some(Object::Dict(dict)) = lexer.object() {
                    match dict.raw("Type").and_then(|t| t.name()) {
                        Some(b"ObjStm") => containers.push(number as u32),
                        Some(b"XRef") => trailers.push(dict),
                        Some(b"Catalog") => {
                            let root = Object::Ref((number as u32, generation as u16));
                            trailers.push(Dict(vec![(b"Root".to_vec(), root)]));
                        }
                        _ => {}
                    }
                }
            }
        }
        at = 0;
        while let Some(found) = find(&self.data[at..], b"trailer") {
            at += found + 7;
            if let Some(Object::Dict(dict)) = Lexer::new(&self.data, at).object() {
                trailers.push(dict);
            }
        }
        for trailer in trailers {
            for (key, value) in trailer.0 {
                if [&b"Root"[..], b"Encrypt", b"ID", b"Info"].contains(&&key[..]) {
                    self.trailer.set(&key, value);
                }
            }
        }
        for container in containers {
            if let Some(packed) = self.unpack(container) {
                for (index, (number, _)) in packed.1.iter().enumerate() {
                    self.places.entry(*number).or_insert(Place::Packed(container, index));
                }
            }
        }
    }
}

fn find(data: &[u8], word: &[u8]) -> Option<usize> {
    data.windows(word.len()).position(|w| w == word)
}

fn rfind(data: &[u8], word: &[u8]) -> Option<usize> {
    data.windows(word.len()).rposition(|w| w == word)
}
