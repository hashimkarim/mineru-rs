//! Images and drawings that lie on each other: images painted over by parts
//! of themselves, figures on images, images behind figures and titles.

use blocks::block::Picture;
use std::collections::BTreeSet;

use crate::block::{Backdrop, Block};
use crate::geom::{self, BBox};
use crate::graphics::{labels, rasters};
use crate::model::{Id, Kind, Line, Lines, local_rules};
use crate::paragraphs::{self, Around};
use crate::source::Source;
use crate::tables::rules;

/// How often a page is drawn to prove what lies on what.
const MOST_PROOFS: usize = 4;

/// What only drawing a page can tell. Boxes are in points from the upper left.
pub trait Reader {
    /// The colours of characters with their opacity.
    fn paint(&self, page: usize, chars: &[usize]) -> std::collections::BTreeMap<usize, [u32; 4]>;

    /// The rules and paths of a page as they are drawn.
    fn drawings(&self, page: usize) -> crate::risk::Drawings;

    /// The visible characters of a page before any is left out.
    fn chars(&self, page: usize) -> Vec<std::sync::Arc<crate::model::Char>>;

    /// Whether `overlay` repeats a part of `base` below the drawing.
    fn is_repaint(&self, page: usize, base: &BBox, overlay: &BBox, drawing: &BBox) -> bool;

    /// The image without the figure on it, if enough of it is seen.
    fn underlay(&self, page: usize, base: &BBox, figure: &BBox, unit: &BBox) -> Option<Picture>;
}

/// What a figure consists of, by index in the list of figures.
pub type Members = Vec<BTreeSet<i64>>;

/// Images among `images` that carry figures of their own. Gives the images
/// that lie on such an image and the figures, which are then part of it.
pub fn insets(
    source: &Source,
    images: &[BBox],
    figures: &[Block],
    members: &Members,
    protected: &[BBox],
) -> (Vec<BBox>, BTreeSet<usize>) {
    for base in images.iter().filter(|b| source.inset_bases.contains(b)) {
        if protected.iter().any(|b| geom::intersects(base, b)) {
            continue;
        }
        let layers: Vec<BBox> = images.iter().filter(|b| *b != base && geom::intersects(base, b)).copied().collect();
        let insets: BTreeSet<usize> =
            (0..figures.len()).filter(|i| geom::intersects(base, &figures[*i].bbox)).collect();
        if layers.is_empty()
            || insets.is_empty()
            || insets.iter().any(|i| figures[*i].kind != Kind::Image || members[*i].is_empty())
        {
            continue;
        }
        let boxes: Vec<BBox> = layers.iter().copied().chain(insets.iter().map(|i| figures[*i].bbox)).collect();
        if boxes.iter().map(geom::area).sum::<f64>() > 0.25 * geom::area(base)
            || boxes.iter().any(|b| geom::share_in(b, base) < 0.995)
        {
            continue;
        }
        let labels: BTreeSet<i64> = insets.iter().flat_map(|i| &members[*i]).copied().collect();
        let is_foreign = |l: &&Line| !labels.contains(&l.source) && geom::intersects(base, &l.ink_or_box());
        if source.lines().iter().any(is_foreign) {
            continue;
        }
        return (layers, insets);
    }
    (Vec::new(), BTreeSet::new())
}

/// Whether these forms hold drawings and nothing else.
pub fn are_drawings(source: &Source, forms: &[Block]) -> Vec<bool> {
    let is_detachable = |paths: &BTreeSet<usize>| {
        source.forms.iter().any(|f| {
            f.structure_valid
                && f.parent.is_none()
                && !f.paths.is_empty()
                && f.characters.is_empty()
                && f.images.is_empty()
                && !source.retained_forms.contains(&f.bbox)
                && f.paths == *paths
        })
    };
    let is_drawing = |b: &Block| b.content.is_empty() && source.form_paths.get(&b.bbox).is_some_and(is_detachable);
    forms.iter().map(is_drawing).collect()
}

