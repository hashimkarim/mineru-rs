//! From a PDF with a structure of its own to the blocks of its pages: the
//! end of `tagged.py`.

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::Arc;

use blocks::block::{Block, Kind, Picture};
use native::collect::{self, Contents};
use native::geom::{BBox, Size};
use native::model::Char;
use native::overlays::Reader;
use native::repair::Transcriber;
use native::risk::{self, Drawings, Drawn, Evidence};
use native::{glyphs, pipeline, references};
use pdfdoc::Document;

use crate::assemble::{Assembled, Assembler, Tagged};
use crate::frames::{self, Siblings};
use crate::order;
use crate::page::{self, Object, Page};
use crate::tree::Tree;
use crate::{captions, visible};

/// The blocks of a page.
pub struct Found {
    pub size: Size,
    pub blocks: Vec<Block>,
    /// What shows whether these can be trusted.
    pub risk: Evidence,
}

impl From<pipeline::PageBlocks> for Found {
    fn from(page: pipeline::PageBlocks) -> Self {
        Self { size: page.size, blocks: page.blocks.into_iter().map(Into::into).collect(), risk: page.risk }
    }
}

/// Pages of which the structure may have a part. Their pictures are not
/// looked at to tell what lies on what.
struct Rest;

impl Reader for Rest {
    fn paint(&self, _: usize, _: &[usize]) -> BTreeMap<usize, [u32; 4]> {
        BTreeMap::new()
    }

    fn drawings(&self, _: usize) -> Drawings {
        Drawings { lines: Vec::new(), paths: Vec::new() }
    }

    fn chars(&self, _: usize) -> Vec<Arc<Char>> {
        Vec::new()
    }

    fn is_repaint(&self, _: usize, _: &BBox, _: &BBox, _: &BBox) -> bool {
        false
    }

    fn underlay(&self, _: usize, _: &BBox, _: &BBox, _: &BBox) -> Option<Picture> {
        None
    }
}

/// A page and what the structure gives for it.
struct Part {
    page: Page,
    found: Assembled,
}

impl Part {
    /// Whether all there is to see on the page has a place in the structure.
    fn is_complete(&self) -> bool {
        let found = &self.found;
        let is_known = |object: &Arc<Object>| {
            object.is_artifact
                || [&found.claimed, &found.released, &found.flattened].iter().any(|set| set.contains(&object.index))
                || !object.has_text() && !matches!(object.kind, page::Kind::Image | page::Kind::Path)
        };
        self.page.is_available && self.page.objects.iter().all(is_known)
    }

