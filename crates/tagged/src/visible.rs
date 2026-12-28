//! Pictures of figures and formulas as the page shows them, without the text
//! around: the port of `marked_visibility.py` and the end of
//! `marked_content.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use blocks::block::{BBox, Kind, Picture};
use imgops::Rgb;
use native::geom;
use pdfdoc::Document;
use pdfdoc::bitmap::{self, Pixels};
use pdfdoc::geom::{Frame, IDENTITY};
use pdfdoc::objects::{self, Member, Raw};
use pdfdoc::render::{self, Options};
use pdfdoc::{marks, rasters};
use pdfium::{PAGEOBJ_FORM, PAGEOBJ_TEXT};

use crate::assemble::Tagged;
use crate::frames::Siblings;
use crate::page::{self, Page};

/// How many pairs of pictures are looked at.
const MOST_PROOFS: usize = 4;
const MOST_PIXELS: usize = 2_000_000;

fn is_visual(kind: Kind) -> bool {
    matches!(kind, Kind::Image | Kind::Chart | Kind::Table | Kind::Equation)
}

/// A page whose objects can be switched off.
struct Canvas<'a> {
    page: &'a pdfium::Page,
    /// All objects with their kinds, as [`Page::objects`] counts them.
    objects: Vec<(Raw, i32)>,
    marked: &'a Page,
    frame: Frame,
    /// The pixels per point of the pictures.
    scale: f64,
}

/// What of the picture of a lower figure a higher one covers.
struct Patch {
    pixels: Rgb,
    is_covered: Vec<bool>,
    /// Figures that are only seen in this one.
    components: Vec<usize>,
}

/// Two figures of one image each, of which the second is drawn over the first.
struct Pair {
    /// Places among the blocks.
    lower: usize,
    upper: usize,
    /// Their images.
    low: usize,
    high: usize,
}

impl Canvas<'_> {
    fn member(&self, index: usize) -> Option<Member> {
        let raw = self.objects[index].0;
        let matrix = objects::matrix(self.page.fns(), raw)?;
        Some(Member { raw, matrix, parent: IDENTITY, depth: 0, clip: None })
    }

    /// Whether an image is neither turned nor mirrored.
    fn is_upright(&self, index: usize) -> bool {
        self.member(index).is_some_and(|member| member.is_plain())
    }

    /// The margins around what the picture of a block shows.
    fn crop(&self, b: &BBox) -> Option<[f64; 4]> {
        let [width, height] = [self.page.width(), self.page.height()].map(|v| (f64::from(v) * self.scale).ceil());
        let [x0, y0, x1, y1] = whole(b, width, height)?;
        if (x1 - x0) * (y1 - y0) > MOST_PIXELS {
            return None;
        }
        // Half a pixel to spare, as the margins are rounded up.
        let margin = |pixels: f64| (pixels - 0.5).max(0.0) / self.scale;
        Some([x0 as f64, height - y1 as f64, width - x1 as f64, y0 as f64].map(margin))
    }

    fn hide(&self, indices: impl IntoIterator<Item = usize>) -> Option<objects::Hidden<'_>> {
        objects::hide(self.page, indices.into_iter().map(|i| self.objects[i].0))
    }

    /// Hides everything but these objects.
    fn show_only(&self, is_shown: impl Fn(usize) -> bool) -> Option<objects::Hidden<'_>> {
        let is_hidden = |i: &usize| !is_shown(*i) && self.objects[*i].1 != PAGEOBJ_FORM;
        self.hide((0..self.objects.len()).filter(is_hidden))
    }

    fn draw(&self, crop: [f64; 4]) -> Option<Rgb> {
        bitmap::render(self.page, self.scale, crop, false).map(|pixels| pixels.rgb())
    }

    /// Where an object alone leaves ink that `is_ink` counts.
    fn ink(&self, index: usize, crop: [f64; 4], is_ink: fn(u8) -> bool) -> Option<Vec<bool>> {
        let _hidden = self.show_only(|i| i == index)?;
        let alone: Pixels = bitmap::render(self.page, self.scale, crop, true)?;
        Some(alone.alpha()?.data.iter().map(|alpha| is_ink(*alpha)).collect())
    }

    /// The pixels that change without some objects.
    fn changed_without(&self, objects: &[usize], crop: [f64; 4], actual: &Rgb) -> Option<Vec<bool>> {
        let _hidden = self.hide(objects.iter().copied().filter(|i| self.objects[*i].1 != PAGEOBJ_FORM))?;
        let without = self.draw(crop)?;
        Some(actual.data.iter().zip(&without.data).map(|(a, b)| a != b).collect())
    }
}

