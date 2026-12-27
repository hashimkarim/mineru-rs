//! What the text and the titles of a document look like.

use docvortex_core::statistics::ordered_clusters;

use super::{Setting, angles, classify, is_inside, usual_height};
use crate::geom::{self, BBox};
use crate::lanes::{self, Lane};
use crate::model::{FORCE_BOLD, ITALIC, Id, Kind, Line, Lines, Signature};
use crate::page::Page;

/// The text of a document.
#[derive(Clone, Debug)]
pub struct Body {
    pub height: f64,
    pub weight: Option<f64>,
    /// Fonts without emphasis that are found on several pages.
    pub fonts: Vec<Signature>,
    /// Heights that the file states wrongly had to be repaired.
    pub has_repairs: bool,
}

struct Sample<'a> {
    height: f64,
    page: usize,
    width: f64,
    font: Option<&'a Signature>,
    weight: Option<f64>,
}

/// Whether the weights are clearly different.
pub(super) fn weights_differ(a: Option<f64>, b: Option<f64>) -> bool {
    a.zip(b).is_some_and(|(a, b)| (a - b).abs() >= 100.0 && a.max(b) >= 1.15 * a.min(b))
}

/// Whether a line is clearly bolder than the text.
pub(super) fn is_bolder(line: Option<f64>, body: Option<f64>) -> bool {
    line.zip(body).is_some_and(|(line, body)| line >= (body + 100.0).max(1.15 * body))
}

fn is_regular(font: &Signature, weights: &[f64], body: Option<f64>) -> bool {
    font.flags & (ITALIC | FORCE_BOLD) == 0
        && (weights.is_empty() || !is_bolder(Some(geom::median(weights.iter().copied())), body))
}

fn count_pages(pages: impl Iterator<Item = usize>) -> usize {
    pages.collect::<std::collections::BTreeSet<_>>().len()
}

impl Body {
    /// Reads the text of all pages. `by_font` takes the size of the font for
    /// the height where the two differ.
    pub fn of(pages: &[Page], by_font: bool) -> Option<Self> {
        let open = |page: &Page| page.lines().iter().filter(|l| l.kind.is_none()).count();
        let is_sparse = pages.iter().map(open).sum::<usize>() <= 6;
        let mut samples = Vec::new();
        for (i, page) in pages.iter().enumerate() {
            let tables = if is_sparse { &page.table_lines[..] } else { &[] };
            for line in page.lines().into_iter().chain(tables).filter(|l| l.kind.is_none()) {
                let b = geom::upright(&line.bbox, page.size, line.angle);
                let height = if by_font { lanes::font_scale(line, &b) } else { lanes::scale(line, &b) };
                let width = (b[2] - b[0]).max(0.0) / geom::upright_size(page.size, line.angle)[0].max(0.1);
                if height > 0.0 && width > 0.0 {
                    let font = line.font.as_ref().filter(|_| line.font_coverage >= 0.75);
                    samples.push(Sample { height, page: i, width, font, weight: line.weight });
                }
            }
        }
        if samples.is_empty() {
            return None;
        }
        let clusters = ordered_clusters(samples.iter().map(|s| s.height).collect(), 0.0, 0.1, false)?;
        let pages_of = |cluster: &Vec<usize>| count_pages(cluster.iter().map(|i| samples[*i].page));
        let mut eligible: Vec<&Vec<usize>> = clusters.iter().filter(|c| pages_of(c) >= 2).collect();
        if eligible.is_empty() {
            eligible = clusters.iter().collect();
        }
        if pages.len() == 1 && samples.len() >= 6 {
            let repeated: Vec<&Vec<usize>> = eligible.iter().copied().filter(|c| c.len() >= 3).collect();
            if !repeated.is_empty() {
                eligible = repeated;
            }
        }
        let mut best: Option<(&Vec<usize>, (f64, usize, usize))> = None;
        for cluster in eligible {
            let width = pyext::pysum(cluster.iter().map(|i| samples[*i].width));
            let key = (width, pages_of(cluster), cluster.len());
            if best.is_none_or(|(_, known)| key > known) {
                best = Some((cluster, key));
            }
        }
        let height = geom::median(best?.0.iter().map(|i| samples[*i].height));
        let is_body = |s: &&Sample| (0.9..=1.1).contains(&(s.height / height));
        let weights: Vec<f64> = samples.iter().filter(is_body).filter_map(|s| s.weight).collect();
        let weight = (!weights.is_empty()).then(|| geom::median(weights));

        struct Font<'a> {
            name: &'a Signature,
            pages: std::collections::BTreeSet<usize>,
            width: f64,
            weights: Vec<f64>,
        }
        let mut fonts: Vec<Font> = Vec::new();
        for sample in samples.iter().filter(is_body) {
            let Some(name) = sample.font else { continue };
            let at = fonts.iter().position(|f| f.name == name).unwrap_or_else(|| {
                fonts.push(Font { name, pages: Default::default(), width: 0.0, weights: Vec::new() });
                fonts.len() - 1
            });
            fonts[at].pages.insert(sample.page);
            fonts[at].width += sample.width;
            fonts[at].weights.extend(sample.weight);
        }
        let is_usual = |f: &&Font| {
            f.pages.len() >= 3
                && f.width >= 2.0
                && f.width >= 0.75 * f.pages.len() as f64
                && is_regular(f.name, &f.weights, weight)
        };
        let fonts = fonts.iter().filter(is_usual).map(|f| f.name.clone()).collect();
        let has_repairs = pages.iter().any(|p| p.lines().iter().any(|l| l.is_scale_repaired));
        Some(Self { height: height.max(0.1), weight, fonts, has_repairs })
    }

    /// Whether the line has one of the usual fonts.
    pub fn has_font(&self, line: &Line) -> bool {
        line.font_coverage >= 0.5 && self.fonts.iter().any(|f| lanes::share_family(line.font.as_ref(), Some(f)))
    }
}

