//! The pictures of a Word file, in the text and over it.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use blocks::block::Picture;
use equations::picture::Pictures;

use super::front::{Front, Part};
use super::looks::plc;
use crate::Result;
use crate::legacy::art::{self, Blip, Budget, Format, Identity, Shape};
use crate::legacy::{Counter, part, u16_at, u32_at};

/// A picture, or the formula that it shows.
pub struct Shown {
    blip: Blip,
    pub latex: Option<String>,
}

impl Shown {
    pub fn picture(&self) -> Result<Option<Picture>> {
        self.blip.picture(None)
    }
}

/// All pictures that are known. The same one is only read once.
#[derive(Default)]
pub struct Store {
    known: HashMap<Identity, Rc<Shown>>,
    formulas: Pictures,
    budget: Budget,
}

/// The beginnings of files, for pictures without a record of their own.
const MARKS: [(&[u8], Format); 7] = [
    (b"\xd7\xcd\xc6\x9a", Format::Wmf),
    (b"\x89PNG\r\n\x1a\n", Format::Png),
    (b"\xff\xd8\xff", Format::Jpeg),
    (b"GIF8", Format::Gif),
    (b"BM", Format::Bmp),
    (b"II*\0", Format::Tiff),
    (b"MM\0*", Format::Tiff),
];

impl Store {
    fn add(&mut self, blip: Blip) -> Rc<Shown> {
        let (identity, blip) = self.budget.identify(blip, Some(&mut self.formulas));
        let formulas = &mut self.formulas;
        let shown = self.known.entry(identity).or_insert_with(|| {
            let latex = blip.formula(formulas);
            Rc::new(Shown { blip, latex })
        });
        shown.clone()
    }

    /// The picture at a place of the stream `Data`.
    pub fn in_text(&mut self, data: &[u8], at: usize, counter: &Counter) -> Result<Option<Rc<Shown>>> {
        let (Some(size), Some(header)) = (u32_at(data, at), u16_at(data, at + 4)) else { return Ok(None) };
        let Some(found) = part(data, at, size as usize).and_then(|all| all.get(header.into()..)) else {
            return Ok(None);
        };
        let mut blip = art::first(found, counter)?;
        for (mark, format) in MARKS {
            if blip.is_none() {
                let start = found.windows(mark.len()).position(|part| part == mark);
                blip = start.map(|start| Blip::new(&found[start..], format));
            }
        }
        Ok(blip.map(|blip| self.add(blip)))
    }

    /// The pictures over the main text, with the places that they belong to.
    pub fn floating(
        &mut self,
        document: &[u8],
        table: &[u8],
        front: &Front,
        counter: &Counter,
    ) -> Result<Vec<(usize, Rc<Shown>)>> {
        let (Some(places), Some(drawing)) = (front.part(table, Part::Shapes), front.part(table, Part::Drawings)) else {
            return Ok(Vec::new());
        };
        let Some((places, items)) = plc(places, 26, counter)?.filter(|(_, items)| !items.is_empty()) else {
            return Ok(Vec::new());
        };
        let blips = art::store(drawing, Some(document), counter, &mut self.budget, Some(&mut self.formulas))?;
        let mut shapes: BTreeMap<u32, Shape> = BTreeMap::new();
        let mut next = art::record(drawing, 0, counter)?.map(|first| 8 + first.data.len());
        // Drawings follow, each after a byte.
        while let Some(at) = next {
            next = None;
            if let Some(found) = art::record(drawing, at + 1, counter)? {
                for shape in art::shapes(found.data, counter)? {
                    if let Some(id) = shape.id {
                        shapes.entry(id).or_insert(shape);
                    }
                }
                next = Some(at + 9 + found.data.len());
            }
        }
        let anchors: Vec<(u32, u32)> = items.iter().filter_map(|item| u32_at(item, 0)).zip(places).collect();
        let mut out = Vec::new();
        for (id, shape) in shapes.iter().filter(|(_, shape)| !shape.is_hidden) {
            let Some(blip) = shape.picture.and_then(|number| blips.get(&number)) else { continue };
            // A shape in a group belongs to the one before it.
            let own = anchors.iter().find(|(own, _)| own == id);
            let Some((_, at)) = own.or_else(|| anchors.iter().filter(|(own, _)| own <= id).max()) else { continue };
            out.push((*at as usize, self.add(blip.clone())));
        }
        Ok(out)
    }
}
