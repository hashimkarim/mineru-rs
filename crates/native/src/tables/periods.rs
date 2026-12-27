//! Financial statements: amounts under two or three years, with a rule under
//! the total. The port of `table_periods.py`.

use std::collections::BTreeSet;
use std::rc::Rc;

use pyext::re;

use super::rows::{Fragment, VisualRow, fragments, group};
use super::rules::full_height_tracks;
use super::{Table, Verified, grid, usual_em};
use crate::geom::{self, BBox};
use crate::model::{Line, Rule, local_rules};
use crate::source::Source;

fn dense(text: &str) -> String {
    pyext::split_ws(text).collect()
}

fn is_amount(text: &str) -> bool {
    re!(r"^(?:[+−-]?[$€£¥￥]?\(?[$€£¥￥]?[+−-]?\d+(?:[.,]\d+)*\)?[%‰]?|[-–—−])\Z").is_match(text)
}

fn is_currency(c: char) -> bool {
    pyext::category(c) == "Sc"
}

fn is_year(text: &str) -> bool {
    re!(r"^(?:18|19|20|21)\d{2}\Z").is_match(text)
}

type Fragments = Vec<Rc<Fragment>>;

/// The years of a head; empty if the row is none.
fn years(row: &VisualRow, em: f64) -> Fragments {
    let years: Fragments = row.fragments.iter().filter(|f| is_year(&dense(&f.text))).cloned().collect();
    let numbers: Vec<i64> = years.iter().filter_map(|f| pyext::parse_int(&dense(&f.text))).collect();
    let steps: Vec<i64> = numbers.windows(2).map(|w| w[1] - w[0]).collect();
    let is_even = steps.iter().all(|s| (1..=10).contains(s)) || steps.iter().all(|s| (-10..=-1).contains(s));
    let is_head = (2..=3).contains(&years.len())
        && years.windows(2).all(|w| w[1].local[0] - w[0].local[2] >= 2.0 * em)
        && is_even
        && row.fragments.iter().all(|f| years.iter().any(|y| Rc::ptr_eq(y, f)) || f.local[2] <= years[0].local[0] - em);
    if is_head { years } else { Vec::new() }
}

/// The boxes of the amounts in a row, one for each year.
fn amounts(row: &VisualRow, years: &[Rc<Fragment>], em: f64) -> Option<Vec<BBox>> {
    let starts: Vec<f64> = years.iter().map(|y| y.local[0]).collect();
    let mut labels: Vec<&Fragment> = Vec::new();
    let mut symbols: Vec<BBox> = Vec::new();
    let mut slots: Vec<Vec<BBox>> = vec![Vec::new(); years.len()];
    for part in &row.fragments {
        let text = dense(&part.text);
        let b = part.local;
        let ends_currency = text.chars().next_back().is_some_and(is_currency);
        if b[2] <= starts[0] - 4.5 * em {
            if is_amount(&text) || ends_currency {
                return None;
            }
            labels.push(part);
        } else if ends_currency && pyext::len(&text) == 1 {
            symbols.push(b);
        } else if is_amount(&text) {
            slots[starts[1..].iter().filter(|x| b[2] > **x - 0.25 * em).count()].push(b);
        } else if b[2] < starts[0] - em && !ends_currency {
            labels.push(part);
        } else {
            return None;
        }
    }
    if !labels.iter().any(|l| l.text.chars().any(pyext::is_alpha)) || slots.iter().any(|s| s.len() != 1) {
        return None;
    }
    let mut values: Vec<BBox> = slots.iter().map(|s| s[0]).collect();
    let mut with_symbol = BTreeSet::new();
    for symbol in symbols {
        let column = values.iter().position(|b| b[0] >= symbol[2])?;
        if !with_symbol.insert(column) || values[column][0] - symbol[2] > 4.5 * em {
            return None;
        }
        values[column] = geom::union(&symbol, &values[column]);
    }
    let offsets = || values.iter().zip(years).map(|(b, y)| b[2] - y.local[2]);
    let (low, high) = (offsets().fold(f64::MAX, f64::min), offsets().fold(f64::MIN, f64::max));
    let label_end = labels.iter().map(|l| l.local[2]).fold(f64::MIN, f64::max);
    let is_aligned = low >= -3.0 * em && high <= 4.5 * em && high - low <= 0.8 * em && label_end + em < values[0][0];
    is_aligned.then_some(values)
}

