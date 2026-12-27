//! Figures that belong together, such as the picture of a phone and what is
//! on its screen: the port of `tagged_frames.py`.

use std::collections::{HashMap, HashSet};

use blocks::block::Kind;
use native::geom::{self, BBox};
use pdfdoc::{Document, objects, rasters};
use pdfium::PAGEOBJ_IMAGE;

use crate::assemble::Tagged;
use crate::page::{self, Page};
use crate::tree::{Child, NodeId, Tree};

/// Figures of one element with others beside them, and that element.
pub type Siblings = HashMap<NodeId, NodeId>;

/// Finds them. `with_alt` also takes those with a description.
pub fn siblings(tree: &Tree, with_alt: bool) -> Siblings {
    let referenced: HashSet<NodeId> = tree.nodes.iter().flat_map(|n| &n.references).flatten().copied().collect();
    let has = |text: &Option<String>| text.as_ref().is_some_and(|text| !text.is_empty());
    let is_plain = |id: &NodeId| {
        let node = &tree.nodes[*id];
        node.role == "Figure"
            && node.is_valid
            && !has(&node.actual_text)
            && node.references.is_empty()
            && !referenced.contains(id)
            && (with_alt || !has(&node.alt))
            && tree.pages[*id].len() == 1
            && node.children.iter().all(|child| matches!(child, Child::Content { .. }))
    };
    let mut found = Siblings::new();
    for (parent, node) in tree.nodes.iter().enumerate() {
        if matches!(&*node.role, "Link" | "Figure" | "Table" | "Formula" | "Caption") {
            continue;
        }
        let figures: Vec<NodeId> = node.child_nodes().filter(is_plain).collect();
        if figures.len() > 1 {
            found.extend(figures.into_iter().map(|id| (id, parent)));
        }
    }
    found
}

/// Frames that could be around another figure, by their places among the
/// blocks: frame, screen and the frame's object.
fn candidates(page: &Page, blocks: &[Tagged], siblings: &Siblings) -> Vec<(usize, usize, usize)> {
    let owners: HashSet<&str> = blocks.iter().filter_map(Tagged::owner).collect();
    let is_raster = |i: &usize| page.objects[*i].kind == page::Kind::Image;
    let mut groups: Vec<(NodeId, Vec<(BBox, usize)>)> = Vec::new();
    for (i, tagged) in blocks.iter().enumerate() {
        let parent = tagged.node.and_then(|id| siblings.get(&id));
        let (Some(parent), Some(name), Some(bbox)) = (parent, tagged.name(), tagged.block.bbox) else { continue };
        if tagged.block.kind != Kind::Image
            || owners.contains(name)
            || tagged.link.is_some()
            || !tagged.members.iter().any(is_raster)
        {
            continue;
        }
        match groups.iter_mut().find(|(other, _)| other == parent) {
            Some((_, group)) => group.push((bbox, i)),
            None => groups.push((*parent, vec![(bbox, i)])),
        }
    }
    let mut out = Vec::new();
    for (_, mut group) in groups {
        let by_edges = |a: &BBox, b: &BBox| {
            a.iter().zip(b).map(|(x, y)| geom::order(*x, *y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
        };
        group.sort_by(|a, b| by_edges(&a.0, &b.0).then(a.1.cmp(&b.1)));
        for &(outer, frame) in &group {
            let [object] = blocks[frame].members[..] else { continue };
            if !page.objects[object].occurrence.is_empty() || geom::area(&outer) <= 0.0 {
                continue;
            }
            for &(inner, screen) in &group {
                let share = geom::area(&inner) / geom::area(&outer);
                let is_inside = outer[0] - 0.0005 <= inner[0] && inner[0] < outer[2];
                if !is_inside
                    || blocks[screen].members.iter().any(|i| *i >= object)
                    || !(0.3..0.99).contains(&share)
                    || geom::share_in(&inner, &outer) < 0.997
                {
                    continue;
                }
                let competes = |(i, tagged): (usize, &Tagged)| {
                    let kind = tagged.block.kind;
                    let other = tagged.block.bbox.unwrap_or_default();
                    i != frame
                        && i != screen
                        && matches!(kind, Kind::Image | Kind::Chart | Kind::Table | Kind::Equation)
                        && geom::share_in(&inner, &other).max(geom::share_in(&other, &inner)) >= 0.9
                };
                if !blocks.iter().enumerate().any(competes) {
                    out.push((frame, screen, object));
                }
            }
        }
    }
    out
}

/// Makes a frame and the screen in its opening one figure.
pub fn join(document: &Document, page: &Page, blocks: &mut Vec<Tagged>, siblings: &Siblings) {
    let pairs = candidates(page, blocks, siblings);
    if !pairs.is_empty() {
        try_join(document, page, blocks, &pairs);
    }
}

fn try_join(document: &Document, page: &Page, blocks: &mut Vec<Tagged>, pairs: &[(usize, usize, usize)]) -> Option<()> {
    let source = document.pdf.page(page.index).ok()?;
    let frame = Document::frame(&source).ok()?;
    let is_raster = |object: &page::Object| object.kind == page::Kind::Image;
    let on_page = page.objects.iter().filter(|o| o.occurrence.is_empty() && is_raster(o));
    let on_page: Vec<usize> = on_page.map(|object| object.index).collect();
    let members = objects::members(&source, PAGEOBJ_IMAGE).into_iter().filter(|member| member.depth == 0);
    let members: Vec<_> = members.collect();
    if frame.rotation != 0 || on_page.len() != members.len() {
        return None;
    }
    let mut openings: HashMap<usize, Option<BBox>> = HashMap::new();
    let mut choices = Vec::new();
    for &(outer, inner, object) in pairs {
        let opening = openings.entry(object).or_insert_with(|| {
            let member = &members[on_page.iter().position(|i| *i == object)?];
            rasters::frame_opening(&source, member, page.objects[object].bbox?, &frame)
        });
        let Some(opening) = *opening else { continue };
        let [width, height] = page.size;
        let b = blocks[inner].block.bbox?;
        let screen = [b[0] * width, b[1] * height, b[2] * width, b[3] * height];
        let mut boxes = vec![screen];
        if blocks[inner].members.len() > 1 {
            let parts = blocks[inner].members.iter().map(|i| &page.objects[*i]).filter(|o| is_raster(o));
            let is_main = |bbox: &BBox| geom::area(bbox) >= 0.9 * geom::area(&screen);
            boxes.extend(parts.filter_map(|object| object.bbox).filter(is_main));
        }
        if boxes.iter().any(|screen| rasters::fits_opening(opening, *screen)) {
            choices.push((outer, inner));
        }
    }
    let uses = |i: usize| choices.iter().filter(|(a, b)| *a == i || *b == i).count();
    let single: Vec<(usize, usize)> = choices.iter().copied().filter(|(a, b)| uses(*a) == 1 && uses(*b) == 1).collect();
    let mut removed = Vec::new();
    for (outer, inner) in single {
        let screen = blocks[inner].clone();
        let mut joined = blocks[outer].clone();
        joined.members.extend(&screen.members);
        joined.members.sort_unstable();
        let name = screen.name().unwrap_or_default().to_string();
        joined.block.hints.structure.get_or_insert_default().components = vec![name];
        blocks[outer.min(inner)] = joined;
        removed.push(outer.max(inner));
    }
    let mut at = 0;
    blocks.retain(|_| {
        at += 1;
        !removed.contains(&(at - 1))
    });
    Some(())
}
