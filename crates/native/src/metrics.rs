//! Finds fonts whose character boxes are wrong in a document and works out
//! better ones: DocVortex's `char_geometry`.
//!
//! PDFium's boxes come from the font's own numbers, which may be far too wide
//! or high. The ink and the origins of the characters are reliable, so the
//! boxes are judged by them, over all pages together.

use std::collections::{BTreeMap, HashMap, HashSet};

use docvortex_core::geometry::source_rows;
use docvortex_core::geometry_lines::{World, summarize};
use docvortex_core::geometry_risk::Risk;
use docvortex_core::geometry_runs::Sample as CoreSample;
use docvortex_core::geometry_style::Document;
use docvortex_core::spatial::line_neighbors;
use docvortex_core::statistics::ordered_clusters;
use pyext::re;

use crate::geom::{self, BBox, Size, median, quantile};
use crate::model::Line;

/// The lines of a page, as this module needs them.
pub struct PageLines<'a> {
    pub size: Size,
    pub lines: Vec<&'a Line>,
}

/// A page and the source number of a line in it.
type LineKey = (usize, i64);

/// Characters alike enough to share metrics.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct RunKey {
    family: String,
    /// The size in quarters of a point.
    quarters: i64,
    flags: i32,
    weight: i32,
    angle: i32,
    script: &'static str,
}

impl RunKey {
    fn size(&self) -> f64 {
        self.quarters as f64 / 4.0
    }

    fn style(&self) -> (&str, i64, i32, i32, i32) {
        (&self.family, self.quarters, self.flags, self.weight, self.angle)
    }
}

#[derive(Clone, Copy, Debug)]
struct CharRepair {
    bbox: BBox,
    advance: Option<f64>,
    is_y_bad: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Healthy,
    X,
    Y,
    Both,
}

#[derive(Clone, Debug)]
struct LineRepair {
    source: BBox,
    bbox: BBox,
    ink: Option<BBox>,
    baseline: Option<f64>,
    em: f64,
    state: State,
}

/// What to change in the lines and characters of a document.
#[derive(Default, Debug)]
pub struct Plan {
    chars: HashMap<(usize, usize), CharRepair>,
    lines: HashMap<LineKey, LineRepair>,
    scales: HashMap<LineKey, f64>,
    /// Lines mended by the metrics of others in the same font.
    local: HashSet<LineKey>,
    inks: HashMap<LineKey, BBox>,
    baselines: HashMap<LineKey, f64>,
    inflated: HashSet<RunKey>,
}

/// A character with ink, in the page and turned upright.
struct Sample {
    page: usize,
    /// Its line's place in the page.
    line: usize,
    position: usize,
    index: usize,
    source: BBox,
    tight: BBox,
    local_source: BBox,
    local_tight: BBox,
    local_origin: [f64; 2],
    run: usize,
    size: f64,
    is_anchor: bool,
}

impl Sample {
    fn tight_height(&self) -> f64 {
        geom::height(&self.local_tight)
    }

    fn tight_width(&self) -> f64 {
        geom::width(&self.local_tight)
    }
}

#[derive(Default)]
struct RunStats {
    pairs: usize,
    median_advance: Option<f64>,
    left_bearing: f64,
    is_strong: bool,
    is_sibling: bool,
}

impl RunStats {
    fn is_bad(&self) -> bool {
        self.is_strong || self.is_sibling
    }
}

fn is_anchor(text: &str) -> bool {
    let first = text.chars().next().map_or("Cn", pyext::category);
    !text.is_empty()
        && !text.chars().all(pyext::is_space)
        && text.chars().all(pyext::is_printable)
        && first.starts_with(['L', 'N'])
}

fn script(text: &str) -> &'static str {
    if pyext::all(text, |c| c.is_ascii_alphabetic()) {
        return "latin";
    }
    if pyext::all(text, pyext::is_digit) {
        return "digit";
    }
    let first = text.chars().next().unwrap_or('\0');
    match first {
        '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{3040}'..='\u{30ff}' | '\u{ac00}'..='\u{d7af}' => "cjk",
        _ if pyext::category(first).starts_with('L') => "letter",
        _ if pyext::category(first).starts_with('N') => "number",
        _ => "other",
    }
}

fn run_key(c: &crate::model::Char, angle: i32) -> RunKey {
    let family = c.font.signature.as_ref().map(|s| s.family.clone()).filter(|f| !f.is_empty());
    RunKey {
        family: family.unwrap_or_else(|| "<unknown>".into()),
        quarters: pyext::round0(c.font.size * 4.0) as i64,
        flags: c.font.flags,
        weight: pyext::round0(f64::from(c.font.weight) / 100.0) as i32 * 100,
        angle,
        script: script(&c.text),
    }
}

/// Numbers for runs, in the order they are met.
#[derive(Default)]
struct RunNumbers {
    keys: Vec<RunKey>,
    numbers: HashMap<RunKey, usize>,
}

