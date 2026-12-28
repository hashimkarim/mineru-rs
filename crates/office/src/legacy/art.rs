//! OfficeArt: the records with the drawings and pictures of old Office files.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use blocks::block::Picture;
use equations::picture::Pictures;
use flate2::{Decompress, FlushDecompress, Status};
use pyext::log::Logger;
use sha2::{Digest, Sha256};

use super::{Counter, i32_at, limit, part, u16_at, u32_at};
use crate::{Result, image};

const LOG: Logger = Logger("office");

/// The largest picture, and all pictures of a file together.
pub const MAX_PICTURE: usize = 128 << 20;
const MAX_PICTURES: usize = 128 << 20;
pub const MAX_ENTRIES: usize = 100_000;
const MAX_DEPTH: usize = 64;

pub const CONTAINER: u16 = 15;
pub const SHAPE_CONTAINER: u16 = 0xf004;
pub const STORE_ENTRY: u16 = 0xf007;
pub const SHAPE: u16 = 0xf00a;
pub const PROPERTIES: u16 = 0xf00b;
pub const MORE_PROPERTIES: u16 = 0xf122;
pub const ANCHOR: u16 = 0xf010;

/// The picture of a shape, and its flags.
pub const PICTURE: u16 = 260;
const FLAGS: u16 = 959;
const HIDDEN: u32 = 0x2_0002;

#[derive(Clone, Copy)]
pub struct Record<'a> {
    pub version: u16,
    pub instance: u16,
    pub kind: u16,
    pub data: &'a [u8],
}

/// The record at a place, if all of it is there.
pub fn record<'a>(data: &'a [u8], at: usize, counter: &Counter) -> Result<Option<Record<'a>>> {
    let (Some(first), Some(kind), Some(size)) = (u16_at(data, at), u16_at(data, at + 2), u32_at(data, at + 4)) else {
        return Ok(None);
    };
    let Some(content) = part(data, at + 8, size as usize) else { return Ok(None) };
    counter.count()?;
    Ok(Some(Record { version: first & 15, instance: first >> 4, kind, data: content }))
}

/// The records of some data, one after the other, up to one that is wrong.
pub struct Records<'a, 'c> {
    data: &'a [u8],
    at: usize,
    counter: &'c Counter,
}

impl<'a, 'c> Records<'a, 'c> {
    pub fn new(data: &'a [u8], counter: &'c Counter) -> Self {
        Self { data, at: 0, counter }
    }
}

impl<'a> Iterator for Records<'a, '_> {
    type Item = Result<Record<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        let found = record(self.data, self.at, self.counter).transpose()?;
        self.at = match &found {
            Ok(record) => self.at + 8 + record.data.len(),
            Err(_) => self.data.len(),
        };
        Some(found)
    }
}

/// The same with the records inside of others, each after the one that it is
/// in.
pub struct Descendants<'a, 'c> {
    open: Vec<Records<'a, 'c>>,
    /// The kinds that are not looked into.
    closed: Range<u16>,
}

impl<'a, 'c> Descendants<'a, 'c> {
    pub fn new(data: &'a [u8], counter: &'c Counter) -> Self {
        Self::without(data, 0..0, counter)
    }

    pub fn without(data: &'a [u8], closed: Range<u16>, counter: &'c Counter) -> Self {
        Self { open: vec![Records::new(data, counter)], closed }
    }
}

impl<'a> Iterator for Descendants<'a, '_> {
    type Item = Result<Record<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(last) = self.open.last_mut() {
            let counter = last.counter;
            match last.next() {
                Some(Ok(record)) => {
                    if record.version == CONTAINER && !self.closed.contains(&record.kind) {
                        if self.open.len() == MAX_DEPTH {
                            self.open.clear();
                            return Some(limit("records are nested too deeply"));
                        }
                        self.open.push(Records::new(record.data, counter));
                    }
                    return Some(Ok(record));
                }
                Some(Err(e)) => {
                    self.open.clear();
                    return Some(Err(e));
                }
                None => drop(self.open.pop()),
            }
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Jpeg,
    Png,
    Tiff,
    Bmp,
    Emf,
    Wmf,
    Gif,
}

impl Format {
    /// The name that a picture of this format would have, and its type.
    pub fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Jpeg => ("picture.jpg", "image/jpeg"),
            Self::Png => ("picture.png", "image/png"),
            Self::Tiff => ("picture.tiff", "image/tiff"),
            Self::Bmp => ("picture.bmp", "image/bmp"),
            Self::Emf => ("picture.emf", "image/emf"),
            Self::Wmf => ("picture.wmf", "image/wmf"),
            Self::Gif => ("picture.gif", "image/gif"),
        }
    }
}

/// A picture as it is in the file.
#[derive(Clone)]
pub struct Blip {
    /// `None` if it is not safe to be read.
    pub data: Option<Arc<[u8]>>,
    pub format: Format,
    /// The size of a drawing in EMU, 914,400 of which are an inch.
    size: Option<[i32; 2]>,
}

