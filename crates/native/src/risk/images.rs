//! Text and tables that an image took in: the port of `layout_image_risk.py`.

use std::collections::{BTreeSet, HashMap};

use blocks::block::{Block, Kind};
use pyext::re;

use super::overlaps::is_child;
use super::vectors::Object;
use super::{Proof, bbox, is_upright, letters, lines, scaled, squeeze, text};
use crate::geom::{self, BBox};

/// The lines of an image's text that are records of a table, and those that
/// are running text. Without white space.
fn projected(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut records, mut prose) = (BTreeSet::new(), BTreeSet::new());
    for line in pyext::split_lines(text) {
        let fields = re!(r"[ \t]{2,}|\t").split(pyext::strip(line));
        let key = squeeze(line);
        if let [first, .., last] = fields[..] {
            if letters(first) > 0 && last.chars().any(pyext::is_digit) {
                records.insert(key);
            }
        } else if letters(&key) >= 16 {
            prose.insert(key);
        }
    }
    (records, prose)
}

/// Rules of the same width above each other in a part of an image.
struct RuleBand {
    left: f64,
    right: f64,
    levels: Vec<f64>,
}

fn rule_bands(image: &BBox, rules: &[BBox]) -> Vec<RuleBand> {
    let [left, top, right, bottom] = *image;
    let width = right - left;
    let tolerance = 0.005 * width;
    let mut groups: Vec<((i64, i64), Vec<(f64, f64, f64)>)> = Vec::new();
    for b in rules {
        let length = geom::width(b);
        if !(left - tolerance <= b[0] && b[0] < b[2] && b[2] <= right + tolerance && top <= b[1] && b[1] <= b[3])
            || b[3] > bottom
            || !(0.15 * width <= length && length <= 0.6 * width)
            || (b[0] - left).max(right - b[2]) < 0.25 * width
        {
            continue;
        }
        let key = (pyext::round0(b[0] / tolerance) as i64, pyext::round0(b[2] / tolerance) as i64);
        let row = (b[0], b[2], geom::center_y(b));
        match groups.iter_mut().find(|(known, _)| *known == key) {
            Some((_, rows)) => rows.push(row),
            None => groups.push((key, vec![row])),
        }
    }
    let band = |(_, rows): (_, Vec<(f64, f64, f64)>)| {
        let mut levels: Vec<f64> = rows.iter().map(|row| row.2).collect();
        levels.sort_by(|a, b| geom::order(*a, *b));
        levels.dedup();
        let (left, right) = (geom::smallest(rows.iter().map(|r| r.0))?, geom::largest(rows.iter().map(|r| r.1))?);
        (levels.len() >= 4).then_some(RuleBand { left, right, levels })
    };
    groups.into_iter().filter_map(band).collect()
}

fn compare(a: &BBox, b: &BBox) -> std::cmp::Ordering {
    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
}

/// Paragraphs of three lines or more without rules between them.
fn prose_regions(boxes: &[BBox], rules: &[BBox]) -> Vec<Vec<BBox>> {
    let mut boxes = boxes.to_vec();
    boxes.sort_by(compare);
    boxes.dedup();
    let mut columns: Vec<Vec<BBox>> = Vec::new();
    for b in boxes {
        match columns.last_mut() {
            Some(column) if b[0] - column[0][0] <= geom::height(&b) => column.push(b),
            _ => columns.push(vec![b]),
        }
    }
    let mut out = Vec::new();
    for mut column in columns {
        column.sort_by(|a, b| geom::order(a[1], b[1]));
        let goes_on = |last: &BBox, b: &BBox| {
            let (height, width) = (geom::height(last), geom::width(last));
            let is_rule =
                |r: &BBox| last[1] <= r[1] && r[1] <= b[1] && r[2].min(last[2]) - r[0].max(last[0]) >= 0.55 * width;
            let (own, step) = (geom::height(b), b[1] - last[1]);
            !rules.iter().any(is_rule)
                && 0.6 * height <= own
                && own <= 1.55 * height
                && 0.65 * height <= step
                && step <= 1.9 * height
        };
        out.extend(column.chunk_by(goes_on).filter(|run| run.len() >= 3).map(<[BBox]>::to_vec));
    }
    out
}