impl RunNumbers {
    fn number(&mut self, key: RunKey) -> usize {
        let next = self.keys.len();
        *self.numbers.entry(key).or_insert_with_key(|key| {
            self.keys.push(key.clone());
            next
        })
    }
}

fn is_plain(line: &Line) -> bool {
    line.is_upright() && !line.only_formula && !line.has_restored_scripts && !line.is_compact_formula
}

/// A character's boxes in the page and turned upright, if it has them all.
type Prepared = docvortex_core::geometry::PreparedRow;

/// The characters of a line that have ink, with their places in it.
fn prepared(line: &Line, size: Size, only_anchors: bool) -> Vec<(usize, Prepared)> {
    let wanted = |c: &crate::model::Char| {
        if only_anchors { is_anchor(&c.text) } else { !c.text.is_empty() && c.is_visible() }
    };
    let places: Vec<usize> = (0..line.chars.len()).filter(|i| wanted(&line.chars[*i])).collect();
    let row = |i: &usize| {
        let c = &line.chars[*i];
        (Some(c.bbox), c.loose, c.tight, c.origin, c.rotation)
    };
    let rows = source_rows(places.iter().map(row).collect(), size, line.angle);
    places.into_iter().zip(rows).filter_map(|(i, row)| Some((i, row?))).collect()
}

/// Whether boxes of the document are wrong in place, and in size.
fn assess(pages: &[PageLines]) -> (bool, bool) {
    let mut risk = Risk::default();
    let mut runs = RunNumbers::default();
    for (page, PageLines { size, lines }) in pages.iter().enumerate() {
        for line in lines {
            let entry = |(i, row): (usize, Prepared)| {
                let c = &line.chars[i];
                (runs.number(run_key(c, line.angle)), row.3, row.4, row.5, c.font.size)
            };
            let entries = prepared(line, *size, true).into_iter().map(entry).collect();
            if risk.add_line(page, line.source, line.height, !is_plain(line), entries) == Some(true) {
                return (true, false);
            }
        }
    }
    risk.finish()
}

/// The characters of the lines of a document, in reading order.
#[derive(Default)]
struct Samples {
    all: Vec<Sample>,
    by_line: Vec<(LineKey, Vec<usize>)>,
    line_numbers: HashMap<LineKey, usize>,
    keys: Vec<RunKey>,
    runs: Vec<RunStats>,
}

impl Samples {
    fn of_line(&self, key: LineKey) -> Vec<&Sample> {
        let ids = self.line_numbers.get(&key).map_or(&[][..], |n| &self.by_line[*n].1);
        self.of(ids)
    }

    fn of(&self, ids: &[usize]) -> Vec<&Sample> {
        ids.iter().map(|i| &self.all[*i]).collect()
    }
}