/// Whether the second image covers a part of the first at one of its edges.
fn covers_edge(base: &BBox, overlay: &BBox) -> bool {
    [(0, 1), (1, 0)].into_iter().any(|(axis, cross)| {
        let (length, across) = (base[axis + 2] - base[axis], base[cross + 2] - base[cross]);
        let off = |i: usize| (overlay[i] - base[i]).abs();
        length > 0.0
            && across > 0.0
            && off(cross).max(off(cross + 2)) <= (0.015 * across).max(0.5)
            && (0.15..=0.8).contains(&((overlay[axis + 2] - overlay[axis]) / length))
            && off(axis).min(off(axis + 2)) <= (0.02 * length).max(0.5)
    })
}

/// Images that were painted over by a part of themselves.
#[derive(Default)]
pub struct Repaints {
    /// The images that are left.
    pub images: Vec<BBox>,
    /// The boxes around such images.
    pub frames: Vec<BBox>,
    /// The drawings between them.
    pub used: BTreeSet<usize>,
}

/// Finds images over which a part of them was painted again. `figures` are
/// the drawings that may lie between, `fixed` the boxes of everything else.
pub fn repaints(
    source: &Source,
    figures: &[BBox],
    fixed: &[BBox],
    linked: &BTreeSet<i64>,
    reader: &dyn Reader,
) -> Repaints {
    let boxes = &source.images;
    let mut found = Repaints::default();
    let mut used: Vec<BBox> = Vec::new();
    let mut attempts = 0;
    let lines = source.lines();
    for (i, figure) in figures.iter().enumerate() {
        let near: Vec<&BBox> = boxes.iter().filter(|b| geom::share_of_smaller(b, figure) >= 0.5).collect();
        let pairs = (0..near.len()).flat_map(|a| (a + 1..near.len()).map(move |b| (a, b)));
        for (a, b) in pairs {
            let (first, second) = (near[a], near[b]);
            if attempts == MOST_PROOFS {
                break;
            }
            if used.contains(first) || used.contains(second) {
                continue;
            }
            let (base, overlay) = if covers_edge(first, second) { (first, second) } else { (second, first) };
            if !covers_edge(base, overlay) {
                continue;
            }
            let frame = geom::union(base, overlay);
            let others = figures.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| b);
            let others = others.chain(boxes.iter().filter(|b| *b != base && *b != overlay));
            if fixed
                .iter()
                .chain(&source.signatures)
                .chain(others)
                .any(|b| geom::intersects(b, &frame) || geom::intersects(b, figure))
            {
                continue;
            }
            let is_in_the_way = |l: &&Line| {
                geom::contains(&frame, geom::center_x(&l.bbox), geom::center_y(&l.bbox))
                    && (l.kind.is_some()
                        || linked.contains(&l.source)
                        || geom::share_in(&l.ink_or_box(), &frame) < 0.98)
            };
            if rasters::is_text_background(source, &frame) || lines.iter().any(is_in_the_way) {
                continue;
            }
            attempts += 1;
            if reader.is_repaint(source.index, base, overlay, figure) {
                found.frames.push(frame);
                used.extend([*base, *overlay]);
                found.used.insert(i);
                break;
            }
        }
        if attempts == MOST_PROOFS {
            break;
        }
    }
    found.images = boxes.iter().filter(|b| !used.contains(b)).copied().collect();
    found
}