/// The pixels that a box covers, with those that it only touches.
fn whole(b: &BBox, width: f64, height: f64) -> Option<[usize; 4]> {
    let within = |v: f64, size: f64| v.clamp(0.0, size) as usize;
    let [x0, y0] = [within((b[0] * width).floor(), width), within((b[1] * height).floor(), height)];
    let [x1, y1] = [within((b[2] * width).ceil(), width), within((b[3] * height).ceil(), height)];
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1, y1])
}

fn owners(blocks: &[Tagged]) -> HashSet<&str> {
    blocks.iter().filter_map(Tagged::owner).collect()
}

/// The box of an image that the page draws itself and not in a form.
fn raster(page: &Page, index: usize) -> Option<BBox> {
    let object = &page.objects[index];
    let is_own = object.kind == page::Kind::Image && object.occurrence.is_empty();
    object.bbox.filter(|bbox| is_own && geom::area(bbox) > 0.0)
}

fn pairs(page: &Page, blocks: &[Tagged], candidates: &[usize]) -> Vec<Pair> {
    let mut images = Vec::new();
    for &i in candidates.iter().filter(|i| blocks[**i].block.kind == Kind::Image) {
        let is_image = |object: &&usize| page.objects[**object].kind == page::Kind::Image;
        let found: Vec<usize> = blocks[i].members.iter().filter(is_image).copied().collect();
        if let [object] = found[..]
            && let Some(bbox) = raster(page, object)
        {
            images.push((i, object, bbox));
        }
    }
    let mut out = Vec::new();
    for &(lower, low, a) in &images {
        for &(upper, high, b) in &images {
            let is_later = blocks[upper].members.iter().min() > blocks[lower].members.iter().max();
            let share = geom::area(&b) / geom::area(&a);
            let gaps = [b[0] - a[0], b[1] - a[1], a[2] - b[2], a[3] - b[3]];
            if is_later && (0.35..=0.95).contains(&share) && gaps.iter().all(|gap| *gap >= -0.5) {
                out.push(Pair { lower, upper, low, high });
            }
        }
    }
    out
}