/// Works out the plan for a document, from the lines of all its pages.
pub fn plan(pages: &[PageLines]) -> Plan {
    let mut plan = Plan::default();
    let has_geometry = |line: &Line| line.chars.iter().any(|c| c.tight.is_some() && c.origin.is_some());
    if !pages.iter().any(|p| p.lines.iter().any(|l| has_geometry(l))) {
        return plan;
    }
    let (is_layout, is_style) = assess(pages);
    if !is_layout && !is_style {
        return plan;
    }
    let mut runs = RunNumbers::default();
    let mut document = Document::default();
    let mut samples = Samples::default();
    let mut legacy = Vec::new();
    for (page, PageLines { size, lines }) in pages.iter().enumerate() {
        for (at, line) in lines.iter().enumerate() {
            let mut records = Vec::new();
            for (position, (source, tight, _, local_source, local_tight, local_origin)) in prepared(line, *size, false)
            {
                let c = &line.chars[position];
                let run = runs.number(run_key(c, line.angle));
                let anchor = is_anchor(&c.text);
                records.push(CoreSample {
                    run,
                    position: position as i64,
                    source: local_source,
                    tight: local_tight,
                    origin: local_origin,
                    size: c.font.size,
                    anchor,
                });
                if is_layout {
                    legacy.push((Some(c.bbox), *size, line.angle));
                    samples.all.push(Sample {
                        page,
                        line: at,
                        position,
                        index: c.index,
                        source,
                        tight,
                        local_source,
                        local_tight,
                        local_origin,
                        run,
                        size: c.font.size,
                        is_anchor: anchor,
                    });
                }
            }
            document.append(page as i64, line.source, line.height, records);
        }
    }
    samples.keys = runs.keys;
    let mut family_numbers = HashMap::new();
    let families: Vec<usize> = (samples.keys.iter())
        .map(|key| {
            let next = family_numbers.len();
            *family_numbers.entry(key.family.clone()).or_insert(next)
        })
        .collect();
    let line_key = |key: (i64, i64)| (key.0 as usize, key.1);
    if !is_layout {
        if let Some((inflated, scales, _)) = document.finish(families) {
            plan.inflated = inflated.into_iter().map(|i| samples.keys[i].clone()).collect();
            plan.scales = scales.into_iter().map(|(key, v)| (line_key(key), v)).collect();
        }
        return plan;
    }
    let Some(core) = document.prepare(&families, Some(legacy)) else { return plan };
    let world: Vec<World> = (samples.all.iter())
        .map(|s| {
            let line = &pages[s.page].lines[s.line];
            let canonical = !line.only_formula && !line.is_compact_formula;
            let y_eligible = canonical && line.is_upright() && !line.has_restored_scripts;
            World { tight: s.tight, canonical, y_eligible }
        })
        .collect();
    let Some((inks, baselines, is_y_risky)) = summarize(&core, &world, true) else { return plan };
    plan.inks = inks.into_iter().map(|(key, b)| (line_key(key), b)).collect();
    plan.baselines = baselines.into_iter().map(|(key, v)| (line_key(key), v)).collect();
    plan.inflated = core.style.inflated.iter().map(|i| samples.keys[*i].clone()).collect();
    plan.scales = core.style.scales.iter().map(|(i, v)| (line_key(core.line_keys[*i]), *v)).collect();
    for (sample, restored) in samples.all.iter_mut().zip(&core.restored) {
        sample.source = restored.unwrap_or(sample.source);
    }
    for (sample, done) in samples.all.iter_mut().zip(core.samples) {
        sample.local_source = done.source;
        sample.is_anchor = done.anchor;
    }
    samples.by_line = core.line_keys.iter().map(|key| line_key(*key)).zip(core.lines).collect();
    samples.line_numbers = samples.by_line.iter().enumerate().map(|(i, (key, _))| (*key, i)).collect();
    let stats = |r: docvortex_core::geometry_runs::Run| RunStats {
        pairs: r.ratios.len(),
        median_advance: r.median_advance,
        left_bearing: r.median_bearing,
        is_strong: r.strong,
        is_sibling: r.sibling,
    };
    samples.runs = core.runs.into_iter().map(stats).collect();

    if samples.runs.iter().any(RunStats::is_bad) {
        repair_widths(&mut plan, &samples, pages);
        widen_lines(&mut plan, &samples, pages);
    }
    if is_y_risky {
        let mut analyses = analyze_lines(pages, &samples);
        let confirmed = mark_too_high(&mut analyses);
        trim_heights(&mut plan, &samples, &analyses, &confirmed, pages);
        repair_by_neighbours(&mut plan, &samples, pages);
    }
    plan
}

fn share_baseline(a: &Sample, b: &Sample) -> bool {
    let height = a.tight_height().max(b.tight_height());
    (a.local_origin[1] - b.local_origin[1]).abs() <= (0.25 * height).max(0.5)
}

/// The next character of the line on the same baseline that `alike` accepts.
fn following<'a>(from: &Sample, line: &[&'a Sample], alike: impl Fn(&Sample) -> bool) -> Option<&'a Sample> {
    let is_next = |c: &&&Sample| {
        c.position > from.position
            && alike(c)
            && share_baseline(from, c)
            && c.local_origin[0] - from.local_origin[0] > 0.1
    };
    line.iter().find(is_next).copied()
}

/// A box from the origin of a character to that of the next.
fn repaired_width(
    sample: &Sample,
    donor: &RunStats,
    next: Option<&Sample>,
    size: Size,
    angle: i32,
    left_bearing: f64,
    use_donor: bool,
) -> Option<CharRepair> {
    let own = next.filter(|_| !use_donor).map(|n| n.local_origin[0] - sample.local_origin[0]);
    let advance = own.or(donor.median_advance).filter(|v| *v > 0.0)?;
    let left = sample.local_tight[0].min(sample.local_origin[0] + left_bearing);
    let mut right = sample.local_tight[2].max(sample.local_origin[0] + advance);
    if let Some(next) = next {
        right = right.min(sample.local_tight[2].max(next.local_origin[0]));
    }
    if right <= left {
        return None;
    }
    let bbox = geom::turned(&[left, sample.local_source[1], right, sample.local_source[3]], size, angle);
    Some(CharRepair { bbox: geom::clip(bbox, size)?, advance: Some(advance), is_y_bad: false })
}