/// The rules under a total, if there are some above it, too.
fn total_rules<'a>(row: &VisualRow, before: &VisualRow, values: &[BBox], rules: &[&'a Rule], em: f64) -> Vec<&'a Rule> {
    let y = |r: &Rule| geom::center_y(&r.bbox);
    let local: Vec<&Rule> =
        rules.iter().copied().filter(|r| before.center < y(r) && y(r) <= row.center + 1.35 * em).collect();
    let covers = |r: &&&Rule| {
        values.iter().all(|b| {
            local.iter().any(|other| {
                (y(other) - y(r)).abs() <= 0.15 * em
                    && other.bbox[0] <= b[0] + 0.35 * em
                    && other.bbox[2] >= b[2] - 0.35 * em
            })
        })
    };
    let supporting: Vec<&Rule> = local.iter().filter(covers).copied().collect();
    if !supporting.iter().any(|r| y(r) <= row.center - 0.25 * em) {
        return Vec::new();
    }
    supporting.into_iter().filter(|r| y(r) >= row.center + 0.15 * em).collect()
}

/// The last row of the head, which may name the units.
fn head_end(rows: &[VisualRow], start: usize, years: &[Rc<Fragment>], em: f64) -> usize {
    let Some(units) = rows.get(start + 1) else { return start };
    let positions: Vec<&Rc<Fragment>> = units.fragments.iter().filter(|f| f.local[2] >= years[0].local[0]).collect();
    let is_unit = |(f, year): (&&Rc<Fragment>, &Rc<Fragment>)| {
        (f.local[2] - year.local[2]).abs() <= 0.45 * em
            && f.text.chars().any(is_currency)
            && f.text.chars().any(pyext::is_alpha)
    };
    let is_head = rows[start].bbox[3] + 0.8 * em >= units.bbox[1]
        && positions.len() == years.len()
        && positions.iter().zip(years).all(is_unit);
    if is_head { start + 1 } else { start }
}

/// The rows with amounts below a head.
fn body(rows: &[VisualRow], start: usize, head: &[Rc<Fragment>], em: f64) -> Vec<(usize, Vec<BBox>)> {
    let mut data: Vec<(usize, Vec<BBox>)> = Vec::new();
    let mut previous = &rows[start];
    let mut empty = 0;
    for (i, row) in rows.iter().enumerate().skip(start + 1) {
        if row.bbox[1] - previous.bbox[3] > 2.15 * em || !years(row, em).is_empty() {
            break;
        }
        match amounts(row, head, em) {
            None => {
                if row.bbox[2] >= head[0].local[0] - 0.5 * em || empty >= 3 {
                    break;
                }
                empty += 1;
            }
            Some(values) => {
                let is_off = |first: &(usize, Vec<BBox>)| {
                    values.iter().zip(&first.1).any(|(a, b)| (a[2] - b[2]).abs() > 0.65 * em)
                };
                if data.first().is_some_and(is_off) {
                    break;
                }
                data.push((i, values));
                empty = 0;
            }
        }
        previous = row;
    }
    data
}

/// Puts labels over several lines into one row; the result says which rows
/// start one.
fn starts_row(rows: &[VisualRow], body_start: usize, data: &BTreeSet<usize>, em: f64) -> Vec<bool> {
    let goes_on = |i: usize| {
        if i <= body_start || i == 0 {
            return false;
        }
        let (row, before) = (&rows[i], &rows[i - 1]);
        let (a, b) = (&before.fragments[0], &row.fragments[0]);
        let is_open = a.text.matches('(').count() > a.text.matches(')').count() && b.text.contains(')');
        let is_indented = !data.contains(&(i - 1))
            && before.fragments.len() == 1
            && !pyext::rstrip(&a.text).ends_with([':', '：'])
            && b.local[0] - a.local[0] >= 0.5 * em
            && b.local[2] < a.local[2]
            && row.center - before.center <= 1.35 * em;
        row.bbox[1] - before.bbox[3] <= 0.4 * em && (is_open || is_indented)
    };
    (0..rows.len()).map(|i| !goes_on(i)).collect()
}

