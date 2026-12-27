//! Finds the tables of a page: the port of `table_detection.py`.

use std::collections::{BTreeSet, HashMap};

use pyext::re;

use super::conflicts::{self, Found};
use super::filled::{self, inflated_em};
use super::rows::{fragments, group, usual_height};
use super::rules::{self, Before, CaptionEdge, Sheet};
use super::{Annotation, Table, annotations, merge, numeric, open, periods, regions, small};
use crate::geom::{self, BBox};
use crate::model::{ITALIC, Kind, Line, Rule, local_rules};
use crate::source::Source;

/// Finds the tables outside the excluded boxes, some of which may be the
/// drawings in `graphics`.
pub fn detect(source: &Source, excluded: &[BBox], graphics: &[BBox]) -> Vec<Table> {
    let tiled = filled::tiled(source, excluded);
    let mut filled = filled::grids(&source.paths, source.size, excluded);
    filled.retain(|t| !tiled.iter().any(|other| geom::share_of_smaller(&t.bbox, &other.bbox) >= 0.9));
    filled.extend(tiled.iter().cloned());
    let filled_boxes: Vec<BBox> = filled.iter().map(|t| t.bbox).collect();
    let (ruled, edges) = by_rules(source, excluded, &filled_boxes, &tiled);

    let mut ruled = merge(conflicts::exclude(source, ruled));
    ruled.retain(|t| !filled_boxes.iter().any(|b| geom::share_of_smaller(&t.bbox, b) >= 0.2));
    let mut base = filled;
    base.extend(ruled);
    base.extend(open::with_shaded_head(source, excluded));
    let mut recovered = open::with_columns(source, excluded);
    recovered.retain(|t| {
        let core = t.core_or_box();
        let holds_annotation = |b: &BBox| {
            geom::share_of_smaller(&core, b) >= 0.5
                && t.annotations.iter().any(|a| b[1] < a.bbox[1] && a.bbox[1] < a.bbox[3] && a.bbox[3] < b[3])
        };
        let is_known = |other: &Table| {
            let b = other.core_or_box();
            geom::share_in(&core, &b) >= 0.98 || t.is_grid_authoritative && holds_annotation(&b)
        };
        !base.iter().any(is_known)
    });
    base.retain(|t| !recovered.iter().any(|r| geom::share_in(&t.core_or_box(), &r.core_or_box()) >= 0.9));

    let mut aligned = numeric::aligned(source, excluded);
    aligned.retain(|t| {
        let is_within = |old: &Table| {
            geom::share_of_smaller(&old.core_or_box(), &t.bbox) >= 0.9
                && geom::width(&old.bbox) >= 0.95 * geom::width(&t.bbox)
                && geom::height(&old.bbox) >= 0.85 * geom::height(&t.bbox)
        };
        !base.iter().chain(&recovered).any(is_within)
    });
    let mut replacements = numeric::under_years(source, excluded);
    replacements.extend(numeric::metric_pairs(source, excluded));
    replacements.extend(aligned);
    numeric::replace([&mut base, &mut recovered], &mut replacements);
    base.extend(replacements);

    let mut occupied = excluded.to_vec();
    occupied.extend(base.iter().chain(&recovered).map(Table::core_or_box));
    let mut tables = base;
    tables.extend(recovered);
    tables.extend(small::short_captioned(source, excluded));
    tables.extend(small::blank_answers(source, excluded));
    tables.extend(numeric::under_joined_head(source, &occupied));
    tables.extend(numeric::captioned(source, &occupied));
    tables.extend(small::captioned_pairs(source, &occupied));
    tables.extend(small::clipped_forms(source, &occupied));
    let mut tables = join_captioned(source, tables);
    tables.iter_mut().for_each(|t| small::trim_tail(source, t));

    let objects = || source.images.iter().chain(&source.form_boxes).chain(&source.signatures).copied();
    let mut taken: Vec<BBox> = objects().collect();
    taken.extend(tables.iter().map(Table::core_or_box));
    let mut besides_graphics: Vec<BBox> = excluded.iter().filter(|b| !graphics.contains(b)).copied().collect();
    besides_graphics.extend(&taken);
    let striped = regions::striped_tables(source, &besides_graphics, graphics);
    besides_graphics.extend(striped.iter().map(|t| t.bbox));
    let mut around = excluded.to_vec();
    around.extend(&taken);
    around.extend(striped.iter().map(|t| t.bbox));
    tables.extend(striped);
    tables.extend(regions::label_value_tables(source, &around));
    tables.extend(regions::drawn_grids(source, &besides_graphics, graphics));
    let outside: Vec<BBox> = excluded.iter().copied().chain(objects()).collect();
    let statements = periods::statements(source, &outside, &tables);
    tables.extend(statements);

    move_continuations(source, &mut tables);
    bind_short_captions(source, &mut tables);
    settle_captions(source, &mut tables, &edges);
    tables.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    tables
}