/// Tables whose rows stand on rules.
fn table_regions(rows: &[(BBox, String)], bands: &[RuleBand]) -> Vec<BBox> {
    let mut out = Vec::new();
    for RuleBand { left, right, levels } in bands {
        let mut mapped: HashMap<usize, &(BBox, String)> = HashMap::new();
        for row in rows {
            let b = &row.0;
            let middle = geom::center_y(b);
            let i = levels.partition_point(|level| *level < middle);
            if left - 2.0 <= b[0]
                && b[2] <= right + 2.0
                && geom::width(b) >= 0.45 * (right - left)
                && levels.get(i).is_some_and(|level| level - middle <= 1.8 * geom::height(b))
            {
                mapped.insert(i, row);
            }
        }
        let mut order: Vec<_> = mapped.into_iter().collect();
        order.sort_by_key(|(i, _)| *i);
        let rows: Vec<_> = order.into_iter().map(|(_, row)| row).collect();
        for run in rows.chunk_by(|a, b| b.0[1] - a.0[3] <= 2.5 * geom::height(&b.0)) {
            if run.iter().map(|(_, key)| key).collect::<BTreeSet<_>>().len() >= 4 {
                out.push([*left, run[0].0[1], *right, run[run.len() - 1].0[3]]);
            }
        }
    }
    out
}

/// Whether there is running text beside a table, or in two columns above or below.
fn has_prose_apart(runs: &[Vec<BBox>], table: &BBox, gutter: f64) -> bool {
    let [left, top, right, bottom] = *table;
    let mut separate: Vec<(BBox, f64)> = Vec::new();
    for run in runs {
        let Some(region) = geom::hull(run) else { continue };
        if region[2] <= left - gutter || region[0] >= right + gutter {
            let is_beside = |b: &&BBox| (top..=bottom).contains(&geom::center_y(b));
            if run.iter().filter(is_beside).count() >= 3 {
                return true;
            }
        }
        if run.len() >= 4 && (region[3] < top || region[1] > bottom) {
            let height = geom::height(&run[0]);
            for (old, other) in &separate {
                let gap = height.max(*other);
                let overlap = old[3].min(region[3]) - old[1].max(region[1]);
                if (region[2] <= old[0] - gap || region[0] >= old[2] + gap)
                    && overlap >= 0.55 * geom::height(old).min(geom::height(&region))
                {
                    return true;
                }
            }
            separate.push((region, height));
        }
    }
    false
}

/// Whether a large image holds a table with rules and text apart from it.
pub fn holds_table_and_prose(objects: &[Object], proof: &Proof, rules: &[BBox]) -> bool {
    if rules.len() < 4 {
        return false;
    }
    let mut visible: Option<Vec<(BBox, String)>> = None;
    for object in objects {
        let b = &object.bbox;
        if object.kind != Kind::Image
            || !is_upright(object.block)
            || geom::width(b) < 0.5
            || geom::height(b) < 0.22
            || !object.text.contains('\n')
        {
            continue;
        }
        let (records, prose) = projected(&object.text);
        if records.len() < 4 || prose.len() < 3 {
            continue;
        }
        let image = scaled(b, proof.size);
        let bands = rule_bands(&image, rules);
        if bands.is_empty() {
            continue;
        }
        let visible = visible.get_or_insert_with(|| {
            let is_owner = |o: &&Object| {
                matches!(
                    o.kind,
                    Kind::Text
                        | Kind::ParagraphTitle
                        | Kind::DocTitle
                        | Kind::Table
                        | Kind::Code
                        | Kind::Algorithm
                        | Kind::Caption
                        | Kind::Header
                        | Kind::Footer
                )
            };
            let owners: Vec<BBox> = objects.iter().filter(is_owner).map(|o| scaled(&o.bbox, proof.size)).collect();
            let own = proof.lines().iter().filter(|line| line.rotation == 0.0);
            own.filter_map(|line| Some((geom::coerce(line.bbox)?, line)))
                .filter(|(b, _)| !owners.iter().any(|o| geom::share_in(b, o) >= 0.8))
                .map(|(b, line)| (b, squeeze(&line.text())))
                .collect()
        });
        let inside = |keys: &BTreeSet<String>| -> Vec<(BBox, String)> {
            visible.iter().filter(|(b, key)| geom::share_in(b, &image) >= 0.95 && keys.contains(key)).cloned().collect()
        };
        let paragraphs: Vec<BBox> = inside(&prose).into_iter().map(|(b, _)| b).collect();
        let runs = prose_regions(&paragraphs, rules);
        let gutter = 0.04 * geom::width(&image);
        if table_regions(&inside(&records), &bands).iter().any(|table| has_prose_apart(&runs, table, gutter)) {
            return true;
        }
    }
    false
}

