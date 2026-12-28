//! PowerPoint files of 1997 to 2003 (PPT): the port of `ppt/`.

mod convert;
mod kinds;
mod shapes;
mod styles;
mod text;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use blocks::block::Picture;
use equations::picture::Pictures;
use pack::ole::Ole;
use pyext::log::Logger;

use crate::legacy::art::{self, Blip, Budget, Descendants, Record, Records};
use crate::legacy::{Counter, limit, u16_at, u32_at};
use crate::xls::charts;
use crate::{Error, Pages, Result, wrong};
use kinds::*;
use shapes::{BBox, Table};
use text::{Links, Master, Paragraph, Text};

const LOG: Logger = Logger("office");
/// How often a file may have been saved with only what changed.
const MAX_EDITS: usize = 100;
/// All objects of a file together.
const MAX_OBJECTS: usize = 128 << 20;

/// What a slide shows at some place.
struct Element {
    bbox: BBox,
    what: What,
}

enum What {
    Text {
        text: Text,
        is_placeholder: bool,
    },
    Picture(Picture),
    /// LaTeX.
    Equation(String),
    /// HTML, and a picture of it.
    Chart(String, Option<Picture>),
    Table(Table),
}

/// The notes on slides by the identities of these, and those on none.
type Notes = (HashMap<u32, Vec<Paragraph>>, Vec<Vec<Paragraph>>);

#[derive(Default)]
struct Slide {
    elements: Vec<Element>,
    notes: Vec<Paragraph>,
}

struct Presentation {
    slides: Vec<Slide>,
    size: [u32; 2],
}

/// Reads the records of the stream with the presentation.
struct Reader<'a> {
    data: &'a [u8],
    counter: Counter,
}