fn repair_widths(plan: &mut Plan, samples: &Samples, pages: &[PageLines]) {
    let style = |s: &Sample| samples.keys[s.run].style();
    let mut candidates: Vec<usize> = (0..samples.runs.len())
        .filter(|i| samples.runs[*i].is_bad() && samples.runs[*i].median_advance.is_some_and(|v| v > 0.0))
        .collect();
    candidates.sort_by(|a, b| {
        let key = |i: usize| (!samples.runs[i].is_strong, std::cmp::Reverse(samples.runs[i].pairs), &samples.keys[i]);
        key(*a).cmp(&key(*b))
    });
    let mut donors = HashMap::new();
    for i in candidates {
        donors.entry(samples.keys[i].style()).or_insert(&samples.runs[i]);
    }
    for ((page, _), ids) in &samples.by_line {
        let line = samples.of(ids);
        let size = pages[*page].size;
        let angle = |s: &Sample| pages[s.page].lines[s.line].angle;
        for sample in &line {
            let run = &samples.runs[sample.run];
            if !run.is_bad() {
                continue;
            }
            let next = following(sample, &line, |c| c.run == sample.run);
            if let Some(repair) = repaired_width(sample, run, next, size, angle(sample), run.left_bearing, false) {
                plan.chars.insert((*page, sample.index), repair);
            }
        }
        for sample in &line {
            let run = &samples.runs[sample.run];
            let Some(donor) = donors.get(&style(sample)) else { continue };
            let is_beside_repaired = |plan: &Plan| {
                line.iter().any(|c| {
                    c.position.abs_diff(sample.position) == 1
                        && style(c) == style(sample)
                        && share_baseline(sample, c)
                        && plan.chars.contains_key(&(*page, c.index))
                })
            };
            if plan.chars.contains_key(&(*page, sample.index))
                || run.pairs >= 10
                || !is_beside_repaired(plan)
                || !overhangs(sample, &line, donor, geom::upright_size(size, angle(sample))[0])
            {
                continue;
            }
            let next = following(sample, &line, |c| style(c) == style(sample));
            let bearing = sample.local_tight[0] - sample.local_origin[0];
            if let Some(repair) = repaired_width(sample, donor, next, size, angle(sample), bearing, true) {
                plan.chars.insert((*page, sample.index), repair);
            }
        }
    }
}

/// Whether a rare character's box is so wide that it hides a gap or the end
/// of the line.
fn overhangs(sample: &Sample, line: &[&Sample], donor: &RunStats, page_width: f64) -> bool {
    let Some(advance) = donor.median_advance.filter(|v| *v > 0.0) else { return false };
    let width = advance.max(sample.tight_width().max(0.1));
    let right = sample.local_tight[2].max(sample.local_origin[0] + advance);
    let overhang = sample.local_source[2] - right;
    if geom::width(&sample.local_source) <= 1.35 * width || overhang < (2.0 * width).max(0.01 * page_width) {
        return false;
    }
    let mut peers: Vec<&&Sample> =
        line.iter().filter(|c| c.position != sample.position && share_baseline(sample, c)).collect();
    peers.sort_by_key(|c| c.position);
    let everyone = || peers.iter().map(|c| **c).chain([sample]);
    let Some(next) = peers.iter().find(|c| c.position > sample.position) else {
        let edge = geom::largest(everyone().map(|c| c.local_source[2])).unwrap_or(0.0);
        return (sample.local_source[2] - edge).abs() <= 0.25;
    };
    let typical = median(everyone().map(|c| c.tight_width().max(0.1)));
    let hard_gap = (3.0 * typical).max(15.0).max(0.02 * page_width);
    next.local_tight[0] - right >= hard_gap && sample.local_source[2] >= next.local_origin[0]
}

fn hull_of<'a>(samples: &[&'a Sample], bbox: impl Fn(&'a Sample) -> &'a BBox) -> BBox {
    geom::hull(samples.iter().map(|s| bbox(s))).unwrap_or_default()
}

fn widen_lines(plan: &mut Plan, samples: &Samples, pages: &[PageLines]) {
    for (page, PageLines { size, lines }) in pages.iter().enumerate() {
        for line in lines {
            let key = (page, line.source);
            let members = samples.of_line(key);
            if !members.iter().any(|s| plan.chars.contains_key(&(page, s.index))) {
                continue;
            }
            let own = geom::upright(&line.bbox, *size, line.angle);
            let source = hull_of(&members, |s| &s.local_source);
            if (source[0] - own[0]).abs() > 0.25 || (source[2] - own[2]).abs() > 0.25 {
                continue;
            }
            let bbox = |s: &&Sample| plan.chars.get(&(page, s.index)).map_or(s.source, |r| r.bbox);
            let boxes: Vec<BBox> = members.iter().map(|s| geom::upright(&bbox(s), *size, line.angle)).collect();
            let Some(all) = geom::hull(&boxes) else { continue };
            let bbox = geom::turned(&[all[0], own[1], all[2], own[3]], *size, line.angle);
            let Some(bbox) = geom::clip(bbox, *size) else { continue };
            let ink = Some(hull_of(&members, |s| &s.tight));
            let repair = LineRepair { source: line.bbox, bbox, ink, baseline: None, em: line.height, state: State::X };
            plan.lines.insert(key, repair);
        }
    }
}