/// Finds the image that a form with text lies on, and what is seen of it.
pub fn find_underlays(source: &Source, forms: &mut [Block], others: &[BBox], reader: &dyn Reader) {
    let page = source.size[0] * source.size[1];
    if page == 0.0 {
        return;
    }
    let boxes: Vec<BBox> = forms.iter().map(|b| b.bbox).collect();
    let inks: Vec<BBox> =
        source.lines().iter().filter(|l| !pyext::strip(&l.text).is_empty()).map(|l| l.ink_or_box()).collect();
    let mut attempts = 0;
    for (i, form) in forms.iter_mut().enumerate() {
        let note = form.bbox;
        let near: Vec<&BBox> = source.images.iter().filter(|b| geom::share_of_smaller(b, &note) >= 0.5).collect();
        let [base] = near[..] else { continue };
        let is_apart = |b: &BBox| geom::share_of_smaller(base, b) < 0.1;
        let own: Vec<&BBox> = inks.iter().filter(|b| geom::share_in(b, base) >= 0.5).collect();
        if !(0.01..=0.55).contains(&(geom::area(base) / page))
            || geom::share_in(&note, base) < 0.995
            || geom::area(&note) > 0.4 * geom::area(base)
            || !source.images.iter().filter(|b| *b != base).all(is_apart)
            || !boxes.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| b).chain(others).all(is_apart)
            || own.is_empty()
            || own.iter().any(|b| geom::share_in(b, &note) < 0.95)
        {
            continue;
        }
        attempts += 1;
        let unit = geom::to_unit(base, source.size);
        if let Some(picture) = reader.underlay(source.index, base, &note, &unit) {
            let mut image = Block::image(*base, String::new());
            image.picture = Some(picture);
            form.underlay = Some(Box::new(image));
        }
        if attempts == MOST_PROOFS {
            break;
        }
    }
}

fn plain(text: &str) -> String {
    pyext::split_ws(text).collect::<Vec<_>>().join(" ")
}

/// Notes the titles that stand on an image above another one that lies on it.
/// `lines` get copies of the lines of these titles.
pub fn find_backdrops(source: &Source, lines: &mut Lines, images: &mut [Block]) {
    for info in &source.composites {
        let Some((inner, crop)) = info.pair.filter(|(_, crop)| *crop != info.bbox) else { continue };
        if !images.iter().any(|b| b.bbox == inner) {
            continue;
        }
        let Some(outer) = images.iter_mut().rev().find(|b| b.bbox == info.bbox) else { continue };
        let is_label = |l: &&Line| {
            let ink = l.ink_or_box();
            l.is_upright()
                && !pyext::strip(&l.text).is_empty()
                && ink[3] < crop[1]
                && geom::share_in(&ink, &info.bbox) >= 0.95
        };
        let all = source.lines();
        let own: Vec<&Line> = all.iter().filter(|l| is_label(l)).copied().collect();
        if own.is_empty() || plain(&labels::content(&own, source.size)) != plain(&outer.content) {
            continue;
        }
        let outside = all.iter().filter(|l| l.height > 0.0 && geom::share_in(&l.bbox, &info.bbox) <= 0.05);
        let body = geom::median(outside.map(|l| l.height));
        let rows = own.into_iter().map(|line| {
            let is_title =
                body != 0.0 && line.height >= 1.4 * body && line.weight.filter(|w| *w != 0.0).unwrap_or(400.0) >= 600.0;
            let mut line = line.clone();
            line.kind = Some(if is_title { Kind::ParagraphTitle } else { Kind::Text });
            line.read_markers();
            line
        });
        let ids: Vec<Id> = lines.extend(rows.collect::<Vec<_>>());
        let titles = paragraphs::build(lines, &ids, &Around { size: source.size, ..Around::default() });
        let text = titles.iter().map(|b| plain(&b.content)).collect::<Vec<_>>().join(" ");
        if text == plain(&outer.content) {
            outer.backdrop = Some(Box::new(Backdrop { inner, content: outer.content.clone(), titles }));
        }
    }
}