    fn drawn<'a>(objects: impl Iterator<Item = &'a Arc<Object>>) -> Drawn {
        let mut drawn = Drawn::default();
        for object in objects {
            drawn.chars.extend(object.chars.iter().flat_map(|c| c.sources.iter().copied()));
            drawn.paths.extend(object.path);
            drawn.path_boxes.extend(object.bbox.filter(|_| object.kind == page::Kind::Path));
        }
        drawn
    }

    fn evidence(&self, contents: &Contents, may_repeat: bool) -> Evidence {
        let artifacts = || self.page.objects.iter().filter(|object| object.is_artifact);
        let images: Vec<BBox> =
            artifacts().filter(|object| object.kind == page::Kind::Image).filter_map(|object| object.bbox).collect();
        let shown: HashSet<usize> = self.found.blocks.iter().flat_map(|b| b.members.iter().copied()).collect();
        let is_unseen = |object: &&Arc<Object>| {
            self.found.claimed.contains(&object.index) && !shown.contains(&object.index) && !object.is_artifact
        };
        let unseen: HashSet<usize> = self.page.objects.iter().filter(is_unseen).filter_map(|o| o.path).collect();
        let body = glyphs::from_indices(self.found.body.iter().copied());
        risk::structured(contents, &Self::drawn(artifacts()), &images, &body, &unseen, may_repeat)
    }

    /// Takes everything off a page that the structure has a place for. Gives
    /// what the whole page shows, unless it stays as it is.
    fn take_off(&self, contents: &mut Contents, may_repeat: bool) -> Option<Evidence> {
        let is_removed = |object: &Arc<Object>| self.found.claimed.contains(&object.index) || object.is_artifact;
        if !self.page.objects.iter().any(is_removed) {
            return None;
        }
        let evidence = self.evidence(contents, may_repeat);
        let drawn = Self::drawn(self.page.objects.iter().filter(|object| is_removed(object)));
        // Several images can have one place.
        let mut images: Vec<(BBox, VecDeque<bool>)> = Vec::new();
        for object in self.page.objects.iter().filter(|object| object.kind == page::Kind::Image) {
            let Some(bbox) = object.bbox else { continue };
            match images.iter_mut().find(|(known, _)| *known == bbox) {
                Some((_, removed)) => removed.push_back(is_removed(object)),
                None => images.push((bbox, VecDeque::from([is_removed(object)]))),
            }
        }
        let page = &mut contents.page;
        page.images.retain(|image| {
            let instances = images.iter_mut().find(|(known, _)| *known == image.bbox);
            instances.and_then(|(_, removed)| removed.pop_front()) != Some(true)
        });
        page.paths.retain(|path| !drawn.paths.contains(&path.source_index));
        page.lines.retain(|line| !drawn.holds(&line.bbox));
        page.form_boxes.clear();
        page.forms.clear();
        page.is_text_uncertain = false;
        contents.chars.retain(|c| !c.sources.iter().any(|i| drawn.chars.contains(i)));
        Some(evidence)
    }

    /// Whether a header says that the references go on.
    fn has_reference_header(&self) -> bool {
        self.page.objects.iter().any(|object| {
            let is_high = object.bbox.is_some_and(|b| b[3] <= 0.1 * self.page.size[1]);
            let text = || object.chars.iter().map(|c| c.text.as_str()).collect::<String>();
            object.is_artifact && !object.chars.is_empty() && is_high && references::is_heading(&text())
        })
    }

    /// The places of text that was found by the structure, in points.
    fn trusted(&self) -> Vec<BBox> {
        let is_text = |b: &&Tagged| matches!(b.block.kind, Kind::Text | Kind::ParagraphTitle | Kind::DocTitle);
        let [width, height] = self.page.size;
        let boxes = self.found.blocks.iter().filter(is_text).filter_map(|b| b.block.bbox);
        boxes.map(|b| [b[0] * width, b[1] * height, b[2] * width, b[3] * height]).collect()
    }
}

/// What the tree says about elements in general.
struct Context {
    loose: captions::Loose,
    siblings: Siblings,
    with_alt: Siblings,
}

/// The blocks that the page has in the end, with pictures of its figures.
fn finish(document: &Document, part: &Part, blocks: Vec<Tagged>, context: &Context) -> Vec<Block> {
    let unfold = |mut tagged: Tagged| match std::mem::take(&mut tagged.parts) {
        parts if parts.is_empty() => vec![tagged],
        parts => parts,
    };
    let mut blocks: Vec<Tagged> = blocks.into_iter().flat_map(unfold).collect();
    if !context.loose.is_empty() {
        captions::bind_loose(&mut blocks, &context.loose);
    }
    if !context.siblings.is_empty() {
        frames::join(document, &part.page, &mut blocks, &context.siblings);
    }
    visible::draw(document, &part.page, &mut blocks, &context.siblings, &context.with_alt);
    let finish = |mut tagged: Tagged| {
        if tagged.block.kind == Kind::Code {
            tagged.block.language.get_or_insert_with(|| "txt".into());
        }
        let objects = tagged.members.iter().map(|i| &part.page.objects[*i]).filter(|object| !object.is_artifact);
        let own = glyphs::of_chars(objects.flat_map(|object| object.chars.iter().map(|c| &**c)));
        if !own.is_empty() {
            tagged.block.hints.glyphs = own;
        }
        tagged.block
    };
    blocks.into_iter().map(finish).collect()
}

