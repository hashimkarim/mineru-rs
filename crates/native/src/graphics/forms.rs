//! Figures that the file keeps as forms.

use std::collections::{BTreeMap, BTreeSet};

use pdfdoc::forms::FormInfo;

use super::{labels, usual_height};
use crate::block::Block;
use crate::captions;
use crate::forms;
use crate::geom::{self, BBox};
use crate::lanes;
use crate::model::Line;
use crate::source::Source;

/// The box of a line that lies in a form.
fn member_box(line: &Line, form: &BBox) -> Option<BBox> {
    if geom::share_in(&line.bbox, form) >= 0.9 {
        return Some(line.bbox);
    }
    let of_chars = || {
        let visible = line.chars.iter().filter(|c| c.has_text());
        let boxes: Option<Vec<BBox>> = visible.map(|c| c.tight.and_then(geom::coerce)).collect();
        geom::hull(&boxes?)
    };
    let ink = line.ink.or_else(of_chars)?;
    (geom::share_in(&ink, form) >= 0.99).then_some(ink)
}

/// The same for a line that the form owns.
pub(crate) fn owned_box(source: &Source, line: &Line, form: &BBox) -> Option<BBox> {
    if source.form_chars.get(form).is_some_and(|members| !forms::owns(line, members)) {
        return None;
    }
    member_box(line, form)
}

/// Whether no form in this region holds the line without owning it.
pub(crate) fn allows(source: &Source, line: &Line, region: &BBox) -> bool {
    let around: Vec<&BBox> = source
        .form_chars
        .iter()
        .map(|(b, _)| b)
        .filter(|b| geom::share_in(b, region) >= 0.75 && member_box(line, b).is_some())
        .collect();
    around.is_empty() || around.iter().any(|b| owned_box(source, line, b).is_some())
}

/// The form's box without empty space around its contents.
fn tighten(source: &Source, form: &BBox) -> BBox {
    let owned = source.form_paths.get(form);
    let is_inner = |b: &BBox| geom::share_in(b, form) >= 0.9;
    let mut parts: Vec<BBox> = source
        .paths
        .iter()
        .filter(|p| p.form_depth > 0 && is_inner(&p.bbox) && owned.is_none_or(|o| o.contains(&p.source_index)))
        .map(|p| p.bbox)
        .collect();
    let paths = parts.len();
    parts.extend(source.rules.iter().map(|r| r.bbox).filter(is_inner));
    if paths < 2 || parts.len() < 4 {
        return *form;
    }
    parts.extend(source.lines().iter().filter_map(|l| owned_box(source, l, form)));
    let members = source.form_chars.get(form);
    for c in source.chars.iter().filter(|c| c.has_text()) {
        let Some(tight) = c.tight.and_then(geom::coerce) else { continue };
        let is_owned = || members.is_none_or(|m| c.sources.iter().any(|i| m.contains(i)));
        if geom::share_in(&tight, form) >= 0.99 && is_owned() {
            parts.push(tight);
        }
    }
    let Some(ink) = geom::hull(&parts).and_then(|b| geom::clip(b, source.size)) else { return *form };
    let is_small = geom::width(&ink) < 0.5 * geom::width(form).max(0.1)
        || geom::height(&ink) < 0.5 * geom::height(form).max(0.1)
        || geom::area(&ink) < 0.25 * geom::area(form);
    if is_small { *form } else { ink }
}

/// The boxes of the forms that may be figures.
pub fn select(source: &mut Source) -> Vec<BBox> {
    let page = source.size[0].max(0.0) * source.size[1].max(0.0);
    if page <= 0.0 || source.form_boxes.is_empty() {
        return Vec::new();
    }
    let em = usual_height(&source.lines(), 1.0);
    let mut output = Vec::new();
    for raw in source.form_boxes.clone() {
        let Some(bbox) = geom::clip(raw, source.size) else { continue };
        let share = geom::area(&bbox) / page;
        let is_known = source.forms.iter().any(|f| f.bbox == raw);
        if !(share >= 0.01
            && (share <= 0.8 || is_known)
            && geom::width(&bbox) >= 4.0 * em
            && geom::height(&bbox) >= 4.0 * em)
        {
            continue;
        }
        let owned = source.lines().into_iter().filter(|l| owned_box(source, l, &bbox).is_some());
        // Rows and lines without one share their numbers here.
        let rows: BTreeSet<i64> = owned.map(|l| l.row.unwrap_or(l.source)).collect();
        let rules = source.rules.iter().filter(|r| geom::share_in(&r.bbox, &bbox) >= 0.9).count();
        if rows.len() < 2 && rules < 4 {
            continue;
        }
        let tight = tighten(source, &bbox);
        if let Some(members) = source.form_chars.get(&raw).cloned() {
            source.form_chars.insert(tight, members);
        }
        if let Some(members) = source.form_paths.get(&raw).cloned() {
            source.form_paths.insert(tight, members);
        }
        output.push(tight);
    }
    output.sort_by(super::strong::by_place);
    output
}