/// The tables that horizontal rules or grids of rules show, for each angle of
/// the text.
fn by_rules(
    source: &Source,
    excluded: &[BBox],
    filled: &[BBox],
    tiled: &[Table],
) -> (Vec<Found>, Vec<(i32, Vec<CaptionEdge>)>) {
    let all = source.lines();
    let size = source.size;
    let mut found: Vec<Found> = Vec::new();
    let mut edges = Vec::new();
    for angle in all.iter().map(|l| l.angle).collect::<BTreeSet<i32>>() {
        let lines: Vec<&Line> = all.iter().copied().filter(|l| l.angle == angle).collect();
        let fragments = fragments(lines.iter().copied(), size);
        let em = usual_height(&fragments);
        let rows = group(&fragments, em);
        let rules = local_rules(&source.rules, size, angle);
        let captions = annotations::captions(&lines, size, angle, em);
        let upright = |b: &BBox| geom::upright(b, size, angle);
        let around = |b: &BBox| {
            let is_tiled = tiled.iter().any(|t| t.bbox == *b);
            geom::expand(&upright(b), if is_tiled { (2.5 * em).min(0.01 * size[0]) } else { 2.5 * em })
        };
        let near: Vec<BBox> = excluded.iter().chain(filled).map(around).collect();
        let sheet =
            Sheet { rows: &rows, lines: &lines, rules: &rules, size, angle, em, excluded: &near, captions: &captions };
        let mut own = Vec::new();
        let spans = rules::between_rules(&sheet, &source.paths, &mut own);
        found.extend(spans.into_iter().map(|(table, span)| (table, Some(span))));
        edges.push((angle, own));
        let with_forms: Vec<BBox> = near.iter().copied().chain(source.form_boxes.iter().map(upright)).collect();
        let objects = excluded.iter().chain(&source.images).chain(&source.signatures).chain(&source.form_boxes);
        let obstacles: Vec<BBox> = objects.map(upright).collect();
        let before = Before { grid: source.previous_grid.as_ref(), page: source.index, obstacles: &obstacles };
        let sheet = Sheet { excluded: &with_forms, ..sheet };
        found.extend(rules::closed_grids(&sheet, &before, &source.paths).into_iter().map(|t| (t, None)));
    }
    (found, edges)
}

/// Tells tables which captions between them are theirs, where that is clear.
fn settle_captions(source: &Source, tables: &mut [Table], edges: &[(i32, Vec<CaptionEdge>)]) {
    for (angle, edges) in edges {
        let mut owners: Vec<(BBox, BTreeSet<(bool, usize, bool)>)> = Vec::new();
        for (i, table) in tables.iter().enumerate().filter(|(_, t)| t.angle == *angle) {
            let body = geom::upright(&table.core_or_box(), source.size, *angle);
            for (label, edge, is_above, em, is_outside) in edges {
                let side = body[if *is_above { 1 } else { 3 }];
                if (body[0] - edge[0]).abs().max((body[2] - edge[2]).abs()) <= *em
                    && (side - geom::center_y(edge)).abs() <= *em
                {
                    let choice = (*is_outside, i, *is_above);
                    match owners.iter_mut().find(|(b, _)| b == label) {
                        Some((_, choices)) => {
                            choices.insert(choice);
                        }
                        None => owners.push((*label, BTreeSet::from([choice]))),
                    }
                }
            }
        }
        for (label, choices) in owners {
            let is_anchored = choices.iter().any(|(is_outside, _, _)| *is_outside);
            let matching: BTreeSet<(usize, bool)> =
                choices.iter().filter(|c| c.0 == is_anchored).map(|c| (c.1, c.2)).collect();
            if let [(i, is_above)] = matching.into_iter().collect::<Vec<_>>()[..] {
                tables[i].settled_captions.push((label, is_above));
            }
        }
    }
}