/// Characters by baseline.
fn baselines<'a>(samples: &[&'a Sample]) -> Vec<Vec<&'a Sample>> {
    let tolerance = (0.25 * quantile(samples.iter().map(|s| s.tight_height()), 0.75)).max(0.5);
    let places = samples.iter().map(|s| s.local_origin[1]).collect();
    let groups = ordered_clusters(places, tolerance, 0.0, false).unwrap_or_default();
    groups.into_iter().map(|g| g.into_iter().map(|i| samples[i]).collect()).collect()
}

/// The first item with the greatest key.
fn first_max<T>(items: impl IntoIterator<Item = T>, key: impl Fn(&T) -> (f64, usize)) -> Option<T> {
    let better = |new: (f64, usize), old: (f64, usize)| new.0 > old.0 || (new.0 == old.0 && new.1 > old.1);
    let mut best: Option<(T, (f64, usize))> = None;
    for item in items {
        let value = key(&item);
        if best.as_ref().is_none_or(|b| better(value, b.1)) {
            best = Some((item, value));
        }
    }
    best.map(|b| b.0)
}

/// The most frequent run, the first of several.
fn main_run(samples: &[&Sample]) -> usize {
    let mut counts: Vec<(usize, usize)> = Vec::new();
    for s in samples {
        match counts.iter_mut().find(|c| c.0 == s.run) {
            Some(c) => c.1 += 1,
            None => counts.push((s.run, 1)),
        }
    }
    first_max(counts, |c| (0.0, c.1)).map_or(0, |c| c.0)
}

struct Analysis<'a> {
    key: LineKey,
    line: &'a Line,
    samples: Vec<&'a Sample>,
    dominant: Vec<&'a Sample>,
    baseline: f64,
    core: BBox,
    source: BBox,
    full_source: BBox,
    own: BBox,
    run: usize,
    is_reliable: bool,
    neighbours: Vec<usize>,
    is_too_high: bool,
}

fn analyze_lines<'a>(pages: &[PageLines<'a>], samples: &'a Samples) -> Vec<Analysis<'a>> {
    let mut analyses = Vec::new();
    for (page, PageLines { size, lines }) in pages.iter().enumerate() {
        for line in lines.iter().filter(|l| is_plain(l)) {
            let key = (page, line.source);
            let members = samples.of_line(key);
            let visible = line.chars.iter().filter(|c| c.is_visible()).count();
            let anchors: Vec<&Sample> = members.iter().copied().filter(|s| s.is_anchor).collect();
            if visible == 0 || anchors.len() < 4 {
                continue;
            }
            let width = |c: &Vec<&Sample>| pyext::pysum(c.iter().map(|s| s.tight_width()));
            let Some(dominant) = first_max(baselines(&anchors), |c| (width(c), c.len())) else { continue };
            let share = dominant.len() as f64 / anchors.len() as f64;
            let coverage = members.len() as f64 / visible as f64;
            analyses.push(Analysis {
                key,
                line,
                baseline: median(dominant.iter().map(|s| s.local_origin[1])),
                core: hull_of(&dominant, |s| &s.local_tight),
                source: hull_of(&anchors, |s| &s.local_source),
                full_source: hull_of(&members, |s| &s.local_source),
                own: geom::upright(&line.bbox, *size, line.angle),
                run: main_run(&dominant),
                is_reliable: coverage >= 0.8 && share >= 0.8,
                samples: members,
                dominant,
                neighbours: Vec::new(),
                is_too_high: false,
            });
        }
    }
    analyses
}

/// Finds lines whose boxes reach into their neighbours, and the runs in which
/// that is common.
fn mark_too_high(analyses: &mut [Analysis]) -> HashSet<usize> {
    let mut start = 0;
    while start < analyses.len() {
        let page = analyses[start].key.0;
        let end = start + analyses[start..].iter().take_while(|a| a.key.0 == page).count();
        let record = |(i, a): (usize, &Analysis)| (i, a.source, geom::height(&a.core), a.baseline);
        let records = analyses[start..end].iter().enumerate().map(record).collect();
        for (i, (above, below)) in line_neighbors(records).unwrap_or_default().into_iter().enumerate() {
            analyses[start + i].neighbours.extend([above, below].into_iter().flatten().map(|n| start + n));
        }
        start = end;
    }
    let mut counts: HashMap<usize, (usize, usize)> = HashMap::new();
    for i in 0..analyses.len() {
        let a = &analyses[i];
        if !a.is_reliable {
            continue;
        }
        let intrusion = |n: &usize| {
            let core = &analyses[*n].core;
            let height = geom::height(core);
            let common = (a.source[3].min(core[3]) - a.source[1].max(core[1])).max(0.0);
            if height > 0.0 { common / height } else { 0.0 }
        };
        let is_too_high = a.neighbours.iter().map(intrusion).fold(0.0, f64::max) >= 0.25;
        let count = counts.entry(a.run).or_default();
        count.0 += usize::from(is_too_high);
        count.1 += 1;
        analyses[i].is_too_high = is_too_high;
    }
    let is_confirmed = |(bad, all): (usize, usize)| bad >= 3 && bad as f64 / all as f64 >= 0.5;
    counts.into_iter().filter(|(_, c)| is_confirmed(*c)).map(|(run, _)| run).collect()
}