/// The text of a column.
#[derive(Clone, Debug)]
pub(super) struct LaneBody {
    pub height: f64,
    pub font: Option<Signature>,
    pub weight: Option<f64>,
    /// The usual gap between its rows.
    pub gap: f64,
    /// The share of the text in each font.
    pub shares: Vec<(Signature, f64)>,
    pub rows: usize,
}

fn add_width(shares: &mut Vec<(Signature, f64)>, font: &Signature, width: f64) {
    match shares.iter_mut().find(|(f, _)| f == font) {
        Some((_, sum)) => *sum += width,
        None => shares.push((font.clone(), width)),
    }
}

impl LaneBody {
    pub fn of(lines: &Lines, lane: &mut Lane) -> Self {
        let open = lane.items.iter().filter(|item| lines[item.0].kind.is_none());
        let rows: Vec<(&Line, f64, f64)> =
            open.map(|item| (&lines[item.0], lanes::row_scale(lines.row(item)), item.1[2] - item.1[0])).collect();
        if rows.is_empty() {
            return Self { height: 1.0, font: None, weight: None, gap: 0.35, shares: Vec::new(), rows: 0 };
        }
        let width = lane.width();
        let has_long = rows.iter().any(|row| row.2 >= 0.45 * width);
        let is_body = |row: &&(&Line, f64, f64)| !has_long || row.2 >= 0.45 * width;
        let height = geom::median(rows.iter().filter(is_body).map(|row| row.1));
        let is_usual = |h: f64| (0.75..=1.35).contains(&(h / height));
        let (mut fonts, mut shares, mut total) = (Vec::new(), Vec::new(), 0.0);
        for row in &rows {
            let Some(font) = row.0.font.as_ref().filter(|_| row.0.font_coverage >= 0.75) else { continue };
            let own = row.2.max(0.1);
            add_width(&mut shares, font, own);
            total += own;
            if is_body(&row) && is_usual(row.1) {
                add_width(&mut fonts, font, own);
            }
        }
        for share in &mut shares {
            share.1 /= total;
        }
        let font = geom::first_max(fonts, |f| f.1).map(|f| f.0);
        let has_font = |row: &&(&Line, f64, f64)| font.is_none() || row.0.font == font;
        let weights: Vec<f64> =
            rows.iter().filter(is_body).filter(has_font).filter(|r| is_usual(r.1)).filter_map(|r| r.0.weight).collect();
        let count = rows.iter().filter(is_body).count();
        let weight = (!weights.is_empty()).then(|| geom::median(weights));
        let gap = lanes::usual_gap(lines, lane).0;
        Self { height: height.max(0.1), font, weight, gap, shares, rows: count }
    }