/// Gives short Chinese titles to the tables below them.
fn bind_short_captions(source: &Source, tables: &mut [Table]) {
    let Some(em) = inflated_em(source) else { return };
    let lines = source.lines();
    let ink = |l: &&Line| geom::hull(l.chars.iter().filter_map(|c| c.tight.as_ref())).unwrap_or(l.bbox);
    let boxes: Vec<BBox> = lines.iter().map(ink).collect();
    let mut owned = small::annotated_lines(tables.iter());
    for table in tables.iter_mut().filter(|t| t.angle == 0) {
        let bounds = table.core_or_box();
        for (i, line) in lines.iter().enumerate() {
            let b = &boxes[i];
            let gap = bounds[1] - b[3];
            let is_title = !owned.contains(&line.source)
                && line.is_upright()
                && re!(r"^[\u4e00-\u9fff]{8,35}\Z").is_match(pyext::strip(&line.text))
                && 0.0 < gap
                && gap <= 1.25 * em
                && (b[0] - bounds[0]).abs() <= em
                && geom::width(b) < 0.6 * geom::width(&bounds);
            let is_beside = |(j, other): (usize, &BBox)| {
                j != i
                    && (geom::center_y(other) - geom::center_y(b)).abs() <= 0.5 * em
                    && (bounds[0]..=bounds[2]).contains(&geom::center_x(other))
            };
            if is_title && !boxes.iter().enumerate().any(is_beside) {
                table.annotations.push(Annotation { kind: Kind::Caption, bbox: *b, lines: vec![(line.source, *b)] });
                table.lines.insert(line.source);
                owned.insert(line.source);
            }
        }
    }
}