/// Whether an image is large enough to hide text.
pub fn may_hold_prose(block: &Block) -> bool {
    let Some(b) = bbox(block).filter(|_| block.kind == Kind::Image && is_upright(block)) else { return false };
    let (width, height) = (geom::width(&b), geom::height(&b));
    let is_backdrop = block.hints.structure.as_ref().is_some_and(|s| s.is_backdrop);
    width * height >= 0.1 && width.min(height) < 0.9 && !is_backdrop
}

type Row = (BBox, String);

fn prose_runs(mut rows: Vec<Row>) -> Vec<Vec<Row>> {
    rows.sort_by(|a, b| compare(&a.0, &b.0).then_with(|| a.1.cmp(&b.1)));
    let mut columns: Vec<Vec<Row>> = Vec::new();
    for row in rows {
        match columns.last_mut() {
            Some(column) if row.0[0] - column[0].0[0] <= 1.2 * geom::height(&row.0) => column.push(row),
            _ => columns.push(vec![row]),
        }
    }
    let goes_on = |(last, _): &Row, (b, _): &Row| {
        let em = geom::height(last);
        let (step, height) = (b[1] - last[1], geom::height(b));
        0.55 * em <= step && step <= 2.2 * em && 0.65 * em <= height && height <= 1.6 * em
    };
    let mut out = Vec::new();
    for mut column in columns {
        column.sort_by(|a, b| geom::order(a.0[1], b.0[1]));
        out.extend(column.chunk_by(goes_on).map(<[Row]>::to_vec));
    }
    out
}

/// A block of text and its box in points.
type Owner<'a> = (&'a Block, BBox);

/// Whether the edge of an image cuts a paragraph off before its last line.
fn cuts_sentence(image: &Block, place: &BBox, region: &BBox, owners: &[Owner], proof: &Proof, own: &str) -> bool {
    if super::is_blank(own) {
        return false;
    }
    let ending = |(block, _): &Owner| {
        let last = geom::coerce(*lines(block).last()?)?;
        let share = geom::share_in(&last, place);
        if block.kind != Kind::Text || is_child(block, image, place) || !(0.12..0.95).contains(&share) {
            return None;
        }
        let all = text(block);
        let text = pyext::strip(&all);
        let goes_on = pyext::len(text) >= 16 && text.chars().next_back().is_some_and(pyext::is_alpha);
        goes_on.then(|| scaled(&last, proof.size))
    };
    let endings: Vec<BBox> = owners.iter().filter_map(ending).collect();
    if endings.is_empty() {
        return false;
    }
    let projected: BTreeSet<String> = pyext::split_lines(own).into_iter().map(squeeze).collect();
    proof.lines().iter().filter(|line| line.rotation == 0.0).any(|line| {
        let Some(b) = geom::coerce(line.bbox).filter(|b| geom::share_in(b, region) >= 0.93) else { return false };
        let follows = |end: &BBox| {
            let em = geom::height(end);
            let (gap, height) = (b[1] - end[3], geom::height(&b));
            -0.2 * em <= gap
                && gap <= 0.7 * em
                && (end[0] - b[0]).abs() <= 1.6 * em
                && 0.65 * em <= height
                && height <= 1.55 * em
        };
        let all = line.text();
        let value = pyext::strip(&all);
        endings.iter().any(follows)
            && pyext::len(value) >= 10
            && value.chars().next().is_some_and(pyext::is_lower)
            && pyext::split_ws(value).count() >= 2
            && projected.contains(&squeeze(value))
            && !owners.iter().any(|(_, owner)| geom::share_in(&b, owner) >= 0.7)
    })
}

fn cjk(text: &str) -> usize {
    text.chars().filter(|c| ('\u{3400}'..='\u{9fff}').contains(c)).count()
}