/// The figures of the same element that are only seen in the lower one: the
/// upper one and small ones on it.
fn components(
    canvas: &Canvas,
    pair: &Pair,
    blocks: &[Tagged],
    siblings: &Siblings,
    crop: [f64; 4],
    actual: &Rgb,
    is_covered: &[bool],
) -> Vec<usize> {
    let owners = owners(blocks);
    let parent = blocks[pair.lower].node.and_then(|id| siblings.get(&id));
    let is_kind = |i: &usize, kind| canvas.marked.objects[*i].kind == kind;
    let is_eligible = |tagged: &Tagged| {
        tagged.block.kind == Kind::Image
            && parent.is_some()
            && tagged.node.and_then(|id| siblings.get(&id)) == parent
            && !tagged.name().is_some_and(|name| owners.contains(name))
            && tagged.link.is_none()
            && tagged.block.hints.structure.as_ref().is_some_and(|s| s.components.is_empty())
            && !tagged.members.is_empty()
            && !tagged.members.iter().any(|i| is_kind(i, page::Kind::Text))
    };
    let (lower, upper) = (&blocks[pair.lower], &blocks[pair.upper]);
    let screen = upper.block.bbox.unwrap_or_default();
    let is_other = |i: usize| i != pair.lower && i != pair.upper;
    let competes = |(i, tagged): (usize, &Tagged)| {
        let Some(b) = tagged.block.bbox.filter(|_| is_other(i) && is_visual(tagged.block.kind)) else { return false };
        let shared =
            (screen[2].min(b[2]) - screen[0].max(b[0])).max(0.0) * (screen[3].min(b[3]) - screen[1].max(b[1])).max(0.0);
        !is_eligible(tagged) && shared >= 0.75 * geom::area(&screen)
    };
    if !is_eligible(lower) || !is_eligible(upper) || blocks.iter().enumerate().any(competes) {
        return Vec::new();
    }
    let is_absorbed = |tagged: &Tagged| {
        let Some(changed) = canvas.changed_without(&tagged.members, crop, actual) else { return false };
        changed.contains(&true) && !changed.iter().zip(is_covered).any(|(changed, covered)| *changed && !covered)
    };
    if !is_absorbed(upper) {
        return Vec::new();
    }
    let [width, height] = canvas.marked.size;
    let is_inside = |b: BBox| {
        let gaps = [
            (b[0] - screen[0]) * width,
            (b[1] - screen[1]) * height,
            (screen[2] - b[2]) * width,
            (screen[3] - b[3]) * height,
        ];
        gaps.iter().all(|gap| *gap >= -0.5)
    };
    let is_later = |(i, tagged): &(usize, &Tagged)| {
        is_other(*i)
            && is_eligible(tagged)
            && tagged.members.iter().min() > upper.members.iter().max()
            && tagged.block.bbox.is_some_and(is_inside)
            && !tagged.members.iter().any(|i| is_kind(i, page::Kind::Image))
    };
    let mut found = vec![pair.upper];
    let later = blocks.iter().enumerate().filter(is_later).take(4);
    found.extend(later.filter(|(_, tagged)| is_absorbed(tagged)).map(|(i, _)| i));
    found
}

fn patch(canvas: &Canvas, pair: &Pair, blocks: &[Tagged], siblings: &Siblings) -> Option<Patch> {
    let crop = canvas.crop(&blocks[pair.lower].block.bbox?)?;
    let has_transparency = {
        let fns = canvas.page.fns();
        // SAFETY: the object belongs to the open page.
        unsafe { (fns.FPDFPageObj_HasTransparency)(canvas.objects[pair.high].0) != 0 }
    };
    if !canvas.is_upright(pair.low) || !canvas.is_upright(pair.high) || has_transparency {
        return None;
    }
    let count = |mask: &[bool]| mask.iter().filter(|v| **v).count() as f64;
    let mut is_covered = canvas.ink(pair.high, crop, |alpha| alpha == 255)?;
    if count(&is_covered) < 0.3 * is_covered.len() as f64 {
        return None;
    }
    let ink = canvas.ink(pair.low, crop, |alpha| alpha != 0)?;
    let actual = canvas.draw(crop)?;
    let is_seen = canvas.changed_without(&[pair.low], crop, &actual)?;
    let seen: Vec<bool> = is_seen.iter().zip(&ink).map(|(a, b)| *a && *b).collect();
    if count(&seen) < f64::max(16.0, 0.005 * count(&ink)) {
        return None;
    }
    for (i, covered) in is_covered.iter_mut().enumerate() {
        *covered &= ink[i] && !is_seen[i];
    }
    if !is_covered.contains(&true) {
        return None;
    }
    let components = components(canvas, pair, blocks, siblings, crop, &actual, &is_covered);
    let is_own = |i: &usize| blocks[pair.lower].members.contains(i) || blocks[pair.upper].members.contains(i);
    let is_text = |i: &usize| canvas.objects[*i].1 == PAGEOBJ_TEXT && !is_own(i);
    let texts: Vec<usize> = (pair.low + 1..canvas.objects.len()).filter(is_text).collect();
    let pixels = if texts.is_empty() {
        actual
    } else {
        let _hidden = canvas.hide(texts)?;
        canvas.draw(crop)?
    };
    Some(Patch { pixels, is_covered, components })
}