/// What tells pictures apart.
pub type Identity = ([u8; 32], Option<[i32; 2]>);

impl Blip {
    pub fn new(data: &[u8], format: Format) -> Self {
        Self { data: Some(data.into()), format, size: None }
    }

    /// The formula that the picture shows.
    pub fn formula(&self, pictures: &mut Pictures) -> Option<String> {
        let (name, kind) = self.format.names();
        pictures.formula(self.data.as_ref()?, name, kind).ok().flatten().filter(|latex| !latex.is_empty())
    }

    /// The picture for a document. `None` if it cannot be read.
    pub fn picture(&self, pictures: Option<&mut Pictures>) -> Result<Option<Picture>> {
        let Some(data) = &self.data else { return Ok(Some(image::limit_placeholder())) };
        let (name, kind) = self.format.names();
        if pictures.is_some_and(|pictures| pictures.formula(data, name, kind).is_err()) {
            return Ok(Some(image::limit_placeholder()));
        }
        let pixels = |emu: i32| ((f64::from(emu) * 200.0 / 914_400.0).round_ties_even() as usize).max(1);
        image::convert_sized(data, name, kind, self.size.map(|[width, height]| (pixels(width), pixels(height))))
    }
}

/// Unpacks data, and says where it ends, if it is not cut. `None` if it is
/// damaged; more than the limit if it is too large.
pub fn inflate(data: &[u8], has_header: bool) -> Option<(Vec<u8>, Option<usize>)> {
    let mut inflate = Decompress::new(has_header);
    let mut out = Vec::with_capacity(data.len().saturating_mul(4).clamp(1 << 12, 1 << 24));
    loop {
        let (read, written) = (inflate.total_in(), inflate.total_out());
        let status = inflate.decompress_vec(&data[read as usize..], &mut out, FlushDecompress::None).ok()?;
        if status == Status::StreamEnd || out.len() > MAX_PICTURE {
            return Some((out, Some(inflate.total_in() as usize)));
        }
        if out.len() == out.capacity() {
            out.reserve(out.len().min(1 << 24));
        } else if (inflate.total_in(), inflate.total_out()) == (read, written) {
            return Some((out, None));
        }
    }
}

/// Unpacks a drawing, with or without the header of zlib.
fn unpack(data: &[u8]) -> Option<Vec<u8>> {
    let whole = |has_header| inflate(data, has_header).filter(|(_, end)| end.is_some()).map(|(out, _)| out);
    whole(false).or_else(|| whole(true))
}

/// The picture in a record, if it is of a kind that is known.
pub fn blip(record: &Record) -> Option<Blip> {
    let body = record.data;
    let format = match record.kind {
        0xf01a => Format::Emf,
        0xf01b => Format::Wmf,
        0xf01d => Format::Jpeg,
        0xf01e => Format::Png,
        0xf01f => Format::Bmp,
        0xf029 => Format::Tiff,
        _ => return None,
    };
    if !matches!(format, Format::Emf | Format::Wmf) {
        let has_two_sums = [1131, 1763, 1761, 1961].contains(&record.instance);
        let start = if has_two_sums { 33 } else { 17 };
        let data = body.get(start..).filter(|data| !data.is_empty())?;
        let data: Arc<[u8]> = if format == Format::Bmp { image::with_header(data).into() } else { data.into() };
        let data = Some(data).filter(|data| data.len() <= MAX_PICTURE);
        return Some(Blip { data, format, size: None });
    }
    let at = if record.instance == if format == Format::Emf { 981 } else { 535 } { 32 } else { 16 };
    let header = part(body, at, 34)?;
    let number = |at| u32_at(header, at).unwrap_or(0) as usize;
    let size = [20, 24].map(|at| i32_at(header, at).unwrap_or(0));
    let packed = &body[at + 34..];
    let packed = &packed[..number(28).min(packed.len())];
    let data = match header[32] {
        _ if number(0) > MAX_PICTURE || packed.len() > MAX_PICTURE => None,
        0 => Some(unpack(packed)?).filter(|data| data.len() <= MAX_PICTURE),
        _ => Some(packed.to_vec()),
    };
    if data.is_none() {
        LOG.warning("a picture is left out: it is too large");
    }
    let size = Some(size).filter(|size| size.iter().all(|side| *side > 0));
    Some(Blip { data: data.map(Arc::from), format, size })
}

/// Keeps the pictures of a file within a limit. The same picture only counts
/// once.
#[derive(Default)]
pub struct Budget {
    used: usize,
    /// The pictures by their digests; `None` for those that are left out.
    known: HashMap<[u8; 32], Option<Arc<[u8]>>>,
}

impl Budget {
    /// Leaves out the picture if there is no room for it, or if a formula in
    /// it is not safe.
    pub fn admit(&mut self, blip: Blip, pictures: Option<&mut Pictures>) -> Blip {
        self.identify(blip, pictures).1
    }

