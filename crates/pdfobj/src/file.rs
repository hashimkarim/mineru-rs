//! The objects of a file and its pages, as `PdfReader` of pypdf gives them.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::crypt::Crypt;
use crate::lexer::white;
use crate::parse::{Fault, Read, Reader};
use crate::tables::Places;
use crate::{Dict, Id, Object};

/// The data of an object stream, and the numbers and places of what is in it.
type Members = Rc<(Vec<u8>, Vec<(u32, usize)>)>;

/// What a number stands for: nothing if the file has no such object.
type Found = Read<Option<Rc<Object>>>;

pub struct File {
    pub(crate) data: Vec<u8>,
    pub(crate) places: RefCell<Places>,
    pub trailer: Dict,
    crypt: Option<Crypt>,
    /// The tables have been read, so that objects can be found.
    is_open: bool,
    objects: RefCell<HashMap<Id, Found>>,
    members: RefCell<HashMap<u32, Read<Option<Members>>>>,
    /// Objects that are being read.
    busy: RefCell<HashSet<Id>>,
    pub pages: Vec<Page>,
    is_flawed: Cell<bool>,
    is_broken: Cell<bool>,
    /// Objects with flaws.
    flawed: RefCell<HashSet<Id>>,
}

/// A page with what it inherits.
#[derive(Clone, Debug)]
pub struct Page {
    /// `None` for a page that is not an object of its own.
    pub id: Option<Id>,
    pub dict: Dict,
}

const INHERITED: [&str; 4] = ["Resources", "MediaBox", "CropBox", "Rotate"];
const MOST_LEVELS: usize = 100;
const MOST_PAGES: usize = 100_000;
/// How many objects are looked at to find the first one of a document.
const MOST_ROOTS: usize = 10_000;

impl File {
    /// `None` if there are no tables or they cannot be repaired. A file whose
    /// pages cannot be read has none.
    pub fn open(data: Vec<u8>) -> Option<Self> {
        let mut file = File {
            data,
            places: RefCell::default(),
            trailer: Dict::default(),
            crypt: None,
            is_open: false,
            objects: RefCell::default(),
            members: RefCell::default(),
            busy: RefCell::default(),
            pages: Vec::new(),
            is_flawed: Cell::new(false),
            is_broken: Cell::new(false),
            flawed: RefCell::default(),
        };
        file.read_tables().ok()?;
        file.is_open = true;
        if file.trailer.has("Encrypt") {
            file.unlock()?;
        }
        file.pages = file.read_pages().unwrap_or_else(|_| {
            file.is_flawed.set(true);
            Vec::new()
        });
        file.is_broken.set(false);
        Some(file)
    }