/// What to paint over the pictures of figures that others lie on.
fn patches(canvas: &Canvas, blocks: &[Tagged], candidates: &[usize], siblings: &Siblings) -> BTreeMap<usize, Patch> {
    let pairs = pairs(canvas.marked, blocks, candidates);
    if canvas.frame.rotation != 0 || pairs.len() > MOST_PROOFS {
        return BTreeMap::new();
    }
    let is_single = |pair: &&Pair| pairs.iter().filter(|other| other.lower == pair.lower).count() == 1;
    let mut found: BTreeMap<usize, Patch> = BTreeMap::new();
    for pair in pairs.iter().filter(is_single) {
        found.extend(patch(canvas, pair, blocks, siblings).map(|patch| (pair.lower, patch)));
    }
    let mut claims: HashMap<usize, usize> = HashMap::new();
    for component in found.values().flat_map(|patch| &patch.components) {
        *claims.entry(*component).or_insert(0) += 1;
    }
    let lowers: Vec<usize> = found.keys().copied().collect();
    for patch in found.values_mut() {
        if patch.components.iter().any(|i| claims[i] != 1 || lowers.contains(i)) {
            patch.components.clear();
        }
    }
    found
}

/// Figures that a later one of the same element covers whole.
fn covered(canvas: &Canvas, blocks: &[Tagged], siblings: &Siblings) -> BTreeSet<usize> {
    let mut hidden = BTreeSet::new();
    if canvas.frame.rotation != 0 {
        return hidden;
    }
    let owners = owners(blocks);
    // By element: the image, the place of its block, and where it is.
    type Group = Vec<(usize, usize, BBox)>;
    let mut groups: Vec<(usize, Group)> = Vec::new();
    for (i, tagged) in blocks.iter().enumerate() {
        let parent = tagged.node.and_then(|id| siblings.get(&id));
        let (Some(parent), [object]) = (parent, &tagged.members[..]) else { continue };
        let is_free = tagged.block.kind == Kind::Image
            && tagged.link.is_none()
            && !tagged.name().is_some_and(|name| owners.contains(name));
        let Some(bbox) = raster(canvas.marked, *object).filter(|_| is_free) else { continue };
        match groups.iter_mut().find(|(other, _)| other == parent) {
            Some((_, group)) => group.push((*object, i, bbox)),
            None => groups.push((*parent, vec![(*object, i, bbox)])),
        }
    }
    let mut pairs = Vec::new();
    for (_, mut group) in groups {
        group.sort_by_key(|(object, ..)| *object);
        for (at, &(low, block, a)) in group.iter().enumerate() {
            let above = group[at + 1..].iter().take(8);
            let covers = |b: &BBox| geom::area(&a) >= 0.55 * geom::area(b) && rasters::can_cover(a, *b);
            pairs.extend(above.filter(|(.., b)| covers(b)).map(|(high, ..)| (block, low, *high, a)));
        }
    }
    let size = canvas.marked.size;
    for (block, low, high, bbox) in pairs.into_iter().take(MOST_PROOFS) {
        let is_on_page = 0.0 <= bbox[0] && bbox[2] <= size[0] && 0.0 <= bbox[1] && bbox[3] <= size[1];
        if hidden.contains(&block) || !canvas.is_upright(low) || !canvas.is_upright(high) || !is_on_page {
            continue;
        }
        let is_hidden = || {
            let (lower, upper) = (canvas.member(low)?, canvas.member(high)?);
            let alpha = rasters::full_alpha(canvas.page, &upper)?;
            let is_proven = rasters::is_opaque_over(&alpha, &upper, bbox, canvas.frame.bbox)
                && rasters::unchanged_without(canvas.page, &lower, bbox, size);
            // The upper one must be seen itself.
            let crop = canvas.crop(&blocks[block].block.bbox.filter(|_| is_proven)?)?;
            let actual = canvas.draw(crop)?;
            Some(canvas.changed_without(&[high], crop, &actual)?.contains(&true))
        };
        if is_hidden() == Some(true) {
            hidden.insert(block);
        }
    }
    hidden
}