fn statement(
    rows: &[VisualRow],
    start: usize,
    years: &[Rc<Fragment>],
    rules: &[&Rule],
    em: f64,
    trusted: &[BBox],
) -> Option<Table> {
    let head_end = head_end(rows, start, years, em);
    let data = body(rows, head_end, years, em);
    if data.len() < 4 {
        return None;
    }
    let (last, final_values) = &data[data.len() - 1];
    let footer = total_rules(&rows[*last], &rows[last - 1], final_values, rules, em);
    if footer.is_empty() {
        return None;
    }
    let first_amount = data.iter().map(|(_, b)| b[0][0]).fold(f64::MAX, f64::min);
    let fragments = rows[start..=*last].iter().flat_map(|r| &r.fragments);
    let label_end = geom::largest(fragments.map(|f| f.local[2]).filter(|x| *x < first_amount))?;
    let mut columns = vec![(label_end + first_amount) / 2.0];
    for (i, pair) in years.windows(2).enumerate() {
        let left = data.iter().map(|(_, b)| b[i][2]).fold(pair[0].local[2], f64::max);
        let right = data.iter().map(|(_, b)| b[i + 1][0]).fold(pair[1].local[0], f64::min);
        if right - left < 0.4 * em {
            return None;
        }
        columns.push((left + right) / 2.0);
    }
    let is_over_years = |prior: &VisualRow| {
        let [label, span] = &prior.fragments[..] else { return false };
        years.len() == 2
            && rows[start].bbox[1] - prior.bbox[3] <= 0.65 * em
            && label.local[2] < columns[0]
            && columns[0] < span.local[0]
            && span.local[0] < columns[1]
            && columns[1] < prior.bbox[2]
            && (span.local[0] - years[0].local[0]).abs() < em
    };
    let has_span = start > 0 && is_over_years(&rows[start - 1]);
    let top = start - usize::from(has_span);
    let body = &rows[top..=*last];
    let [left, top_y, right, bottom] = geom::hull(body.iter().map(|r| &r.bbox))?;
    let mut table_top = top_y - 0.15 * em;
    let limit = table_top;
    let above = top.checked_sub(1).map(|i| rows[i].bbox);
    for b in trusted.iter().chain(&above) {
        let edge = b[3] + 0.03 * em;
        if b[0] <= left + em
            && left < b[2]
            && b[2] <= columns[0]
            && b[1] < top_y
            && limit < edge
            && edge < rows[top].center
        {
            table_top = table_top.max(edge);
        }
    }
    let is_wide = |r: &&&Rule| r.bbox[0] <= left + 0.6 * em && r.bbox[2] >= right - 0.4 * em;
    let range = top_y - 0.6 * em..=rows[head_end].bbox[3] + 0.6 * em;
    let head_rules = rules.iter().filter(is_wide).filter(|r| range.contains(&geom::center_y(&r.bbox)));
    let borders: Vec<BBox> = head_rules.chain(footer.iter().filter(is_wide)).map(|r| r.bbox).collect();
    let bounds = [
        borders.iter().map(|b| b[0]).fold(left - 0.15 * em, f64::min),
        table_top,
        borders.iter().map(|b| b[2]).fold(right + 0.15 * em, f64::max),
        footer.iter().map(|r| r.bbox[3]).fold(bottom + 0.15 * em, f64::max),
    ];
    let own: BTreeSet<usize> = data.iter().map(|(i, _)| i - top).collect();
    let starts = starts_row(body, head_end - top, &own, em);
    let mut ys = vec![bounds[1]];
    ys.extend((1..body.len()).filter(|i| starts[*i]).map(|i| (body[i - 1].center + body[i].center) / 2.0));
    ys.push(bounds[3]);
    let xs: Vec<f64> = [bounds[0]].into_iter().chain(columns).chain([bounds[2]]).collect();
    let mut rules = grid(&bounds, &xs, &ys);
    if has_span {
        rules[2] = Rule::down(xs[2], ys[1], bounds[3]);
    }
    let members = body.iter().flat_map(|r| &r.fragments).map(|f| f.line).collect();
    let mut table = Table::plain(bounds, 125.0, members);
    table.grid = rules;
    table.is_grid_authoritative = true;
    table.keeps_font_styles = true;
    table.verified =
        Some(Box::new(Verified { region_rows: ys.len() - 1, period_columns: xs.len() - 1, ..Verified::default() }));
    Some(table)
}