/// The notes on a panel that belong to the figure in it.
fn credits(source: &Source, boxes: &[BBox]) -> BTreeMap<i64, usize> {
    let mut owners = BTreeMap::new();
    let lines = source.lines();
    if !lines.iter().any(|l| captions::is_note(&l.text)) {
        return owners;
    }
    for form in source.forms.iter().filter(|f| !f.paths.is_empty()) {
        let is_form = |b: &BBox| {
            let has_same_text = || !form.characters.is_empty() && source.form_chars.get(b) == Some(&form.characters);
            *b == form.bbox || has_same_text() && geom::share_in(b, &form.bbox) >= 0.99
        };
        let Some(at) = boxes.iter().position(is_form) else { continue };
        let Some(panel) = forms::repeated_panel(source, form) else { continue };
        let mut inside: Vec<&&Line> =
            lines.iter().filter(|l| l.is_upright() && geom::share_in(&l.bbox, &panel) >= 0.99).collect();
        inside.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
        let mut previous: Option<&Line> = None;
        for line in inside {
            let em = lanes::scale(line, &line.bbox);
            let goes_on = |p: &Line| {
                (-0.2 * em..=0.65 * em).contains(&(line.bbox[1] - p.bbox[3]))
                    && (line.bbox[0] - p.bbox[0]).abs() <= 0.5 * em
                    && (em - lanes::scale(p, &p.bbox)).abs() <= 0.2 * em
            };
            previous = (captions::is_note(&line.text) || previous.is_some_and(goes_on)).then_some(*line);
            if previous.is_some() {
                owners.insert(line.source, at);
            }
        }
    }
    owners
}

/// Figures with the lines that lie in the forms.
pub fn build(source: &Source, boxes: &[BBox], claimed: &BTreeSet<i64>) -> (Vec<Block>, BTreeSet<i64>) {
    let of = |only_rules: bool| {
        let matching = move |f: &&FormInfo| f.parallel_rules_only == only_rules;
        source.forms.iter().filter(matching).map(|f| f.bbox).collect::<Vec<BBox>>()
    };
    let others = of(false);
    let grids: Vec<BBox> = of(true).into_iter().filter(|b| !others.contains(b)).collect();
    let is_background = |b: &BBox| {
        let holds = |c: &BBox| geom::area(c) >= 4.0 * geom::area(b) && geom::share_in(b, c) >= 0.999;
        grids.contains(b) && boxes.iter().any(holds)
    };
    let boxes: Vec<BBox> = boxes.iter().filter(|b| !is_background(b)).copied().collect();
    if boxes.is_empty() {
        return Default::default();
    }
    let credits = credits(source, &boxes);
    let mut members: Vec<Vec<&Line>> = vec![Vec::new(); boxes.len()];
    let mut taken = BTreeSet::new();
    for line in source.lines().into_iter().filter(|l| !claimed.contains(&l.source)) {
        let holds = |i: &usize| owned_box(source, line, &boxes[*i]).is_some();
        let smallest = (0..boxes.len())
            .filter(holds)
            .min_by(|a, b| geom::order(geom::area(&boxes[*a]), geom::area(&boxes[*b])).then(a.cmp(b)));
        if let Some(at) = smallest.or_else(|| credits.get(&line.source).copied()) {
            members[at].push(line);
            taken.insert(line.source);
        }
    }
    let build = |(bbox, members): (&BBox, &Vec<&Line>)| {
        let mut block = Block::image(*bbox, labels::content(members, source.size));
        block.retain(members);
        block
    };
    let mut blocks: Vec<Block> = boxes.iter().zip(&members).map(build).collect();
    blocks.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    (blocks, taken)
}