/// Joins parts of a table that stand over one caption.
fn join_captioned(source: &Source, tables: Vec<Table>) -> Vec<Table> {
    let lines = source.lines();
    let upright: Vec<&Line> = lines.iter().copied().filter(|l| l.is_upright()).collect();
    let em = super::usual_em(&upright).unwrap_or(10.0);
    let numbered = re!(r"(?i)^\s*(?:table|tab\.?|表)\s*(?:[A-Z][.]?)?\d+[.:：]");
    let captions: Vec<&Line> = upright.iter().copied().filter(|l| numbered.is_match(&l.text)).collect();
    let tables = join_sparse(source, tables, &captions, em);
    let core = |t: &Table| t.core.unwrap_or(t.local);
    let adjoins = |a: &Table, b: &Table| {
        if a.angle != 0 || b.angle != 0 {
            return false;
        }
        let (a, b) = (core(a), core(b));
        let parts = |l: &&Line| {
            a[3].min(b[3]) <= l.bbox[1] && l.bbox[1] <= a[1].max(b[1]) && geom::overlap_x(&l.bbox, &a) >= 0.5
        };
        (a[0] - b[0]).abs() <= em
            && (a[2] - b[2]).abs() <= em
            && geom::gap_y(&a, &b) <= 1.5 * em
            && !captions.iter().any(parts)
    };
    let mut pending: BTreeSet<usize> = (0..tables.len()).collect();
    let mut output = Vec::new();
    while let Some(seed) = pending.pop_first() {
        let mut ids = vec![seed];
        let mut frontier = vec![seed];
        while let Some(current) = frontier.pop() {
            let adjacent: Vec<usize> =
                pending.iter().copied().filter(|i| adjoins(&tables[current], &tables[*i])).collect();
            adjacent.iter().for_each(|i| {
                pending.remove(i);
            });
            frontier.extend(&adjacent);
            ids.extend(adjacent);
        }
        let group: Vec<&Table> = ids.iter().map(|i| &tables[*i]).collect();
        let mut bbox = group.iter().fold(core(group[0]), |b, t| geom::union(&b, &core(t)));
        let supports =
            |l: &&&Line| (0.0..=4.0 * em).contains(&(l.bbox[1] - bbox[3])) && geom::overlap_x(&l.bbox, &bbox) >= 0.8;
        if group[0].angle != 0 || !captions.iter().any(|l| supports(&l)) {
            output.extend(group.into_iter().cloned());
            continue;
        }
        let annotated = small::annotated_lines(group.iter().copied());
        for _ in 0..3 {
            let is_head = |l: &&Line| {
                !annotated.contains(&l.source)
                    && !captions.iter().any(|c| std::ptr::eq(*c, *l))
                    && bbox[0] - em <= l.bbox[0]
                    && l.bbox[2] <= bbox[2] + em
                    && (0.0..=1.5 * em).contains(&(bbox[1] - l.bbox[3]))
            };
            let heads: Vec<&Line> = upright.iter().copied().filter(is_head).collect();
            let Some(bottom) = geom::largest(heads.iter().map(|l| l.bbox[3])) else { break };
            let row: Vec<&Line> = heads.into_iter().filter(|l| (l.bbox[3] - bottom).abs() <= 0.5 * em).collect();
            let lefts = || row.iter().map(|l| l.bbox[0]);
            let is_apart =
                row.len() >= 2 && lefts().fold(f64::MIN, f64::max) - lefts().fold(f64::MAX, f64::min) > 2.0 * em;
            let is_italic = row.len() == 1 && row[0].font.as_ref().is_some_and(|f| f.flags & ITALIC != 0);
            if !is_apart && !is_italic {
                break;
            }
            bbox[1] = row.iter().map(|l| l.bbox[1]).fold(f64::MAX, f64::min);
        }
        let is_border = |r: &&Rule| {
            r.is_horizontal
                && (r.bbox[0] - bbox[0]).abs() <= em
                && (r.bbox[2] - bbox[2]).abs() <= em
                && (bbox[1] - em..=bbox[3] + 0.25 * em).contains(&r.bbox[1])
        };
        let borders = geom::hull(source.rules.iter().filter(is_border).map(|r| &r.bbox));
        let bbox = borders.map_or(bbox, |b| geom::union(&bbox, &b));
        let is_member = |l: &&&Line| {
            bbox[0] - 0.25 * em <= l.bbox[0]
                && l.bbox[2] <= bbox[2] + 0.25 * em
                && (bbox[1]..=bbox[3]).contains(&geom::center_y(&l.bbox))
        };
        let members = upright.iter().filter(is_member).map(|l| l.source).collect();
        output.push(joined(&group, bbox, members, true));
    }
    output
}

/// The first of these tables with a new box and the annotations of all.
fn joined(group: &[&Table], bbox: BBox, lines: BTreeSet<i64>, widens: bool) -> Table {
    let annotations: Vec<Annotation> = group.iter().flat_map(|t| t.annotations.iter().cloned()).collect();
    let table = Table { bbox, local: bbox, core: Some(bbox), lines, ..group[0].clone() };
    if widens { table.annotated(annotations) } else { Table { annotations, ..table } }
}