    pub fn share(&self, font: Option<&Signature>) -> f64 {
        font.and_then(|font| self.shares.iter().find(|(f, _)| f == font)).map_or(1.0, |(_, share)| *share)
    }

    /// Whether the line surely has another font than the text.
    pub fn has_other_font(&self, line: &Line) -> bool {
        self.font.is_some() && line.font.is_some() && !lanes::share_family(line.font.as_ref(), self.font.as_ref())
    }
}

/// The text of columns, read again when one of their lines becomes a title.
pub(super) struct LaneBodies {
    pub lanes: Vec<Lane>,
    bodies: Vec<Option<LaneBody>>,
}

impl LaneBodies {
    pub fn new(lanes: Vec<Lane>) -> Self {
        let bodies = vec![None; lanes.len()];
        Self { lanes, bodies }
    }

    pub fn body(&mut self, lines: &Lines, lane: usize) -> LaneBody {
        self.bodies[lane].get_or_insert_with(|| LaneBody::of(lines, &mut self.lanes[lane])).clone()
    }

    pub fn change(&mut self, id: Id) {
        for (lane, body) in self.lanes.iter().zip(&mut self.bodies) {
            if lane.items.iter().any(|item| item.0 == id) {
                *body = None;
            }
        }
    }
}

/// Where a line stands in its column: whether it is centered, and how far it
/// is from the middle or the left edge.
pub(super) fn alignment(b: &BBox, lane: &Lane, height: f64) -> Option<(bool, f64)> {
    let width = lane.width();
    let from_center = (geom::center_x(b) - (lane.left + lane.right) / 2.0) / width;
    if from_center.abs() <= 0.12 && b[2] - b[0] <= 0.85 * width {
        return Some((true, from_center));
    }
    ((b[0] - lane.left).abs() <= 3.0 * height).then(|| (false, (b[0] - lane.left) / width))
}

/// A look that titles have again and again.
#[derive(Clone, Debug)]
pub struct Style {
    pub family: String,
    pub flags: i32,
    /// Its height in heights of the text.
    pub ratio: f64,
    pub weight: Option<f64>,
    pub is_centered: bool,
    pub offset: f64,
    pub count: usize,
    pub pages: usize,
}

/// The looks of a document's titles.
#[derive(Clone, Debug)]
pub struct Styles(pub Vec<Style>);

struct Seed {
    family: String,
    flags: i32,
    ratio: f64,
    weight: Option<f64>,
    is_centered: bool,
    offset: f64,
    page: usize,
}

fn fits(seed: &Seed, cluster: &[Seed]) -> bool {
    let first = &cluster[0];
    let ratio = geom::median(cluster.iter().map(|s| s.ratio));
    let offset = geom::median(cluster.iter().map(|s| s.offset));
    seed.family == first.family
        && seed.flags == first.flags
        && seed.is_centered == first.is_centered
        && (seed.ratio - ratio).abs() <= 0.1 * ratio
        && (seed.offset - offset).abs() <= 0.12
        && !weights_differ(seed.weight, usual_weight(cluster))
}

fn usual_weight(cluster: &[Seed]) -> Option<f64> {
    let weights: Vec<f64> = cluster.iter().filter_map(|s| s.weight).collect();
    (!weights.is_empty()).then(|| geom::median(weights))
}

/// The titles of a page as they are found without knowing their looks.
fn seeds(page: &Page, index: usize, body: &Body) -> Vec<Seed> {
    let mut lines = page.lines.clone();
    let containers = page.containers();
    let setting = Setting { containers: &containers, body: Some(body), ..Setting::new(page.size, index) };
    classify(&mut lines, &page.ids, &setting);
    let mut seeds = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for angle in angles(&lines, &page.ids, |_| true) {
        let own: Vec<Id> = page.ids.iter().copied().filter(|id| lines[*id].angle == angle).collect();
        let items = lines.items(&own, page.size);
        let width = geom::upright_size(page.size, angle)[0];
        let boxes: Vec<BBox> = containers.iter().map(|b| geom::upright(b, page.size, angle)).collect();
        for lane in lanes::infer(&lines, &items, width, usual_height(&lines, &items), true) {
            for (id, b) in &lane.items {
                let line = &lines[*id];
                let ratio = lanes::scale(line, b) / body.height;
                let is_large = index > 0
                    && line.kind.is_none()
                    && ratio >= 1.3
                    && b[2] - b[0] <= 0.8 * width
                    && !is_inside(b, &boxes);
                let Some(font) = line.font.as_ref().filter(|_| line.font_coverage >= 0.75) else { continue };
                let row = (angle, line.row.unwrap_or(line.source));
                if !(line.is(Kind::ParagraphTitle) || is_large) || seen.contains(&row) || font.family.is_empty() {
                    continue;
                }
                let Some((is_centered, offset)) = alignment(b, &lane, body.height) else { continue };
                seeds.push(Seed {
                    family: font.family.clone(),
                    flags: font.flags,
                    ratio,
                    weight: line.weight,
                    is_centered,
                    offset,
                    page: index,
                });
                seen.insert(row);
            }
        }
    }
    seeds
}