/// Gives figures and formulas their pictures, of their own objects and
/// decoration. `with_alt` are the siblings with descriptions as well.
pub fn draw(document: &Document, marked: &Page, blocks: &mut Vec<Tagged>, siblings: &Siblings, with_alt: &Siblings) {
    let is_drawn = |tagged: &Tagged| {
        matches!(tagged.block.kind, Kind::Image | Kind::Equation) && tagged.node.is_some() && !tagged.members.is_empty()
    };
    if !blocks.iter().any(is_drawn) {
        return;
    }
    let Ok(source) = document.pdf.page(marked.index) else { return };
    let Ok(frame) = Document::frame(&source) else { return };
    let size = [f64::from(source.width()), f64::from(source.height())];
    let objects = marks::handles(&source);
    if objects.len() != marked.objects.len() {
        return;
    }
    let canvas = Canvas { page: &source, objects, marked, frame, scale: bitmap::image_scale(size) };
    let hidden = covered(&canvas, blocks, with_alt);
    let candidates: Vec<usize> = (0..blocks.len()).filter(|i| is_drawn(&blocks[*i]) && !hidden.contains(i)).collect();
    let mut patches = patches(&canvas, blocks, &candidates, siblings);
    let absorbed: HashSet<usize> = patches.values().flat_map(|patch| &patch.components).copied().collect();
    let is_background = |i: usize| marked.objects[i].is_artifact && marked.objects[i].kind != page::Kind::Text;

    for i in candidates.into_iter().filter(|i| !absorbed.contains(i)) {
        let patch = patches.remove(&i);
        // patches are made for the usual size
        let options = match patch {
            Some(_) => Options { upscale: false, ..Options::default() },
            None => Options::of_docvortex(),
        };
        let members: HashSet<usize> = blocks[i].members.iter().copied().collect();
        let picture = {
            let _hidden = canvas.show_only(|i| members.contains(&i) || is_background(i));
            render::draw_with_forms(&source, options).ok()
        };
        let Some(picture) = picture else { continue };
        let bbox = blocks[i].block.bbox.unwrap_or_default();
        let Some([x0, y0, x1, y1]) = whole(&bbox, picture.w as f64, picture.h as f64) else { continue };
        let mut picture = picture.crop(x0, y0, x1, y1);
        if let Some(patch) = &patch {
            for y in 0..picture.h.min(patch.pixels.h) {
                let row = picture.row_mut(y);
                for (x, pixel) in patch.pixels.row(y).iter().enumerate().take(row.len()) {
                    if patch.is_covered[y * patch.pixels.w + x] {
                        row[x] = *pixel;
                    }
                }
            }
        }
        blocks[i].block.image.inline = imgops::encode_webp(&picture, 90.0, 0).map(Picture::webp);
        let Some(patch) = patch.filter(|patch| !patch.components.is_empty()) else { continue };
        let mut members: BTreeSet<usize> = blocks[i].members.iter().copied().collect();
        let mut names = Vec::new();
        for component in patch.components {
            members.extend(&blocks[component].members);
            names.extend(blocks[component].name().map(str::to_string));
        }
        blocks[i].members = members.into_iter().collect();
        blocks[i].block.hints.structure.get_or_insert_default().components = names;
    }
    let mut at = 0;
    blocks.retain(|_| {
        at += 1;
        !absorbed.contains(&(at - 1)) && !hidden.contains(&(at - 1))
    });
}