/// Joins parts of a table between rules over one caption.
fn join_sparse(source: &Source, tables: Vec<Table>, captions: &[&Line], em: f64) -> Vec<Table> {
    let lines = source.lines();
    let rules: Vec<BBox> = source.rules.iter().filter(|r| r.is_horizontal).map(|r| r.bbox).collect();
    let mut result = tables;
    for caption in captions {
        let seeds: Vec<BBox> = result.iter().filter(|t| t.angle == 0).map(|t| t.bbox).collect();
        for seed in seeds {
            if seed[3] >= caption.bbox[1] || geom::overlap_x(&seed, &caption.bbox) < 0.8 {
                continue;
            }
            let has_ends = |b: &BBox| (b[0] - seed[0]).abs() <= em && (b[2] - seed[2]).abs() <= em;
            let above = captions.iter().filter(|l| {
                !std::ptr::eq(**l, *caption) && l.bbox[3] < caption.bbox[1] && geom::overlap_x(&l.bbox, &seed) >= 0.8
            });
            let floor = geom::largest(above.map(|l| l.bbox[3])).unwrap_or(0.0);
            let is_aligned = |b: &&BBox| has_ends(b) && floor < b[1] && b[1] < caption.bbox[1];
            let mut aligned: Vec<BBox> = rules.iter().filter(is_aligned).copied().collect();
            aligned.sort_by(|a, b| geom::order(a[1], b[1]));
            if aligned.len() < 6 || caption.bbox[1] - aligned[aligned.len() - 1][3] > 2.0 * em {
                continue;
            }
            let gaps = aligned.windows(2).rev().take_while(|w| w[1][1] - w[0][3] <= 5.0 * em).count();
            if gaps < 5 {
                continue;
            }
            let Some(bounds) = geom::hull(&aligned[aligned.len() - gaps - 1..]) else { continue };
            let is_part = |t: &Table| t.angle == 0 && has_ends(&t.bbox) && geom::share_in(&t.bbox, &bounds) >= 0.9;
            let is_inside =
                |l: &&Line| l.is_upright() && geom::contains(&bounds, geom::center_x(&l.bbox), geom::center_y(&l.bbox));
            let rows: Vec<&Line> = lines.iter().copied().filter(is_inside).collect();
            let is_foreign = |l: &Line| {
                !matches!(l.kind, None | Some(Kind::Header | Kind::Footer))
                    || l.bbox[0] < bounds[0] - 0.25 * em
                    || l.bbox[2] > bounds[2] + 0.25 * em
                    || re!(r"[A-Za-z]{3,}|[\u3400-\u9fff]").count(&l.text) >= 8
                        && geom::width(&l.bbox) >= 0.85 * geom::width(&seed)
            };
            if result.iter().filter(|t| is_part(t)).count() < 2 || rows.iter().any(|l| is_foreign(l)) {
                continue;
            }
            let (parts, mut rest): (Vec<Table>, Vec<Table>) = result.into_iter().partition(is_part);
            let parts: Vec<&Table> = parts.iter().collect();
            rest.push(joined(&parts, bounds, super::sources(&rows), false));
            result = rest;
        }
    }
    result
}