/// Puts titles in the place of the images that are only their backdrops.
pub fn replace_backdrops(blocks: Vec<Block>) -> Vec<Block> {
    if !blocks.iter().any(|b| b.backdrop.is_some()) {
        return blocks;
    }
    let images: Vec<BBox> = blocks.iter().filter(|b| b.kind == Kind::Image).map(|b| b.bbox).collect();
    let owners: Vec<BBox> = blocks.iter().filter_map(|b| b.owner).collect();
    let mut out = Vec::new();
    for mut block in blocks {
        match block.backdrop.take() {
            Some(found)
                if images.contains(&found.inner) && block.content == found.content && !owners.contains(&block.bbox) =>
            {
                out.extend(found.titles);
            }
            _ => out.push(block),
        }
    }
    out
}

/// Tables whose text is drawn as outlines, on a page with a watermark. They
/// become images. `covered` are the boxes of what was found already.
pub fn outlined_grids(source: &Source, covered: &[BBox]) -> Vec<Block> {
    let lines = source.lines();
    let heights: Vec<f64> = lines.iter().map(|l| l.height).filter(|h| *h > 0.0).collect();
    if source.discarded_forms.is_empty() || source.paths.len() < 20 || heights.is_empty() {
        return Vec::new();
    }
    let em = geom::median(heights);
    let all = local_rules(&source.rules, source.size, 0);
    let slack = (0.3 * em).max(1.5);
    let grid = |rules: Vec<crate::model::LocalRule>| {
        let bbox = geom::hull(rules.iter().map(|r| &r.bbox)).filter(|_| rules.len() >= 4)?;
        let has_text = |l: &&Line| !pyext::strip(&l.text).is_empty() && geom::share_in(&l.bbox, &bbox) >= 0.8;
        if covered.iter().any(|b| geom::share_in(&bbox, b) >= 0.9) || lines.iter().any(has_text) {
            return None;
        }
        let is_rail = |r: &&crate::model::LocalRule| {
            !r.is_horizontal
                && r.bbox[1] <= bbox[1] + slack
                && r.bbox[3] >= bbox[3] - slack
                && (bbox[0] - slack..=bbox[2] + slack).contains(&geom::center_x(&r.bbox))
        };
        let mut rails: Vec<_> = all.iter().filter(is_rail).collect();
        rails.sort_by(|a, b| geom::order(geom::center_x(&a.bbox), geom::center_x(&b.bbox)));
        let xs: Vec<f64> = rails.iter().map(|r| geom::center_x(&r.bbox)).collect();
        if xs.len() < 4
            || (xs[0] - bbox[0]).abs() > slack
            || (xs[xs.len() - 1] - bbox[2]).abs() > slack
            || xs.windows(2).any(|w| w[1] - w[0] < 2.0 * em)
        {
            return None;
        }
        let ys: Vec<f64> = rules.iter().map(|r| geom::center_y(&r.bbox)).collect();
        let is_glyph = |b: &BBox| {
            let limits = 0.1..=2.5 * em;
            limits.contains(&geom::width(b)) && limits.contains(&geom::height(b)) && geom::share_in(b, &bbox) >= 0.95
        };
        let mut cells: std::collections::BTreeMap<(usize, usize), usize> = Default::default();
        for path in source.paths.iter().filter(|p| p.filled && p.segments >= 4 && is_glyph(&p.bbox)) {
            let (x, y) = (geom::center_x(&path.bbox), geom::center_y(&path.bbox));
            let cell = (xs.partition_point(|v| *v <= x), ys.partition_point(|v| *v <= y));
            *cells.entry(cell).or_default() += 1;
        }
        let used =
            cells.iter().filter(|((x, y), n)| (1..xs.len()).contains(x) && (1..ys.len()).contains(y) && **n >= 2);
        let (columns, rows): (BTreeSet<usize>, BTreeSet<usize>) = used.map(|(cell, _)| *cell).unzip();
        if columns.len() < 3 || rows.len() < 3 {
            return None;
        }
        let whole = rails.iter().fold(bbox, |b, r| geom::union(&b, &r.bbox));
        geom::clip(whole, source.size).map(|b| Block::image(b, String::new()))
    };
    rules::grids(&all, em).into_iter().filter_map(grid).collect()
}