/// The statements among others that hold the rest of a table which this one
/// replaces; `None` if it may not replace it.
fn dependencies(
    table: &Table,
    existing: &[Table],
    siblings: &[Table],
    rows: &[VisualRow],
    lines: &[&Line],
    em: f64,
) -> Option<Vec<BBox>> {
    let bounds = &table.bbox;
    let mut found: Vec<BBox> = Vec::new();
    for prior in existing.iter().chain(siblings) {
        let old = prior.core_or_box();
        if geom::share_of_smaller(bounds, &old) < 0.5 {
            continue;
        }
        if !prior.annotations.is_empty() {
            return None;
        }
        if geom::share_in(&old, bounds) >= 0.95 && geom::height(bounds) > geom::height(&old) + 1.5 * em {
            continue;
        }
        let is_paragraph = |l: &&&Line| {
            prior.lines.contains(&l.source)
                && !(bounds[1]..=bounds[3]).contains(&geom::center_y(&l.bbox))
                && l.bbox[0] < bounds[0] + em
                && l.bbox[2] > bounds[2] - 2.0 * em
                && pyext::split_ws(&l.text).count() >= 10
        };
        if geom::share_in(bounds, &old) < 0.75 || !lines.iter().any(|l| is_paragraph(&l)) {
            return None;
        }
        let amounts = |row: &VisualRow| -> BTreeSet<i64> {
            let is_outside = |id: &i64| prior.lines.contains(id) && !table.lines.contains(id);
            let own = row.fragments.iter().filter(|f| is_outside(&f.line) && is_amount(&dense(&f.text)));
            own.map(|f| f.line).collect()
        };
        let structured: BTreeSet<i64> = rows.iter().map(amounts).filter(|ids| ids.len() >= 2).flatten().collect();
        let supporting: Vec<&Table> = siblings.iter().filter(|t| !t.lines.is_disjoint(&structured)).collect();
        if !structured.iter().all(|id| supporting.iter().any(|t| t.lines.contains(id))) {
            return None;
        }
        found.extend(supporting.iter().map(|t| t.bbox));
    }
    found.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    found.dedup();
    Some(found)
}

pub fn statements(source: &Source, excluded: &[BBox], existing: &[Table]) -> Vec<Table> {
    let is_text = |l: &&Line| l.is_upright() && l.kind.is_none() && l.height > 0.0 && !l.only_formula;
    let lines: Vec<&Line> = source.lines().into_iter().filter(is_text).collect();
    if lines.iter().filter(|l| is_year(&dense(&l.text))).count() < 2 {
        return Vec::new();
    }
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let is_long = |r: &&Rule| r.is_horizontal && geom::width(&r.bbox) >= 2.0 * em;
    let rules: Vec<&Rule> = source.rules.iter().filter(is_long).collect();
    if rules.len() < 2 {
        return Vec::new();
    }
    let rows = group(&fragments(lines.iter().copied(), source.size), em);
    let all_rules = local_rules(&source.rules, source.size, 0);
    let all_lines = source.lines();
    let mut output: Vec<Table> = Vec::new();
    for (start, row) in rows.iter().enumerate() {
        let years = years(row, em);
        if years.is_empty() {
            continue;
        }
        let Some(mut table) = statement(&rows, start, &years, &rules, em, &source.trusted) else { continue };
        let b = &table.bbox;
        let is_inside = |x: &f64| b[0] + 0.5 * em < *x && *x < b[2] - 0.5 * em;
        if full_height_tracks(&all_rules, b, em).iter().any(is_inside)
            || excluded.iter().any(|e| geom::share_of_smaller(b, e) >= 0.5)
        {
            continue;
        }
        let Some(found) = dependencies(&table, existing, &output, &rows, &all_lines, em) else { continue };
        if let Some(proof) = &mut table.verified {
            proof.period_dependencies = found;
        }
        output.push(table);
    }
    output
}