/// Takes "Table 3 (continued)" out of the table below it.
fn move_continuations(source: &Source, tables: &mut [Table]) {
    let lines = source.lines();
    let size = source.size;
    let continued = re!(
        r"(?i)^(?:续\s*表(?:\s*[0-9０-９ivxlcdm一二三四五六七八九十]+)?|(?:table|tab\.?)\s*(?:[0-9ivxlcdm]+\s*)?(?:continued|cont\.?))\Z"
    );
    let is_continuation = |l: &&&Line| continued.is_match(pyext::strip(&l.text));
    if !lines.iter().any(|l| is_continuation(&l)) {
        return;
    }
    let mut known: HashMap<i32, (f64, Vec<BBox>)> = HashMap::new();
    for table in tables {
        let angle = table.angle;
        let own: Vec<&Line> = lines.iter().copied().filter(|l| l.angle == angle).collect();
        if own.is_empty() {
            continue;
        }
        let (em, grids) = known.entry(angle).or_insert_with(|| {
            let em = usual_height(&fragments(own.iter().copied(), size));
            let grids = rules::grids(&local_rules(&source.rules, size, angle), em);
            (em, grids.iter().filter_map(|part| geom::hull(part.iter().map(|r| &r.bbox))).collect())
        });
        let em = *em;
        let is_grid =
            |b: &&BBox| geom::overlap_x(b, &table.local) >= 0.9 && geom::share_of_smaller(b, &table.local) >= 0.9;
        let Some(grid) = geom::first_max(grids.iter().filter(is_grid), |b| geom::area(b)).copied() else { continue };
        let is_above = |l: &&&Line| {
            let b = geom::upright(&l.bbox, size, angle);
            let gap = grid[1] - b[3];
            is_continuation(l) && (-0.25 * em..=3.0 * em).contains(&gap) && geom::overlap_x(&b, &grid) >= 0.8
        };
        let mut found = own.iter().filter(is_above);
        let Some(line) = found.next().filter(|_| found.next().is_none()) else { continue };
        match table.annotations.iter_mut().find(|a| a.kind == Kind::Caption) {
            None => {
                let lines = vec![(line.source, line.bbox)];
                table.annotations.push(Annotation { kind: Kind::Caption, bbox: line.bbox, lines });
            }
            Some(caption) => {
                caption.bbox = geom::union(&caption.bbox, &line.bbox);
                match caption.lines.iter_mut().find(|(id, _)| *id == line.source) {
                    Some((_, bbox)) => *bbox = line.bbox,
                    None => caption.lines.push((line.source, line.bbox)),
                }
            }
        }
        table.lines.remove(&line.source);
        let core = geom::turned(&grid, size, angle);
        table.core = Some(core);
        table.local = geom::union(&grid, &geom::upright(&line.bbox, size, angle));
        table.bbox = geom::union(&core, &line.bbox);
    }
}

/// Whether rules run around a table and between its cells.
pub fn has_closed_grid(source: &Source, table: &Table, allows_two_by_two: bool) -> bool {
    let b = table.core_or_box();
    let is_in_form = |f: &BBox| geom::share_in(&b, f) >= 0.95 && geom::area(f) > 1.5 * geom::area(&b);
    if table.angle != 0 || source.form_boxes.iter().any(is_in_form) {
        return false;
    }
    let members: Vec<&Line> = source.lines().into_iter().filter(|l| table.lines.contains(&l.source)).collect();
    let least = if allows_two_by_two { 4 } else { 6 };
    if members.len() < least || geom::width(&b) <= 0.0 || geom::height(&b) <= 0.0 {
        return false;
    }
    let tolerance = f64::max(1.0, 0.2 * super::usual_em(&members).unwrap_or(0.0));
    let spans = |rule: &BBox, low: usize| {
        let across = 1 - low;
        (rule[low] - b[low]).abs() <= tolerance
            && (rule[low + 2] - b[low + 2]).abs() <= tolerance
            && (b[across] - tolerance..=b[across + 2] + tolerance).contains(&rule[across])
    };
    let positions = |is_horizontal: bool| {
        let (low, at) = if is_horizontal { (0, 1) } else { (1, 0) };
        let own = source.rules.iter().filter(|r| r.is_horizontal == is_horizontal && spans(&r.bbox, low));
        let mut found: Vec<f64> = own.map(|r| pyext::round_n((r.bbox[at] + r.bbox[at + 2]) / 2.0, 2)).collect();
        found.sort_by(f64::total_cmp);
        found.dedup();
        found
    };
    let (xs, ys) = (positions(false), positions(true));
    if xs.len() < 3 || ys.len() < if allows_two_by_two { 3 } else { 4 } {
        return false;
    }
    let ends = [xs[0] - b[0], xs[xs.len() - 1] - b[2], ys[0] - b[1], ys[ys.len() - 1] - b[3]];
    if ends.iter().any(|d| d.abs() > tolerance) {
        return false;
    }
    let slot = |edges: &[f64], x: f64| edges.iter().filter(|e| **e < x).count();
    let columns: BTreeSet<usize> = members.iter().map(|l| slot(&xs, geom::center_x(&l.bbox))).collect();
    let rows: BTreeSet<usize> = members.iter().map(|l| slot(&ys, geom::center_y(&l.bbox))).collect();
    columns.len() >= 2 && rows.len() >= if allows_two_by_two { 2 } else { 3 }
}