    /// The same with what tells the picture apart.
    pub fn identify(&mut self, mut blip: Blip, pictures: Option<&mut Pictures>) -> (Identity, Blip) {
        let Some(data) = blip.data.take() else { return (([0; 32], blip.size), blip) };
        let digest = Sha256::digest(&data).into();
        let identity = (digest, blip.size);
        if let Some(known) = self.known.get(&digest) {
            blip.data = known.clone();
            return (identity, blip);
        }
        let (name, kind) = blip.format.names();
        let is_good = self.used + data.len() <= MAX_PICTURES
            && pictures.is_none_or(|pictures| pictures.formula(&data, name, kind).is_ok());
        if is_good {
            self.used += data.len();
            blip.data = Some(data);
        } else {
            LOG.warning("a picture is left out: the pictures of the file are too large");
        }
        self.known.insert(digest, blip.data.clone());
        (identity, blip)
    }
}

/// The picture in an entry of a store, or the one in `delayed` that it names.
pub fn entry(body: &[u8], delayed: Option<&[u8]>, counter: &Counter) -> Result<Option<Blip>> {
    if body.len() < 36 {
        return Ok(None);
    }
    let mut found = record(body, 36 + usize::from(body[33]), counter)?;
    if found.is_none()
        && let Some(delayed) = delayed
    {
        let [size, uses, at] = [20, 24, 28].map(|at| u32_at(body, at).unwrap_or(0));
        let end = at as usize + size as usize;
        if uses != 0 && at != u32::MAX && end <= delayed.len() {
            found = record(&delayed[..end], at as usize, counter)?;
        }
    }
    Ok(found.and_then(|record| blip(&record)))
}

/// The first picture in some records.
pub fn first(data: &[u8], counter: &Counter) -> Result<Option<Blip>> {
    for record in Descendants::new(data, counter) {
        let record = record?;
        let found = if record.kind == STORE_ENTRY { entry(record.data, None, counter)? } else { None };
        if let Some(found) = found.or_else(|| blip(&record)) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// The pictures of a store by their numbers, counted from 1.
pub fn store(
    data: &[u8],
    delayed: Option<&[u8]>,
    counter: &Counter,
    budget: &mut Budget,
    mut pictures: Option<&mut Pictures>,
) -> Result<HashMap<u32, Blip>> {
    let mut entries = Vec::new();
    for record in Descendants::new(data, counter) {
        entries.extend(Some(record?).filter(|record| record.kind == STORE_ENTRY));
    }
    let mut out = HashMap::new();
    for (number, record) in (1..).zip(entries.iter().take(MAX_ENTRIES)) {
        if let Some(blip) = entry(record.data, delayed, counter)? {
            out.insert(number, budget.admit(blip, pictures.as_deref_mut()));
        }
    }
    if entries.len() > MAX_ENTRIES {
        LOG.warning(&format!("the pictures after number {MAX_ENTRIES} are left out"));
    }
    Ok(out)
}

/// A shape with a place or a picture.
#[derive(Clone, Copy)]
pub struct Shape {
    pub id: Option<u32>,
    /// The row and the column of its upper left corner, in Excel files.
    pub at: Option<(u16, u16)>,
    /// The number of its picture.
    pub picture: Option<u32>,
    pub is_hidden: bool,
}

fn shape(container: &Record, counter: &Counter) -> Result<Option<Shape>> {
    let mut shape = Shape { id: None, at: None, picture: None, is_hidden: false };
    for child in Records::new(container.data, counter) {
        let child = child?;
        match child.kind {
            SHAPE => shape.id = u32_at(child.data, 0).or(shape.id),
            PROPERTIES | MORE_PROPERTIES => {
                for property in child.data.as_chunks::<6>().0.iter().take(child.instance.into()) {
                    let value = u32_at(property, 2).unwrap_or(0);
                    match u16_at(property, 0).unwrap_or(0) & 0x3fff {
                        PICTURE => shape.picture = Some(value),
                        FLAGS => shape.is_hidden = value & HIDDEN == HIDDEN,
                        _ => {}
                    }
                }
            }
            ANCHOR => {
                let data = Some(child.data).filter(|data| data.len() >= 18);
                shape.at = data.and_then(|data| u16_at(data, 6).zip(u16_at(data, 2)));
            }
            _ => {}
        }
    }
    Ok(Some(shape).filter(|shape| shape.at.is_some() || shape.picture.is_some()))
}

/// The shapes in a drawing.
pub fn shapes(data: &[u8], counter: &Counter) -> Result<Vec<Shape>> {
    let mut out = Vec::new();
    for record in Descendants::new(data, counter) {
        let record = record?;
        if record.kind == SHAPE_CONTAINER {
            out.extend(shape(&record, counter)?);
        }
    }
    Ok(out)
}