/// The blocks of all pages, by the structure as far as it goes and by their
/// looks where it does not.
pub fn analyze(
    document: &Document,
    tree: &Tree,
    transcriber: Option<&(dyn Transcriber + Sync)>,
) -> pdfium::Result<Vec<Found>> {
    let count = document.page_count();
    // Each thread needs a document of its own.
    let data = document.data();
    let start = |_: usize| Document::open(data.clone());
    let by_reader = || transcriber.map(|t| t as &dyn Transcriber);
    let is_trusted = !tree.roots.is_empty() && !tree.is_out_of_order();
    if !is_trusted {
        let read = |document: &Document, index: usize| {
            collect::prepare(Contents::read(document, index)?, document, index, by_reader(), false)
        };
        let sources = pipeline::collect(cores::each(count, 1, start, read)?, &Rest);
        let pages = pipeline::analyze(sources, &[], &Rest, &mut ()).into_iter();
        return Ok(forget_repeated(pages.map(Found::from).collect()));
    }

    let mut parts: Vec<Part> = cores::each(count, 1, start, |document, index| {
        let page = Page::read(document, index);
        let found = Assembler::new(tree, &page, document).run();
        pdfium::Result::Ok(Part { page, found })
    })?;
    let may_repeat = count >= 3;
    let is_whole = parts
        .iter()
        .all(|part| part.is_complete() && part.found.released.is_empty() && part.found.flattened.is_empty());
    let (rest, mut evidence): (Vec<_>, Vec<Option<Evidence>>) = if is_whole {
        let read = |document: &Document, index: usize| {
            pdfium::Result::Ok((Vec::new(), Some(parts[index].evidence(&Contents::read(document, index)?, may_repeat))))
        };
        cores::each(count, 1, start, read)?.into_iter().unzip()
    } else {
        let read = |document: &Document, index: usize| {
            let mut contents = Contents::read(document, index)?;
            let evidence = parts[index].take_off(&mut contents, may_repeat);
            let mut input = collect::prepare(contents, document, index, by_reader(), false)?;
            input.source.trusted = parts[index].trusted();
            pdfium::Result::Ok((input, evidence))
        };
        let (inputs, mut evidence): (Vec<_>, Vec<Option<Evidence>>) =
            cores::each(count, 1, start, read)?.into_iter().unzip();
        let with_header: Vec<usize> =
            (0..count).filter(|i| evidence[*i].is_some() && parts[*i].has_reference_header()).collect();
        let found = pipeline::analyze(pipeline::collect(inputs, &Rest), &with_header, &Rest, &mut ());
        let mut rest = Vec::new();
        for (page, evidence) in found.into_iter().zip(&mut evidence) {
            match evidence {
                Some(evidence) => evidence.extend(page.risk),
                None => *evidence = Some(page.risk),
            }
            rest.push(page.blocks.into_iter().map(|b| Tagged::untagged(b.into())).collect());
        }
        (rest, evidence)
    };

    let sizes: Vec<Size> = parts.iter().map(|part| part.page.size).collect();
    let mut pages: Vec<Vec<Tagged>> = Vec::new();
    for ((part, rest), size) in parts.iter_mut().zip(rest).zip(&sizes) {
        pages.push(order::merge(std::mem::take(&mut part.found.blocks), rest, *size));
    }
    let context = Context {
        loose: order::loose(tree),
        siblings: frames::siblings(tree, false),
        with_alt: frames::siblings(tree, true),
    };
    order::mend(&mut pages, &sizes, &context.loose, tree.declares_ua);
    let blocks = cores::each(count, 1, start, |document, index| {
        pdfium::Result::Ok(finish(document, &parts[index], pages[index].clone(), &context))
    })?;
    let mut found = Vec::new();
    for ((blocks, part), risk) in blocks.into_iter().zip(&parts).zip(&mut evidence) {
        let mut risk = risk.take().unwrap_or_default();
        risk.suppressed = glyphs::from_indices(part.found.suppressed.iter().copied());
        found.push(Found { size: part.page.size, blocks, risk });
    }
    Ok(forget_repeated(found))
}

fn forget_repeated(mut pages: Vec<Found>) -> Vec<Found> {
    risk::forget_repeated(pages.iter_mut().map(|page| &mut page.risk));
    pages
}