/// The points for text that is only in images.
pub fn absorbed_prose(blocks: &[Block], proof: &Proof) -> i32 {
    let size = proof.size;
    let is_owner = |b: &&Block| {
        matches!(
            b.kind,
            Kind::Text
                | Kind::ParagraphTitle
                | Kind::DocTitle
                | Kind::Table
                | Kind::Caption
                | Kind::Code
                | Kind::Algorithm
                | Kind::Header
                | Kind::Footer
                | Kind::Footnote
                | Kind::PageFootnote
                | Kind::List
        )
    };
    let owners: Vec<Owner> = blocks.iter().filter(is_owner).filter_map(|b| Some((b, scaled(&b.bbox?, size)))).collect();
    let mut best = 0;
    for image in blocks.iter().filter(|b| may_hold_prose(b)) {
        let Some(place) = image.bbox else { continue };
        let region = scaled(&place, size);
        let is_body = |b: &Block| matches!(b.kind, Kind::ParagraphTitle | Kind::Text) && !is_child(b, image, &place);
        let overlaps: Vec<(&Owner, f64)> =
            owners.iter().filter(|(b, _)| is_body(b)).map(|o| (o, geom::share_in(&o.1, &region))).collect();
        let covered: Vec<&Block> = overlaps.iter().filter(|(_, share)| *share >= 0.45).map(|(o, _)| o.0).collect();
        if geom::area(&place) >= 0.12 && covered.len() >= 3 {
            let prose: String = covered.iter().map(|b| text(b)).collect();
            if pyext::len(pyext::strip(&prose)) >= 200 || cjk(&prose) >= 80 {
                best = 30;
            }
        }
        let own = text(image);
        if cuts_sentence(image, &place, &region, &owners, proof, &own) {
            return 35;
        }
        let has_text = !super::is_blank(&own);
        let is_caption = |(b, caption): &Owner| {
            let gap = caption[1] - region[3];
            b.kind == Kind::Caption
                && (is_child(b, image, &place)
                    || (0.0 <= gap
                        && gap <= 1.6 * geom::height(caption)
                        && region[0] - 1.0 <= caption[0]
                        && caption[0] < caption[2]
                        && caption[2] <= region[2] + 1.0))
        };
        if (has_text
            && !overlaps.iter().any(|(_, share)| 0.05 < *share && *share < 0.95)
            && owners.iter().any(is_caption))
            || projected(&own).0.len() >= 4
            || (!has_text
                && overlaps.iter().any(|(_, share)| *share >= 0.95)
                && !overlaps.iter().any(|(_, share)| (0.05..0.95).contains(share)))
        {
            continue;
        }
        let projected: BTreeSet<String> = pyext::split_lines(&own).into_iter().map(squeeze).collect();
        let mut rows = Vec::new();
        for line in proof.lines().iter().filter(|line| line.rotation == 0.0) {
            let Some(b) = geom::coerce(line.bbox).filter(|b| geom::width(b) >= 0.3 * size[0]) else { continue };
            let share = geom::share_in(&b, &region);
            if share < 0.5 || owners.iter().any(|(_, owner)| geom::share_in(&b, owner) >= 0.7) {
                continue;
            }
            let all = line.text();
            let text = pyext::strip(&all);
            if share < 0.9 && !projected.contains(&squeeze(text)) {
                continue;
            }
            if cjk(text) >= 14 || (letters(text) >= 20 && re!(r"[^\W\d_]+").count(text) >= 4) {
                rows.push((b, text.to_string()));
            }
        }
        for run in prose_runs(rows).iter().filter(|run| run.len() >= 2) {
            let ink: String = run.iter().map(|(_, text)| &**text).collect();
            if run.len() >= 3 && (pyext::len(&squeeze(&ink)) >= 110 || cjk(&ink) >= 50) {
                return 35;
            }
            let (first, last) = (&run[0].0, &run[run.len() - 1].0);
            let is_cut = |((_, b), share): &(&Owner, f64)| {
                0.05 < *share
                    && *share < 0.95
                    && (b[3] - first[1]).abs().min((last[3] - b[1]).abs()) <= 2.0 * geom::height(first)
                    && (b[0] - first[0]).abs() <= 0.04 * size[0]
            };
            if overlaps.iter().any(is_cut) {
                return 35;
            }
        }
    }
    best
}