fn is_same_family(a: &str, b: &str) -> bool {
    let without = |name: &str, other: &str| {
        [",bold", "bold", ",regular", "regular", ",medium", "medium"]
            .iter()
            .any(|suffix| name.strip_suffix(suffix) == Some(other))
    };
    a == b || without(a, b) || without(b, a)
}

impl Styles {
    pub fn of(pages: &[Page], body: Option<&Body>) -> Option<Self> {
        let body = body?;
        let mut seeds: Vec<Seed> = pages.iter().enumerate().flat_map(|(i, page)| self::seeds(page, i, body)).collect();
        seeds.sort_by(|a, b| {
            let key = |s: &Seed| (s.flags, !s.is_centered);
            a.family.cmp(&b.family).then(key(a).cmp(&key(b))).then(geom::order(a.ratio, b.ratio))
        });
        let mut clusters: Vec<Vec<Seed>> = Vec::new();
        for seed in seeds {
            match clusters.iter_mut().find(|cluster| fits(&seed, cluster)) {
                Some(cluster) => cluster.push(seed),
                None => clusters.push(vec![seed]),
            }
        }
        let style = |cluster: &Vec<Seed>| {
            let pages = count_pages(cluster.iter().map(|s| s.page));
            (cluster.len() >= 3 || pages >= 2).then(|| Style {
                family: cluster[0].family.clone(),
                flags: cluster[0].flags,
                ratio: geom::median(cluster.iter().map(|s| s.ratio)),
                weight: usual_weight(cluster),
                is_centered: cluster[0].is_centered,
                offset: geom::median(cluster.iter().map(|s| s.offset)),
                count: cluster.len(),
                pages,
            })
        };
        let mut styles: Vec<Style> = clusters.iter().filter_map(style).collect();
        styles.sort_by_key(|s| std::cmp::Reverse((s.pages, s.count)));
        (!styles.is_empty()).then_some(Self(styles))
    }

    /// The line's font and height, and where it stands.
    fn read<'a>(line: &'a Line, b: &BBox, lane: &Lane, body: &Body) -> Option<(&'a Signature, f64, (bool, f64))> {
        let font = line.font.as_ref().filter(|f| line.font_coverage >= 0.75 && !f.family.is_empty())?;
        Some((font, lanes::scale(line, b) / body.height.max(0.1), alignment(b, lane, body.height)?))
    }

    /// Whether the line looks like one of the titles.
    pub(super) fn matches(&self, line: &Line, b: &BBox, lane: &Lane, body: &Body) -> bool {
        let Some((font, ratio, (is_centered, offset))) = Self::read(line, b, lane, body) else { return false };
        self.0.iter().any(|style| {
            style.family == font.family
                && style.flags == font.flags
                && (ratio - style.ratio).abs() <= 0.1 * style.ratio
                && !weights_differ(style.weight, line.weight)
                && is_centered == style.is_centered
                && (offset - style.offset).abs() <= 0.15
        })
    }

    /// Whether the line looks like one of the titles but has another size.
    pub(super) fn conflicts(&self, line: &Line, b: &BBox, lane: &Lane, body: &Body) -> bool {
        let Some((font, ratio, (is_centered, offset))) = Self::read(line, b, lane, body) else { return false };
        self.0.iter().any(|style| {
            is_same_family(&style.family, &font.family)
                && style.flags == font.flags
                && is_centered == style.is_centered
                && (style.offset - offset).abs() <= 0.15
                && !weights_differ(style.weight, line.weight)
                && (ratio - style.ratio).abs() > 0.15 * style.ratio
        })
    }
}