    fn unlock(&mut self) -> Option<()> {
        let Some(Object::Dict(dict)) = self.get(&self.trailer, "Encrypt") else { return None };
        let id = match self.get(&self.trailer, "ID") {
            Some(Object::Array(items)) => match items.first().map(|i| self.resolve(i)) {
                Some(Object::Str(id)) => id,
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        self.crypt = Some(Crypt::new(&dict, &id, |d, k| self.get(d, k))?);
        Some(())
    }

    /// Whether nothing can be read without a password.
    pub fn is_locked(&self) -> bool {
        self.crypt.as_ref().is_some_and(Crypt::is_locked)
    }

    // ---- pages ----

    fn root(&self) -> Read<Dict> {
        let is_catalog = |dict: &Dict| dict.raw("Type").is_some_and(|kind| kind.is_name("Catalog"));
        let root = match self.trailer.raw("Root") {
            Some(Object::Ref(id)) => self.find(*id)?.and_then(|root| root.dict().cloned()),
            root => root.and_then(|root| root.dict().cloned()),
        };
        let root = root.unwrap_or_default();
        if is_catalog(&root) {
            return Ok(root);
        }
        self.flaw();
        let size = self.trailer.raw("Size").and_then(Object::int).unwrap_or(0);
        for number in 1..=u32::try_from(size).unwrap_or(0) {
            if number as usize > MOST_ROOTS {
                return Err(Fault::Limit);
            }
            if let Ok(Some(object)) = self.find((number, 0))
                && let Some(dict) = object.dict().filter(|dict| is_catalog(dict))
            {
                return Ok(dict.clone());
            }
        }
        if root.has("Pages") { Ok(root) } else { Err(Fault::Wrong) }
    }

    fn read_pages(&self) -> Read<Vec<Page>> {
        let root = self.root()?;
        let node = root.raw("Pages").ok_or(Fault::Wrong)?;
        let id = if let Object::Ref(id) = node { Some(*id) } else { None };
        let dict = self.value(node)?.and_then(|node| node.dict().cloned()).ok_or(Fault::Wrong)?;
        let mut pages = Vec::new();
        self.collect_pages(id, dict, &Dict::default(), &mut Vec::new(), &mut (&mut pages, 0))?;
        Ok(pages)
    }

    /// Adds the pages of a node. The same page can be there many times.
    fn collect_pages(
        &self,
        id: Option<Id>,
        mut dict: Dict,
        inherited: &Dict,
        above: &mut Vec<Option<Id>>,
        found: &mut (&mut Vec<Page>, usize),
    ) -> Read<()> {
        if above.len() > MOST_LEVELS {
            return Err(Fault::Limit);
        }
        let kind = match dict.raw("Type") {
            Some(kind) => self.value(kind)?,
            None => None,
        };
        let is_node = match (&kind, dict.raw("Type")) {
            (Some(kind), _) if kind.is_name("Pages") => true,
            (Some(kind), _) if kind.is_name("Page") => false,
            (_, Some(_)) => return Ok(()),
            _ => dict.has("Kids"),
        };
        for key in INHERITED {
            if let Some(value) = inherited.raw(key).filter(|_| !dict.has(key)) {
                dict.set(key.as_bytes(), value.clone());
            }
        }
        if !is_node {
            found.0.push(Page { id, dict });
            return Ok(());
        }
        let kids = match dict.raw("Kids") {
            Some(kids) => self.value(kids)?,
            None => return Ok(()),
        };
        let kids = match kids.as_deref() {
            Some(Object::Array(kids)) => kids,
            Some(Object::Null) => return Ok(()),
            _ => return Err(Fault::Wrong),
        };
        above.push(id);
        for kid in kids {
            let id = if let Object::Ref(id) = kid { Some(*id) } else { None };
            if id.is_some() && above.contains(&id) {
                return Err(Fault::Wrong);
            }
            let Some(kid) = self.value(kid)? else { continue };
            let Some(kid) = kid.dict().filter(|kid| !kid.0.is_empty()) else { continue };
            found.1 += 1;
            if found.1 > MOST_PAGES {
                return Err(Fault::Limit);
            }
            self.collect_pages(id, kid.clone(), &dict, above, found)?;
        }
        above.pop();
        Ok(())
    }

    // ---- objects ----

    /// An object, or null for one that is not there or cannot be read.
    pub fn object(&self, id: Id) -> Rc<Object> {
        self.find(id).ok().flatten().unwrap_or_else(|| Rc::new(Object::Null))
    }

    /// Whether the file has an object with this number, be it null.
    pub fn has(&self, id: Id) -> bool {
        !matches!(self.find(id), Ok(None))
    }

    /// Notes something that a strict reader refuses.
    pub(crate) fn flaw(&self) {
        self.is_flawed.set(true);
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

    /// Reads something that is worth nothing if one of the objects that it needs
    /// cannot be read.
    pub fn carefully<T>(&self, read: impl FnOnce(&Self) -> Option<T>) -> Option<T> {
        let was = self.is_broken.replace(false);
        let out = read(self);
        let is_broken = self.is_broken.replace(was);
        out.filter(|_| !is_broken)
    }

    /// Notes that something cannot be read.
    pub(crate) fn break_off(&self) {
        self.is_broken.set(true);
    }

    /// A value, which a reference is followed for.
    fn value(&self, object: &Object) -> Found {
        match object {
            Object::Ref(id) => self.find(*id),
            object => Ok(Some(Rc::new(object.clone()))),
        }
    }

    /// Keeps an object that was read with a table.
    pub(crate) fn keep(&self, number: i64, generation: i64, object: Object) {
        if let (Ok(number), Ok(generation)) = (u32::try_from(number), u16::try_from(generation)) {
            self.objects.borrow_mut().insert((number, generation), Ok(Some(Rc::new(object))));
        }
    }

    /// Where the next object after `from` starts, or `end`.
    pub(crate) fn next_place(&self, from: usize, end: usize) -> usize {
        let places = self.places.borrow();
        let places = places.offsets.values().flat_map(|numbers| numbers.values());
        let places = places.filter_map(|at| usize::try_from(*at).ok());
        places.filter(|at| from < *at && *at <= end).min().unwrap_or(end)
    }

    pub(crate) fn find(&self, id: Id) -> Found {
        let known = self.objects.borrow().get(&id).cloned();
        if let Some(known) = known {
            if self.flawed.borrow().contains(&id) {
                self.flaw();
            }
            self.is_broken.set(self.is_broken.get() || known.is_err());
            return known;
        }
        if !self.is_open {
            return Err(Fault::Other);
        }
        if !self.busy.borrow_mut().insert(id) {
            // it needs itself
            return Err(Fault::Limit);
        }
        let was = self.is_flawed.replace(false);
        let is_packed = id.1 == 0 && self.places.borrow().packed.contains_key(&id.0);
        let found = if is_packed { self.unpack_object(id.0) } else { self.read_object(id) };
        self.busy.borrow_mut().remove(&id);
        if self.is_flawed.get() || !matches!(found, Ok(Some(_))) {
            self.flawed.borrow_mut().insert(id);
            self.flaw();
        }
        self.is_flawed.set(was || self.is_flawed.get());
        self.is_broken.set(self.is_broken.get() || found.is_err());
        self.objects.borrow_mut().insert(id, found.clone());
        found
    }

    /// Reads an object where the table says that it is, or where one with its
    /// number starts.
    fn read_object(&self, id: Id) -> Found {
        let (number, generation) = (i64::from(id.0), i64::from(id.1));
        let place = {
            let places = self.places.borrow();
            let place = places.get(generation, id.0);
            if place.is_some() && places.is_free(generation, id.0) {
                return Ok(Some(Rc::new(Object::Null)));
            }
            place
        };
        let mut reader = match place {
            Some(at) => {
                let at = usize::try_from(at).map_err(|_| Fault::Other)?;
                let mut reader = Reader::new(&self.data, at, self);
                let place_is_wrong = reader.header() != Ok((number, generation));
                if place_is_wrong && let Some((at, _)) = self.search(id) {
                    self.places.borrow_mut().set(generation, id.0, at);
                    reader.at = at;
                    reader.header()?;
                } else if place_is_wrong {
                    self.flaw();
                }
                reader
            }
            None => {
                let Some((at, end)) = self.search(id) else { return Ok(None) };
                self.places.borrow_mut().set(generation, id.0, at);
                let mut reader = Reader::new(&self.data, end + 1, self);
                reader.skip_space();
                reader
            }
        };
        let mut object = reader.object()?;
        if let Some(crypt) = &self.crypt {
            if crypt.is_locked() {
                return Err(Fault::Wrong);
            }
            crypt.open(id, &mut object);
        }
        Ok(Some(Rc::new(object)))
    }

    /// Where `12 0 obj` starts and ends.
    fn search(&self, id: Id) -> Option<(usize, usize)> {
        let (number, generation) = (id.0.to_string(), id.1.to_string());
        let is_space = |at: usize| self.data.get(at).is_some_and(|b| white(*b) && *b != 0 || *b == 11);
        let spaces = |mut at: usize| {
            while is_space(at) {
                at += 1;
            }
            at
        };
        let mut from = 0;
        loop {
            let found = self.data.get(from..)?.windows(number.len()).position(|w| w == number.as_bytes())?;
            let start = from + found;
            from = start + 1;
            let end = start + number.len();
            if start == 0 || !is_space(start - 1) || !is_space(end) {
                continue;
            }
            let at = spaces(end);
            let end = at + generation.len();
            if !self.data[at..].starts_with(generation.as_bytes()) || !is_space(end) {
                continue;
            }
            let at = spaces(end);
            if self.data[at..].starts_with(b"obj") {
                return Some((start, at + 3));
            }
        }
    }

    /// Reads an object out of the stream that it is in, and all others there.
    fn unpack_object(&self, number: u32) -> Found {
        let null = || Ok(Some(Rc::new(Object::Null)));
        let container = self.places.borrow().packed[&number];
        let known = self.members.borrow().get(&container).cloned();
        let members = known.unwrap_or_else(|| {
            let members = self.members(container);
            self.members.borrow_mut().insert(container, members.clone());
            members
        });
        let Some(members) = members? else { return null() };
        let (data, places) = &*members;
        let mut found = None;
        for (other, at) in places {
            let known = self.objects.borrow().get(&(*other, 0)).cloned();
            if let Some(Ok(Some(known))) = known {
                if *other == number {
                    found = Some(known);
                }
                continue;
            }
            let mut reader = Reader::new(data, *at, self);
            reader.skip_space();
            let object = match reader.object() {
                Err(Fault::Stream) => {
                    self.flaw();
                    Object::Null
                }
                object => object?,
            };
            let object = Rc::new(object);
            if self.places.borrow().packed.get(other) == Some(&container) {
                self.objects.borrow_mut().insert((*other, 0), Ok(Some(object.clone())));
            }
            if *other == number {
                found = Some(object);
            }
        }
        if found.is_none() {
            self.flaw();
        }
        found.map_or_else(null, |found| Ok(Some(found)))
    }

    fn members(&self, container: u32) -> Read<Option<Members>> {
        let object = self.find((container, 0))?;
        let stream = object.as_ref().and_then(|object| object.stream());
        let Some(stream) = stream.filter(|s| s.dict.raw("Type").is_some_and(|kind| kind.is_name("ObjStm"))) else {
            self.flaw();
            return Ok(None);
        };
        let data = self.unpack(stream)?;
        let number = |key: &str| stream.dict.raw(key).and_then(Object::int).ok_or(Fault::Wrong);
        let (count, first) = (number("N")?, number("First")?);
        let size = data.len() as i64;
        if count < 0 || !(0..=size).contains(&first) {
            self.flaw();
            return Ok(None);
        }
        if count > size / 3 {
            self.flaw();
        }
        let mut reader = Reader::new(&data, 0, self);
        let (mut places, mut last) = (Vec::new(), -1);
        for _ in 0..count.min(size / 3) {
            reader.skip_space();
            let number = reader.number()?.number().unwrap_or(0.0) as i64;
            reader.skip_space();
            let at = reader.number()?.number().unwrap_or(0.0) as i64;
            reader.skip_space();
            if number < 0 || at < 0 || first + at > size {
                self.flaw();
                continue;
            }
            if at <= last {
                return Err(Fault::Wrong);
            }
            last = at;
            places.push((u32::try_from(number).unwrap_or(u32::MAX), (first + at) as usize));
        }
        Ok(Some(Rc::new((data, places))))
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
}
