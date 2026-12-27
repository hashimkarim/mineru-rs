//! What a page shows before its blocks are made: the port of
//! `layout_diagnostics.py`, as far as pages are judged by it.

use std::collections::{BTreeSet, HashMap};

use blocks::block::{Block, Content, Kind as BlockKind};
use pdfdoc::paths::PathInfo;
use pyext::re;

use super::is_crop;
use crate::captions;
use crate::formulas::vectors::Shape;
use crate::geom::{self, BBox, Size};
use crate::glyphs::{self, Glyphs};
use crate::layout::Layout;
use crate::model::{Id, Kind};
use crate::source::{BoxMap, Source};
use crate::tables::visual::{self, VisualTable};

/// A line of the body text.
#[derive(Clone, Debug)]
struct SourceRow {
    /// As if the text were upright.
    bbox: BBox,
    angle: i32,
    glyphs: Glyphs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Origin {
    Drawing,
    Raster,
}

/// How a banner looks, to know it again on other pages.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Look {
    Drawing(Shape, Vec<(i32, Option<[u32; 4]>, bool)>),
    Raster([u8; 32]),
}

/// A banner by its place in hundredths of the page and its look.
type Banner = ([i64; 4], Look);

/// How much is drawn on a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub rules: usize,
    pub visible_paths: usize,
    pub paths: usize,
}