/// Above and below the baseline, by the characters with sensible boxes, when
/// a line mixes sensible and inflated ones.
fn offsets_of_lower_tier(samples: &[&Sample], em: f64) -> Option<(f64, f64)> {
    struct Item {
        ratio: f64,
        ascent: f64,
        descent: f64,
        tight: f64,
        size: f64,
    }
    impl Item {
        fn scale(&self) -> f64 {
            self.size.max(self.tight).max(0.1)
        }
    }
    if samples.len() < 4 || em <= 0.0 {
        return None;
    }
    let item = |s: &&Sample| {
        let ascent = (s.local_origin[1] - s.local_source[1]).max(0.0);
        let descent = (s.local_source[3] - s.local_origin[1]).max(0.0);
        let tight = s.tight_height();
        Item { ratio: (ascent + descent) / s.size.max(tight).max(0.1), ascent, descent, tight, size: s.size }
    };
    let mut items: Vec<Item> = samples.iter().map(item).collect();
    items.sort_by(|a, b| {
        let key = |i: &Item| [i.ratio, i.ascent, i.descent, i.tight, i.size];
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut tiers: Vec<Vec<Item>> = Vec::new();
    for item in items {
        match tiers.last_mut() {
            Some(tier) if item.ratio <= 1.35 * median(tier.iter().map(|i| i.ratio)) => tier.push(item),
            _ => tiers.push(vec![item]),
        }
    }
    let [.., lower, upper] = &tiers[..] else { return None };
    let least = ((0.15 * samples.len() as f64).ceil() as usize).max(2);
    if upper.len() < least || lower.len() < 2 {
        return None;
    }
    let height = median(upper.iter().map(|i| i.ascent + i.descent));
    let size = median(upper.iter().map(|i| i.size).filter(|v| *v > 0.0));
    if height <= 1.5 * size || height <= 1.8 * quantile(upper.iter().map(|i| i.tight), 0.75).max(0.1) {
        return None;
    }
    let ascent = median(lower.iter().map(|i| i.ascent / i.scale()));
    let descent = median(lower.iter().map(|i| i.descent / i.scale()));
    Some((ascent * em, descent * em))
}

fn trim_heights(
    plan: &mut Plan,
    samples: &Samples,
    analyses: &[Analysis],
    confirmed: &HashSet<usize>,
    pages: &[PageLines],
) {
    let above = |s: &&Sample| (s.local_origin[1] - s.local_source[1]).max(0.0);
    let below = |s: &&Sample| (s.local_source[3] - s.local_origin[1]).max(0.0);
    let mut healthy: HashMap<usize, (Vec<f64>, Vec<f64>)> = HashMap::new();
    for a in analyses.iter().filter(|a| confirmed.contains(&a.run) && !a.is_too_high) {
        let (ascents, descents) = healthy.entry(a.run).or_default();
        ascents.extend(a.dominant.iter().map(above));
        descents.extend(a.dominant.iter().map(below));
    }
    for a in analyses {
        let is_bad = confirmed.contains(&a.run) && (a.is_too_high || samples.runs[a.run].is_bad()) && a.is_reliable;
        let has_two_baselines = || {
            let anchors: Vec<&Sample> = a.samples.iter().copied().filter(|s| s.is_anchor).collect();
            let is_real = |c: &&Vec<&Sample>| c.len() >= 3 && c.len() as f64 / anchors.len() as f64 >= 0.2;
            baselines(&anchors).iter().filter(is_real).count() >= 2
        };
        let ink = Some(hull_of(&a.samples, |s| &s.tight));
        if let Some(repair) = plan.lines.get_mut(&a.key) {
            repair.baseline = Some(a.baseline);
        } else if is_bad || has_two_baselines() {
            let repair = LineRepair {
                source: a.line.source_bbox,
                bbox: a.line.bbox,
                ink,
                baseline: Some(a.baseline),
                em: a.line.height,
                state: State::Healthy,
            };
            plan.lines.insert(a.key, repair);
        }
        if !is_bad {
            continue;
        }
        let tight = hull_of(&a.samples, |s| &s.local_tight);
        let size = median(a.dominant.iter().map(|s| s.size).filter(|v| *v > 0.0));
        let em = size.max(quantile(a.dominant.iter().map(|s| s.tight_height()), 0.75)).max(0.1);
        let alike: Vec<&Sample> = a.dominant.iter().copied().filter(|s| s.run == a.run).collect();
        let (ascents, descents) = healthy.get(&a.run).map_or((&[][..], &[][..]), |h| (&h.0, &h.1));
        let usual = (median(ascents.iter().copied()), median(descents.iter().copied()));
        let (ascent, descent) = if let Some(offsets) = offsets_of_lower_tier(&alike, em) {
            offsets
        } else if ascents.len() >= 20 && usual.0 + usual.1 <= 1.5 * em {
            usual
        } else {
            let up = a.dominant.iter().map(|s| (s.local_origin[1] - s.local_tight[1]).max(0.0));
            let down = a.dominant.iter().map(|s| (s.local_tight[3] - s.local_origin[1]).max(0.0));
            let padding = (0.08 * em).max(0.5);
            (quantile(up, 0.9) + padding, quantile(down, 0.9) + padding)
        };
        let mut top = (a.baseline - ascent).min(tight[1]);
        let mut bottom = (a.baseline + descent).max(tight[3]);
        for n in a.neighbours.iter().map(|n| &analyses[*n]) {
            let middle = (a.baseline + n.baseline) / 2.0;
            if n.baseline < a.baseline {
                top = top.max(middle.min(tight[1]));
            } else {
                bottom = bottom.min(middle.max(tight[3]));
            }
        }
        // The line's box may come from other characters than these.
        let tolerance = (0.05 * geom::height(&a.own)).max(1.05);
        let keeps_own =
            (a.full_source[1] - a.own[1]).abs() > tolerance || (a.full_source[3] - a.own[3]).abs() > tolerance;
        if keeps_own {
            (top, bottom) = (a.own[1], a.own[3]);
        }
        let size = pages[a.key.0].size;
        let Some(repair) = plan.lines.get_mut(&a.key) else { continue };
        let current = geom::upright(&repair.bbox, size, a.line.angle);
        let bbox = geom::turned(&[current[0], top, current[2], bottom], size, a.line.angle);
        let Some(bbox) = geom::clip(bbox, size) else { continue };
        repair.bbox = bbox;
        repair.ink = ink;
        repair.em = if keeps_own { a.line.height } else { (bottom - top).max(0.1) };
        repair.state = if repair.state == State::X { State::Both } else { State::Y };
    }
}

/// Lines whose font claims a tiny size and a huge height get their metrics
/// from sound lines of the same family.
fn repair_by_neighbours(plan: &mut Plan, samples: &Samples, pages: &[PageLines]) {
    struct Entry<'a> {
        key: LineKey,
        members: Vec<&'a Sample>,
        height: f64,
        baseline: f64,
    }
    let family = |run: usize| {
        let style = re!(r"(?:semibold|demibold|regular|regu|bold|light|medium|italic|ital|oblique)+$");
        style.sub("", &samples.keys[run].family).into_owned()
    };
    let line_of = |s: &Sample| &pages[s.page].lines[s.line];
    let mut groups: Vec<((usize, String, i64, i32), Vec<Entry>)> = Vec::new();
    for (key, ids) in &samples.by_line {
        let anchors: Vec<&Sample> = samples.of(ids).into_iter().filter(|s| s.is_anchor).collect();
        if anchors.len() < 4 {
            continue;
        }
        let main = main_run(&anchors);
        let (name, main) = (family(main), &samples.keys[main]);
        let is_member = |s: &&Sample| {
            let own = &samples.keys[s.run];
            own.quarters == main.quarters && own.angle == main.angle && family(s.run) == name
        };
        let members: Vec<&Sample> = anchors.iter().copied().filter(is_member).collect();
        if (members.len() as f64) < 0.8 * anchors.len() as f64 {
            continue;
        }
        let height = quantile(members.iter().map(|s| s.tight_height()), 0.75);
        let baseline = median(members.iter().map(|s| s.local_origin[1]));
        let level = members.iter().filter(|s| (s.local_origin[1] - baseline).abs() <= 0.2 * height).count();
        if height <= 0.0 || (level as f64) < 0.85 * members.len() as f64 {
            continue;
        }
        let group = (key.0, name, main.quarters, main.angle);
        let entry = Entry { key: *key, members, height, baseline };
        match groups.iter_mut().find(|g| g.0 == group) {
            Some(g) => g.1.push(entry),
            None => groups.push((group, vec![entry])),
        }
    }
    for (_, group) in groups {
        let is_bad = |e: &&Entry| {
            line_of(e.members[0]).height >= 4.0 * e.height && median(e.members.iter().map(|s| s.size)) <= 0.3 * e.height
        };
        let bad: Vec<&Entry> = group.iter().filter(is_bad).collect();
        if bad.len() < 6 || (bad.len() as f64) < 0.6 * group.len() as f64 {
            continue;
        }
        let is_sound =
            |e: &&Entry| e.members.len() >= 12 && (1.2..=2.5).contains(&(line_of(e.members[0]).height / e.height));
        let donors: Vec<&Entry> = group.iter().filter(is_sound).collect();
        if donors.is_empty() {
            continue;
        }
        let ascent = median(donors.iter().map(|e| (e.baseline - e.members[0].local_source[1]) / e.height));
        let descent = median(donors.iter().map(|e| (e.members[0].local_source[3] - e.baseline) / e.height));
        if ascent <= 0.0 || descent < 0.0 || !(1.2..=2.5).contains(&(ascent + descent)) {
            continue;
        }
        for entry in bad {
            let all = samples.of_line(entry.key);
            let line = line_of(entry.members[0]);
            let size = pages[entry.key.0].size;
            let ink = hull_of(&all, |s| &s.tight);
            let local_ink = geom::upright(&ink, size, line.angle);
            let own = geom::upright(&line.bbox, size, line.angle);
            let top = local_ink[1].min(entry.baseline - ascent * entry.height);
            let bottom = local_ink[3].max(entry.baseline + descent * entry.height);
            let bbox = geom::turned(&[own[0], top, own[2], bottom], size, line.angle);
            let Some(bbox) = geom::clip(bbox, size) else { continue };
            let scale = entry.height * (ascent + descent);
            let was_wide = plan.lines.get(&entry.key).is_some_and(|r| matches!(r.state, State::X | State::Both));
            let repair = LineRepair {
                source: line.source_bbox,
                bbox,
                ink: Some(ink),
                baseline: Some(entry.baseline),
                em: scale,
                state: if was_wide { State::Both } else { State::Y },
            };
            plan.lines.insert(entry.key, repair);
            plan.scales.insert(entry.key, scale);
            plan.local.insert(entry.key);
            for s in all {
                if geom::height(&s.local_source) < 4.0 * entry.height {
                    continue;
                }
                let key = (entry.key.0, s.index);
                let old = plan.chars.get(&key).copied();
                let own = geom::upright(&old.map_or(s.source, |r| r.bbox), size, line.angle);
                let shift = s.local_origin[1] - entry.baseline;
                let bbox =
                    [own[0], (top + shift).min(s.local_tight[1]), own[2], (bottom + shift).max(s.local_tight[3])];
                let Some(bbox) = geom::clip(geom::turned(&bbox, size, line.angle), size) else { continue };
                let advance = old.and_then(|r| r.advance);
                plan.chars.insert(key, CharRepair { bbox, advance, is_y_bad: true });
            }
        }
    }
}

impl Plan {
    /// Whether some font's boxes are inflated throughout the document.
    pub fn is_style_anomalous(&self) -> bool {
        !self.inflated.is_empty()
    }

    /// The new boxes of a page's characters.
    pub fn char_boxes(&self, page: usize) -> HashMap<usize, BBox> {
        self.chars.iter().filter(|(key, _)| key.0 == page).map(|(key, r)| (key.1, r.bbox)).collect()
    }

    /// The new boxes of characters that were too high, if lines were mended
    /// by the metrics of others.
    pub fn calibrated_boxes(&self, page: usize) -> Option<BTreeMap<usize, BBox>> {
        let is_calibrated = |key: &(usize, usize), r: &CharRepair| key.0 == page && r.is_y_bad;
        let boxes = self.chars.iter().filter(|(key, r)| is_calibrated(key, r)).map(|(key, r)| (key.1, r.bbox));
        (!self.local.is_empty()).then(|| boxes.collect())
    }

    fn uses_inflated_font(&self, line: &Line) -> bool {
        let Some(font) = line.font.as_ref().filter(|_| line.em > 0.0) else { return false };
        let size = pyext::round0(line.em * 4.0) / 4.0;
        let family = if font.family.is_empty() { "<unknown>" } else { &font.family };
        self.inflated.iter().any(|run| {
            family == run.family
                && (size - run.size()).abs() <= 0.25
                && font.flags == run.flags
                && line.angle == run.angle
        })
    }

    /// Changes a line as planned; `trims` allows to make it lower.
    pub fn apply(&self, line: &mut Line, page: usize, trims: bool) {
        let key = (page, line.source);
        line.ink = self.inks.get(&key).copied().or(line.ink);
        line.baseline = self.baselines.get(&key).copied().or(line.baseline);
        let scale = self.scales.get(&key).copied();
        line.em = scale.unwrap_or(line.em);
        let is_local = self.local.contains(&key);
        line.is_scale_repaired = is_local || self.uses_inflated_font(line);
        let Some(repair) = self.lines.get(&key) else { return };
        let is_trim = matches!(repair.state, State::Y | State::Both);
        let trims = trims || is_local;
        let mut bbox = repair.bbox;
        if is_trim && !trims {
            if repair.state == State::Y {
                return;
            }
            bbox = [bbox[0], repair.source[1], bbox[2], repair.source[3]];
        }
        line.source_bbox = repair.source;
        line.ink = repair.ink;
        line.baseline = repair.baseline.or(line.baseline);
        line.bbox = bbox;
        line.em = scale.unwrap_or(repair.em);
        if trims && is_trim {
            line.height = repair.em;
        }
    }
}