impl<'a> Reader<'a> {
    fn at(&self, data: &'a [u8], at: usize) -> Result<Option<Record<'a>>> {
        art::record(data, at, &self.counter)
    }

    fn records(&self, data: &'a [u8]) -> Result<Vec<Record<'a>>> {
        Records::new(data, &self.counter).collect()
    }

    /// The records right inside of one.
    fn children(&self, record: &Record<'a>) -> Result<Vec<Record<'a>>> {
        if record.version == art::CONTAINER { self.records(record.data) } else { Ok(Vec::new()) }
    }

    /// All records inside of one.
    fn below(&self, record: &Record<'a>) -> Result<Vec<Record<'a>>> {
        match record.version {
            art::CONTAINER => Descendants::without(record.data, OPAQUE, &self.counter).collect(),
            _ => Ok(Vec::new()),
        }
    }

    /// The first record of a kind inside of one.
    fn find(&self, record: &Record<'a>, kind: u16) -> Result<Option<Record<'a>>> {
        Ok(self.below(record)?.into_iter().find(|child| child.kind == kind))
    }
}

/// Where parts of the presentation are, by their numbers.
type Places = HashMap<u32, usize>;

/// Adds places that are not known yet. Returns whether all of them are good.
fn add_places(places: &mut Places, data: &[u8]) -> bool {
    let mut rest = data;
    while !rest.is_empty() {
        let Some(head) = u32_at(rest, 0) else { return false };
        let count = (head >> 20) as usize;
        let Some(found) = rest.get(4..4 + count * 4).filter(|_| count > 0) else { return false };
        for (number, place) in (head & 0xf_ffff..).zip(found.as_chunks().0) {
            places.entry(number).or_insert(u32::from_le_bytes(*place) as usize);
        }
        rest = &rest[4 + found.len()..];
    }
    true
}

/// The slides, masters or notes that a presentation lists.
#[derive(Clone, Copy)]
enum List {
    Slides = 0,
    Masters = 1,
    Notes = 2,
}

/// What shapes refer to by numbers.
struct Resources {
    pictures: HashMap<u32, Blip>,
    formulas: Pictures,
    equations: HashMap<u32, String>,
    charts: HashMap<u32, String>,
    links: Links,
}

struct File<'a> {
    reader: Reader<'a>,
    document: Record<'a>,
    places: Places,
    size: [u32; 2],
    resources: Resources,
    masters: HashMap<u32, Rc<Master>>,
    /// The master of slides that name none.
    usual: Rc<Master>,
}

/// Follows the edits of a file, from the last one. `None` if that leads
/// nowhere.
fn follow<'a>(reader: &Reader<'a>, last: usize) -> Result<Option<(Record<'a>, Places)>> {
    let mut places = Places::new();
    let mut number = None;
    let mut seen = HashSet::new();
    let mut next = last;
    while next != 0 {
        if !seen.insert(next) {
            return Ok(None);
        }
        let Some(edit) = reader.at(reader.data, next)?.filter(|edit| edit.kind == EDIT) else { return Ok(None) };
        number = number.or(u32_at(edit.data, 16));
        let Some(at) = u32_at(edit.data, 12) else { return Ok(None) };
        let found = reader.at(reader.data, at as usize)?.filter(|found| found.kind == PLACES);
        if !found.is_some_and(|found| add_places(&mut places, found.data)) {
            return Ok(None);
        }
        let before = u32_at(edit.data, 8).unwrap_or(0) as usize;
        if before == next {
            return Ok(None);
        }
        next = before;
        if seen.len() == MAX_EDITS {
            return limit("the file was edited too often");
        }
    }
    let Some(at) = number.and_then(|number| places.get(&number)) else { return Ok(None) };
    let document = reader.at(reader.data, *at)?.filter(|document| document.kind == DOCUMENT);
    Ok(document.map(|document| (document, places)))
}

/// The presentation in its last form, and where its parts are.
fn locate<'a>(reader: &Reader<'a>, user: &[u8]) -> Result<(Record<'a>, Places)> {
    if let Some(found) = follow(reader, u32_at(user, 16).unwrap_or(0) as usize)? {
        return Ok(found);
    }
    LOG.warning("the parts of the presentation are searched for");
    let records = reader.records(reader.data)?;
    let is_document = |record: &&Record| record.kind == DOCUMENT && record.version == art::CONTAINER;
    let Some(document) = records.iter().rfind(is_document) else { return wrong("the file has no presentation") };
    let mut places = Places::new();
    for record in records.iter().filter(|record| record.kind == PLACES) {
        add_places(&mut places, record.data);
    }
    Ok((*document, places))
}

fn listed<'a>(reader: &Reader<'a>, document: &Record<'a>, list: List) -> Result<Vec<Record<'a>>> {
    let all = reader.below(document)?;
    let found = all.iter().find(|record| record.kind == LIST && record.instance == list as u16);
    found.map_or(Ok(Vec::new()), |found| reader.records(found.data))
}

/// The number of a part and its own identity, in an entry of a list.
fn entry(record: &Record) -> Option<(u32, u32)> {
    let number = u32_at(record.data, 0).filter(|number| *number != 0 && record.kind == PERSIST)?;
    Some((number, u32_at(record.data, 12).unwrap_or(0)))
}

fn pictures(reader: &Reader, document: &Record, data: &[u8], formulas: &mut Pictures) -> Result<HashMap<u32, Blip>> {
    let counter = &reader.counter;
    let mut out = HashMap::new();
    let mut budget = Budget::default();
    let entries = reader.below(document)?.into_iter().filter(|record| record.kind == art::STORE_ENTRY);
    for (number, record) in (1..).zip(entries.take(art::MAX_ENTRIES)) {
        let mut blip = None;
        if let Some(at) = u32_at(record.data, 28).map(|at| at as usize).filter(|at| *at < data.len())
            && let Some(found) = art::record(data, at, counter)?
        {
            blip = match found.kind {
                art::STORE_ENTRY => art::entry(found.data, None, counter)?,
                _ => art::blip(&found),
            };
        }
        if blip.is_none() {
            blip = art::entry(record.data, None, counter)?;
        }
        out.extend(blip.map(|blip| (number, budget.admit(blip, Some(formulas)))));
    }
    Ok(out)
}

/// The compound file of an embedded object. `None` if it is damaged.
fn object(record: &Record) -> Result<Option<Vec<u8>>> {
    const TOO_LARGE: &str = "an embedded object is too large";
    if record.kind != OBJECT_DATA {
        return Ok(None);
    }
    let data = match record.instance {
        0 if record.data.len() > art::MAX_PICTURE => return limit(TOO_LARGE),
        0 => record.data.to_vec(),
        1 => {
            let Some(size) = u32_at(record.data, 0).map(|size| size as usize).filter(|size| *size > 0) else {
                return Ok(None);
            };
            if size > art::MAX_PICTURE {
                return limit(TOO_LARGE);
            }
            let packed = &record.data[4..];
            let Some((data, end)) = art::inflate(packed, true) else { return Ok(None) };
            if data.len() > art::MAX_PICTURE {
                return limit(TOO_LARGE);
            }
            // Some programs do not finish the data.
            let is_whole = end.map_or(packed.ends_with(b"\0\0\xff\xff"), |end| end == packed.len());
            if data.len() != size || !is_whole {
                return Ok(None);
            }
            data
        }
        _ => return Ok(None),
    };
    Ok(Some(data).filter(|data| data.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1") && Ole::open(data).is_ok()))
}

impl Resources {
    fn read<'a>(reader: &Reader<'a>, document: &Record<'a>, places: &Places, data: &[u8]) -> Result<Self> {
        let mut formulas = Pictures::default();
        let mut out = Self {
            pictures: pictures(reader, document, data, &mut formulas)?,
            formulas,
            equations: HashMap::new(),
            charts: HashMap::new(),
            links: reader.links(document)?,
        };
        let mut seen = HashSet::new();
        let mut used = 0;
        for atom in reader.below(document)?.iter().filter(|r| r.kind == OBJECT && r.data.len() >= 24) {
            let [kind, id, program, place] = [4, 8, 12, 16].map(|at| u32_at(atom.data, at).unwrap_or(0));
            if kind != 0 || !matches!(program, GRAPH | EQUATION | EXCEL_CHART) || id == 0 || place == 0 {
                continue;
            }
            if !seen.insert(id) {
                continue;
            }
            let record = places.get(&place).map_or(Ok(None), |at| reader.at(reader.data, *at))?;
            let Some(storage) = record.map_or(Ok(None), |record| object(&record))? else {
                LOG.warning(&format!("the embedded object {id} cannot be read"));
                continue;
            };
            used += storage.len();
            if used > MAX_OBJECTS {
                return limit("the embedded objects are too large");
            }
            let (to, found) = match program {
                EQUATION => {
                    let latex = equations::from_object(&storage).map_err(|e| Error::Limit(e.0))?;
                    (&mut out.equations, latex)
                }
                _ => (&mut out.charts, charts::embedded_in(&storage)?),
            };
            match found {
                Some(found) => drop(to.insert(id, found)),
                None => LOG.warning(&format!("what the embedded object {id} shows is not known")),
            }
        }
        Ok(out)
    }

    /// The picture of a shape, or the formula in it.
    fn picture(&mut self, number: Option<u32>) -> Result<Option<What>> {
        let Some(blip) = number.and_then(|number| self.pictures.get(&number)) else { return Ok(None) };
        if let Some(latex) = blip.formula(&mut self.formulas) {
            return Ok(Some(What::Equation(latex)));
        }
        Ok(blip.picture(Some(&mut self.formulas))?.map(What::Picture))
    }
}

fn usual_places(texts: Vec<Text>, width: u32) -> impl Iterator<Item = Element> {
    let right = f64::from(width.saturating_sub(288).max(576));
    let place = move |(i, text): (usize, Text)| {
        let top = 288.0 + i as f64 * 432.0;
        Element { bbox: [288.0, top, right, top + 288.0], what: What::Text { text, is_placeholder: false } }
    };
    texts.into_iter().enumerate().map(place).filter(|element| match &element.what {
        What::Text { text, .. } => !text.paragraphs.is_empty(),
        _ => true,
    })
}

impl<'a> File<'a> {
    fn read(data: &'a [u8], user: &[u8], pictures: &[u8]) -> Result<Self> {
        let reader = Reader { data, counter: Counter::default() };
        if !data.is_empty() && reader.at(data, 0)?.is_none() {
            return wrong("the presentation is cut");
        }
        for record in reader.records(data)? {
            reader.below(&record)?;
        }
        let (document, places) = locate(&reader, user)?;
        if reader.find(&document, PASSWORD)?.is_some() {
            return wrong("the file has a password");
        }
        let size = |record: &Record| {
            let size = [u32_at(record.data, 0)?, u32_at(record.data, 4)?];
            (record.kind == SIZE && size.iter().all(|side| (1..100_000).contains(side))).then_some(size)
        };
        let size = reader.below(&document)?.iter().find_map(size).unwrap_or([5760, 4320]);
        let resources = Resources::read(&reader, &document, &places, pictures)?;
        let mut out = Self { reader, document, places, size, resources, masters: HashMap::new(), usual: Rc::default() };
        out.read_masters()?;
        Ok(out)
    }

    /// The part of the presentation with this number.
    fn part(&self, number: u32) -> Result<Option<Record<'a>>> {
        self.places.get(&number).map_or(Ok(None), |at| self.reader.at(self.reader.data, *at))
    }

    fn read_masters(&mut self) -> Result<()> {
        for (number, id) in listed(&self.reader, &self.document, List::Masters)?.iter().filter_map(entry) {
            let Some(record) = self.part(number)?.filter(|r| id != 0 && matches!(r.kind, MASTER | SLIDE)) else {
                continue;
            };
            if !self.masters.contains_key(&id) {
                let master = Rc::new(self.reader.master(&record)?);
                if self.masters.is_empty() {
                    self.usual = master.clone();
                }
                self.masters.insert(id, master);
            }
        }
        if self.masters.is_empty()
            && let Some(record) = self.reader.records(self.reader.data)?.iter().find(|record| record.kind == MASTER)
        {
            self.usual = Rc::new(self.reader.master(record)?);
        }
        Ok(())
    }

    fn master_of(&self, slide: &Record<'a>) -> Result<Rc<Master>> {
        let id = self.reader.find(slide, SLIDE_ATOM)?.and_then(|atom| u32_at(atom.data, 12));
        Ok(id.and_then(|id| self.masters.get(&id)).unwrap_or(&self.usual).clone())
    }

    /// The records in the data that a program keeps with a shape.
    fn client_data(&self, children: &[Record<'a>]) -> Result<Vec<Record<'a>>> {
        let mut out = Vec::new();
        for child in children.iter().filter(|child| child.kind == CLIENT_DATA) {
            let is_container = child.version == art::CONTAINER;
            out.extend(if is_container { self.reader.below(child)? } else { self.reader.records(child.data)? });
        }
        Ok(out)
    }

    /// A picture that is large enough to matter.
    fn is_large(&self, bbox: BBox) -> bool {
        let [width, height] = self.size.map(f64::from);
        let own = [bbox[2] - bbox[0], bbox[3] - bbox[1]];
        own[0] >= 0.1 * width && own[1] >= 0.1 * height && own[0] * own[1] / (width * height) >= 0.01
    }

    fn elements(&mut self, slide: &Record<'a>, outline: &[Text], master: &Master) -> Result<Vec<Element>> {
        let shapes = self.reader.shapes(slide)?;
        let (tables, is_used) = self.reader.tables(&shapes, outline, master, &self.resources.links)?;
        let table = |table: Table| Element { bbox: table.bbox, what: What::Table(table) };
        let mut out: Vec<Element> = tables.into_iter().map(table).collect();
        for shape in shapes.all.iter().zip(is_used).filter(|(_, is_used)| !is_used).map(|(shape, _)| shape) {
            let children = self.reader.children(&shape.record)?;
            let flags = children.iter().filter(|child| child.kind == art::SHAPE).find(|child| child.data.len() >= 8);
            if flags.and_then(|own| u32_at(own.data, 4)).is_some_and(|flags| flags & BACKGROUND != 0) {
                continue;
            }
            let bbox = shape.bbox;
            let client = self.client_data(&children)?;
            let object = client.iter().find(|r| r.kind == OBJECT_NUMBER).and_then(|r| u32_at(r.data, 0));
            let number = self.reader.properties(&shape.record)?.get(&art::PICTURE).copied();
            if let Some(html) = object.and_then(|id| self.resources.charts.get(&id)).cloned() {
                let preview = match self.resources.picture(number)? {
                    Some(What::Picture(picture)) => Some(picture),
                    _ => None,
                };
                out.push(Element { bbox, what: What::Chart(html, preview) });
                continue;
            }
            if let Some(latex) = object.and_then(|id| self.resources.equations.get(&id)).cloned() {
                out.push(Element { bbox, what: What::Equation(latex) });
                continue;
            }
            let text = self.reader.text_of(&shape.record, outline, master, &self.resources.links)?;
            if let Some(text) = text.filter(|text| !text.paragraphs.is_empty()) {
                let is_placeholder = client.iter().any(|record| record.kind == PLACEHOLDER);
                out.push(Element { bbox, what: What::Text { text, is_placeholder } });
            }
            let picture = self.resources.picture(number)?;
            let shows = |what: &What| !matches!(what, What::Picture(_)) || self.is_large(bbox);
            out.extend(picture.filter(shows).map(|what| Element { bbox, what }));
        }
        if !out.iter().any(|element| matches!(element.what, What::Text { .. })) {
            let texts = self.reader.texts(&self.reader.below(slide)?, master, &self.resources.links)?;
            out.extend(usual_places(texts, self.size[0]));
        }
        Ok(out)
    }

    fn notes(&self) -> Result<Notes> {
        let mut out = Notes::default();
        for (number, _) in listed(&self.reader, &self.document, List::Notes)?.iter().filter_map(entry) {
            let Some(notes) = self.part(number)?.filter(|record| record.kind == NOTES) else { continue };
            let slide = self.reader.find(&notes, NOTES_ATOM)?.and_then(|atom| u32_at(atom.data, 0));
            let mut texts = Vec::new();
            for shape in self.reader.shapes(&notes)?.all {
                texts.extend(self.reader.text_of(&shape.record, &[], &self.usual, &self.resources.links)?);
            }
            let shown = |texts: Vec<Text>| -> Vec<Paragraph> {
                let all = texts.into_iter().flat_map(|text| text.paragraphs);
                // An asterisk stands for the number of the page.
                all.filter(|paragraph| !["", "*"].contains(&pyext::strip(&paragraph.text()))).collect()
            };
            let mut found = shown(texts);
            if found.is_empty() {
                let records = self.reader.below(&notes)?;
                found = shown(self.reader.texts(&records, &self.usual, &self.resources.links)?);
            }
            match slide.filter(|slide| *slide != 0) {
                _ if found.is_empty() => {}
                Some(slide) => drop(out.0.insert(slide, found)),
                None => out.1.push(found),
            }
        }
        Ok(out)
    }

    fn slides(&mut self) -> Result<Vec<Slide>> {
        let (notes, others) = self.notes()?;
        let mut others = others.into_iter();
        let records = listed(&self.reader, &self.document, List::Slides)?;
        // The texts of each slide are after its entry.
        let mut outlines: HashMap<u32, Vec<Record>> = HashMap::new();
        let mut last = None;
        for record in &records {
            if record.kind == PERSIST {
                last = entry(record).map(|(number, _)| number);
            } else if let Some(number) = last {
                outlines.entry(number).or_default().push(*record);
            }
        }
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for (number, id) in records.iter().filter_map(entry) {
            let notes = notes.get(&id).cloned().or_else(|| others.next()).unwrap_or_default();
            let mut slide = Slide { elements: Vec::new(), notes };
            let place = self.places.get(&number).copied().filter(|place| !seen.contains(place));
            let record = place.map_or(Ok(None), |at| self.reader.at(self.reader.data, at))?;
            match record.filter(|record| record.kind == SLIDE) {
                Some(record) => {
                    seen.extend(place);
                    let master = self.master_of(&record)?;
                    let outline = outlines.get(&number).map_or(&[][..], |records| records);
                    let outline = self.reader.texts(outline, &master, &self.resources.links)?;
                    slide.elements = self.elements(&record, &outline, &master)?;
                }
                None => LOG.warning(&format!("the slide {number} is missing")),
            }
            out.push(slide);
        }
        if !seen.is_empty() {
            return Ok(out);
        }
        LOG.warning("the slides are searched for");
        out.clear();
        let records = self.reader.records(self.reader.data)?;
        for record in records.iter().filter(|record| record.kind == SLIDE && record.version == art::CONTAINER) {
            let master = self.master_of(record)?;
            out.push(Slide { elements: self.elements(record, &[], &master)?, notes: Vec::new() });
        }
        if out.is_empty() {
            let texts = self.reader.texts(&records, &self.usual, &self.resources.links)?;
            let elements: Vec<Element> = usual_places(texts, 5760).collect();
            if elements.is_empty() {
                return wrong("the file has no slides");
            }
            out.push(Slide { elements, notes: Vec::new() });
        }
        Ok(out)
    }
}

fn read(data: &[u8]) -> Result<Pages> {
    let file = Ole::open(data)?;
    let Some(document) = file.read("PowerPoint Document")? else { return wrong("the file has no presentation") };
    let user = file.read("Current User")?.unwrap_or_default();
    let pictures = file.read("Pictures")?.unwrap_or_default();
    if u16_at(&user, 2).is_some_and(|kind| kind != USER) {
        return wrong("files of PowerPoint 95 and before cannot be read");
    }
    if u32_at(&user, 12) == Some(0xf3d1_c4df) {
        return wrong("the file has a password");
    }
    let mut file = File::read(&document, &user, &pictures)?;
    let slides = file.slides()?;
    Ok(convert::pages(Presentation { slides, size: file.size }))
}

/// The blocks of each slide.
pub fn convert(data: &[u8]) -> Result<Pages> {
    read(data).map_err(|e| Error::Unusable(e.to_string()))
}