impl Summary {
    pub fn new(rules: usize, paths: &[PathInfo]) -> Self {
        Self { rules, visible_paths: paths.iter().filter(|p| p.filled || p.stroked).count(), paths: paths.len() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Evidence {
    pub size: Size,
    rows: Vec<SourceRow>,
    columns: HashMap<i32, Vec<(f64, f64)>>,
    visuals: Vec<(Origin, BBox)>,
    banners: Vec<((Origin, BBox), Banner)>,
    tables: Vec<VisualTable>,
    /// Lines that steer a program, in shares of the page.
    pub controls: Vec<BBox>,
    pub drawings: Option<Summary>,
    /// Characters that need not be in a block.
    pub suppressed: Glyphs,
}

/// The place of a banner at the top or bottom of a page, in hundredths.
fn banner_place(b: &BBox, size: Size) -> Option<[i64; 4]> {
    let [width, height] = size;
    if width <= 0.0 || height <= 0.0 || geom::width(b) < 0.45 * width || geom::height(b) > 0.11 * height {
        return None;
    }
    if !(b[3] <= 0.135 * height || b[1] >= 0.865 * height) {
        return None;
    }
    let mut place = [0; 4];
    for (i, v) in b.iter().enumerate() {
        place[i] = (pyext::round_n(v / size[i % 2], 2) * 100.0).round() as i64;
    }
    Some(place)
}

fn column_of(b: &BBox, columns: &[(f64, f64)]) -> Option<usize> {
    let holds = |(left, right): &(f64, f64)| b[2].min(*right) - b[0].max(*left) >= 0.6 * geom::width(b);
    let mut found = columns.iter().enumerate().filter(|(_, column)| holds(column)).map(|(i, _)| i);
    found.next().filter(|_| found.next().is_none())
}

fn are_adjacent(first: &BBox, second: &BBox) -> bool {
    let height = geom::height(first).max(geom::height(second));
    let step = geom::center_y(second) - geom::center_y(first);
    0.35 * height <= step && step <= 2.5 * height && geom::overlap_x(first, second) >= 0.4
}

/// The characters of a block and those in it.
fn glyphs_of(block: &Block) -> Glyphs {
    match &block.content {
        Content::Blocks(children) => glyphs::merge(children.iter().map(glyphs_of).chain([block.hints.glyphs.clone()])),
        _ => block.hints.glyphs.clone(),
    }
}

impl Evidence {
    /// Notes the body text of a page and what looks like a table to a reader.
    /// `known` is text that surely belongs to the body.
    pub fn new(source: &Source, drawings: Option<Summary>, known: &Glyphs) -> Self {
        let size = source.size;
        let mut out = Self { size, drawings, ..Self::default() };
        let all = source.lines();
        let is_caption = |id: &Id| captions::is_caption(&source.lines[*id].text);
        let ids: Vec<Id> = source.ids.iter().copied().filter(|id| !is_caption(id)).collect();
        out.controls = super::program::controls(&source.lines.view(&ids), size);
        let mut body = Vec::new();
        for id in ids {
            let line = &source.lines[id];
            let Some(bbox) = geom::clip(line.ink_or_box(), size) else { continue };
            if !matches!(line.kind, None | Some(Kind::Text)) || line.starts_caption || line.only_formula {
                continue;
            }
            let glyphs = glyphs::of_chars(line.chars.iter().map(|c| &**c));
            let is_body = || {
                let words = re!(r"[^\W\d_]+").find_all(&line.text);
                glyphs::count(&glyphs) >= 8
                    && (words.len() >= 2 || words.iter().any(|w| pyext::len(w) >= 6 && !w.is_ascii()))
            };
            if glyphs.is_empty() || !glyphs::overlap(&glyphs, known) && !is_body() {
                continue;
            }
            body.push(id);
            out.rows.push(SourceRow { bbox: geom::upright(&bbox, size, line.angle), angle: line.angle, glyphs });
        }
        for angle in out.rows.iter().map(|row| row.angle).collect::<BTreeSet<_>>() {
            let lanes = Layout::new(&source.lines, &body, size, angle, &[]).lanes;
            out.columns.insert(angle, lanes.iter().map(|lane| (lane.left, lane.right)).collect());
        }
        out.tables = visual::find(&all, &source.rules, &source.paths, size);
        out
    }

    /// Adds what the rest of the page shows to what its structure does.
    pub fn extend(&mut self, rest: Self) {
        self.visuals.extend(rest.visuals);
        rest.banners.into_iter().for_each(|(key, banner)| self.set_banner(key, banner));
        self.tables.extend(rest.tables);
        self.controls.extend(rest.controls);
    }

    fn add(&mut self, origin: Origin, boxes: impl IntoIterator<Item = BBox>) {
        let least = 0.02 * self.size[0] * self.size[1];
        let clipped = boxes.into_iter().filter_map(|b| geom::clip(b, self.size));
        self.visuals.extend(clipped.filter(|b| geom::area(b) >= least).map(|b| (origin, b)));
    }

    /// Notes drawings, but not bands along the top or bottom edge.
    pub fn add_drawings(&mut self, boxes: impl IntoIterator<Item = BBox>) {
        let [width, height] = self.size;
        let is_band = |b: &BBox| {
            b[0] <= 0.01 * width
                && b[2] >= 0.99 * width
                && ((b[1] <= 0.01 * height && b[3] <= 0.1 * height) || (b[1] >= 0.9 * height && b[3] >= 0.99 * height))
        };
        let boxes: Vec<BBox> = boxes.into_iter().filter(|b| !is_band(b)).collect();
        self.add(Origin::Drawing, boxes);
    }

    pub fn add_rasters(&mut self, boxes: impl IntoIterator<Item = BBox>) {
        self.add(Origin::Raster, boxes);
    }

    fn banners_of(&self, origin: Origin, protected: &[BBox]) -> Vec<(BBox, [i64; 4])> {
        let own = self.visuals.iter().filter(|(o, _)| *o == origin).map(|(_, b)| *b);
        let is_free = |b: &BBox| !protected.iter().any(|graphic| geom::share_in(b, graphic) >= 0.85);
        own.filter_map(|b| Some((b, banner_place(&b, self.size)?))).filter(|(b, _)| is_free(b)).collect()
    }

    fn set_banner(&mut self, key: (Origin, BBox), banner: Banner) {
        match self.banners.iter_mut().find(|(known, _)| *known == key) {
            Some((_, old)) => *old = banner,
            None => self.banners.push((key, banner)),
        }
    }

    pub fn note_drawn_banners(&mut self, paths: &[PathInfo], protected: &[BBox]) {
        for (b, place) in self.banners_of(Origin::Drawing, protected) {
            let is_member = |p: &&PathInfo| {
                geom::height(&p.bbox) >= 0.05 * geom::height(&b)
                    && geom::area(&p.bbox) >= 0.002 * geom::area(&b)
                    && geom::share_in(&p.bbox, &b) >= 0.95
            };
            let members: Vec<&PathInfo> = paths.iter().filter(is_member).collect();
            if members.len() >= 2 {
                let mut ink: Vec<_> = members.iter().map(|p| (p.segments, p.fill, p.stroked)).collect();
                ink.sort_unstable();
                let look = Look::Drawing(Shape::new(&members, &b), ink);
                self.set_banner((Origin::Drawing, b), (place, look));
            }
        }
    }

    pub fn note_raster_banners(&mut self, fingerprints: &BoxMap<[u8; 32]>, protected: &[BBox]) {
        for (b, place) in self.banners_of(Origin::Raster, protected) {
            if let Some(fingerprint) = fingerprints.get(&b) {
                self.set_banner((Origin::Raster, b), (place, Look::Raster(*fingerprint)));
            }
        }
    }

    fn banner(&self, visual: &(Origin, BBox)) -> Option<&Banner> {
        self.banners.iter().find(|(key, _)| key == visual).map(|(_, banner)| banner)
    }

    fn place(&self, block: &Block) -> Option<BBox> {
        Some(super::scaled(&block.bbox?, self.size))
    }

    /// Whether lines of the body text are in no block, or in several.
    pub fn text_is_lost(&self, blocks: &[Block]) -> bool {
        if self.rows.is_empty() {
            return false;
        }
        let (mut handled, mut twice) = (Glyphs::new(), Glyphs::new());
        let mut owners: Vec<(Glyphs, BBox)> = Vec::new();
        let mut has_output = false;
        for block in blocks {
            let Some(b) = self.place(block) else { continue };
            has_output = true;
            let members = glyphs_of(block);
            if members.is_empty() {
                continue;
            }
            if glyphs::overlap(&handled, &members) {
                for (seen, bounds) in &owners {
                    let shared = glyphs::common(&members, seen);
                    if !shared.is_empty() && geom::share_in(bounds, &b) < 0.99 && geom::share_in(&b, bounds) < 0.99 {
                        twice = glyphs::merge([twice, shared]);
                    }
                }
            }
            handled = glyphs::merge([handled, members.clone()]);
            owners.push((members, b));
        }
        handled = glyphs::merge([handled, self.suppressed.clone()]);
        let mut lanes: HashMap<(i32, Option<usize>), Vec<&SourceRow>> = HashMap::new();
        let columns = |angle: i32| self.columns.get(&angle).map_or(&[][..], Vec::as_slice);
        for row in &self.rows {
            lanes.entry((row.angle, column_of(&row.bbox, columns(row.angle)))).or_default().push(row);
        }
        lanes.into_iter().any(|((angle, lane), mut rows)| {
            rows.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
            let mut previous: Option<&SourceRow> = None;
            for row in rows {
                let count = glyphs::count(&row.glyphs);
                let kept = glyphs::count(&glyphs::common(&row.glyphs, &handled));
                let bad = count - kept + glyphs::count(&glyphs::common(&row.glyphs, &twice));
                if !has_output && bad > 0 {
                    return true;
                }
                if bad * 2 <= count {
                    previous = None;
                    continue;
                }
                if let Some(before) = previous
                    && (lane.is_some() || columns(angle).len() < 2)
                    && are_adjacent(&before.bbox, &row.bbox)
                {
                    return true;
                }
                previous = Some(row);
            }
            false
        })
    }

    /// Whether an image covers what a reader sees as a table.
    pub fn table_is_picture(&self, blocks: &[Block]) -> bool {
        let of = |test: &dyn Fn(BlockKind) -> bool| -> Vec<BBox> {
            blocks.iter().filter(|b| test(b.kind)).filter_map(|b| self.place(b)).collect()
        };
        if self.tables.is_empty() {
            return false;
        }
        let images = of(&is_crop);
        let tables = of(&|kind| kind == BlockKind::Table);
        !images.is_empty()
            && self.tables.iter().any(|table| {
                let area = geom::area(&table.bbox);
                geom::covered_area(&table.bbox, &images) >= 0.9 * area
                    && geom::covered_area(&table.bbox, &tables) < 0.75 * area
            })
    }

    /// Whether a large figure is in no block.
    pub fn misses_visual(&self, blocks: &[Block]) -> bool {
        let page = self.size[0] * self.size[1];
        if self.visuals.is_empty() || page <= 0.0 {
            return false;
        }
        let (mut visuals, mut tables) = (Vec::new(), Vec::new());
        for block in blocks {
            let Some(b) = self.place(block) else { continue };
            let is_table = block.kind == BlockKind::Table;
            if is_crop(block.kind) || block.kind == BlockKind::Equation || (is_table && block.image.inline.is_some()) {
                visuals.push(b);
            }
            if is_table {
                tables.push(b);
            }
        }
        let with_tables = [visuals.clone(), tables].concat();
        self.visuals.iter().any(|(origin, b)| {
            let area = geom::area(b);
            let share = area / page;
            if area <= 0.0 || share > 0.85 {
                return false;
            }
            let covers = if *origin == Origin::Drawing { &with_tables } else { &visuals };
            let covered = geom::covered_area(b, covers) / area;
            covered < 0.5 && share * (1.0 - covered) >= 0.15
        })
    }
}

/// Lets go of banners that are on three pages or more.
pub fn forget_repeated<'a>(pages: impl Iterator<Item = &'a mut Evidence>) {
    let mut pages: Vec<&mut Evidence> = pages.collect();
    let mut counts: HashMap<Banner, usize> = HashMap::new();
    for page in &pages {
        let own: std::collections::HashSet<&Banner> = page.banners.iter().map(|(_, banner)| banner).collect();
        for banner in own {
            *counts.entry(banner.clone()).or_default() += 1;
        }
    }
    for page in &mut pages {
        let is_rare = |visual: &(Origin, BBox)| page.banner(visual).is_none_or(|banner| counts[banner] < 3);
        let kept = page.visuals.iter().filter(|v| is_rare(v)).copied().collect();
        page.visuals = kept;
    }
}
