//! The list of references, and lines that belong together across what stands
//! between them: the port of `text_assembly/continuity.py`.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;
use unicode_normalization::UnicodeNormalization;

use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::join;
use crate::lanes::scale;
use crate::layout::Layout;
use crate::model::{Id, Kind, Line, Lines};
use crate::page::Page;
use crate::paragraphs::join_blocks;
use crate::roles;

const APPENDIX: &str = r"(?i)^\s*(?:appendix\b|附录)";
const AUTHOR: &str =
    r"^(?:[^\W\d_][\w’'-]+(?:\s+[\w’'-]+){0,2},\s*[A-Z](?=[.\s,–-])|(?:[A-Z]\.\s*){1,3}[^\W\d_][\w’'-]+)";
const AUTHOR_DATE: &str = r"^[^\W\d_][^.;:!?]{0,90}?\s*\(\s*(?:18|19|20)\d{2}[a-z]?\s*\)";

/// The references of a page.
#[derive(Clone, Debug, Default)]
pub struct References {
    pub regions: Vec<BBox>,
    pub are_numbered: bool,
    /// Their numbers stand in brackets.
    pub are_bracketed: bool,
    /// The header of the page says that it holds references.
    pub has_header: bool,
}

/// The number that an entry begins with.
struct Number {
    value: i64,
    is_bracketed: bool,
    /// Where the text after it begins.
    end: usize,
}

fn number(text: &str) -> Option<Number> {
    let found = re!(r"^\s*(?:[\[［](\d{1,4})[\]］]|(\d{1,3})[.])\s*(?=\D)").captures(text)?;
    let digits = found.get(1).or_else(|| found.get(2))?;
    Some(Number {
        value: pyext::parse_int(digits.as_str())?,
        is_bracketed: found.get(1).is_some(),
        end: found.get(0)?.end(),
    })
}

impl References {
    fn starts_entry(&self, text: &str) -> bool {
        number(text).is_some_and(|number| !self.are_bracketed || number.is_bracketed)
    }
}

fn height(line: &Line) -> f64 {
    scale(line, &line.bbox)
}

fn middle_x(line: &Line) -> f64 {
    geom::center_x(&line.bbox)
}

pub fn is_heading(text: &str) -> bool {
    let text = re!(r"\s+").sub("", text);
    let text = text.trim_end_matches([':', '：']).trim_matches(|c| "[]［］【】()（）".contains(c));
    re!(r"(?i)^(?:references|bibliography|参考文献(?:[（(]references[）)])?)\Z").is_match(text)
}

fn is_section(line: &Line) -> bool {
    line.is(Kind::ParagraphTitle) && (line.is_structural_title || line.is_section_title)
}

fn is_marginal(line: &Line) -> bool {
    matches!(line.kind, Some(Kind::Header | Kind::Footer | Kind::PageNumber))
}

/// The columns of a page from the left.
fn corridors(layout: &Layout) -> Vec<(f64, f64)> {
    let lanes = layout.lanes.iter().filter_map(|lane| layout.corridor(&[lane.left, 0.0, lane.right, 1.0]));
    let mut found: Vec<(f64, f64)> = lanes.collect();
    found.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
    found.dedup();
    found
}

/// Groups the rows of paragraphs with drawn formulas in them. `regions` are
/// the formulas with the sources of the lines that they stand in.
pub fn group_formula_prose(lines: &mut Lines, ids: &[Id], regions: &[(BBox, BTreeSet<i64>)]) {
    struct Row {
        ids: Vec<Id>,
        bbox: BBox,
        formulas: BTreeSet<usize>,
    }
    if regions.len() < 2 {
        return;
    }
    let is_open = |id: &&Id| {
        let l = &lines[**id];
        l.is_upright() && l.kind.is_none() && !l.starts_caption && l.paragraph.is_none() && l.font.is_some()
    };
    let mut open: Vec<Id> = ids.iter().filter(is_open).copied().collect();
    open.sort_by(|a, b| geom::by_top(&lines[*a].bbox, &lines[*b].bbox));
    let mut rows: Vec<Row> = Vec::new();
    for id in open {
        let line = &lines[id];
        let is_same = |row: &&mut Row| {
            let first = &lines[row.ids[0]];
            first.row.is_some() && first.row == line.row && first.font == line.font
        };
        match rows.iter_mut().find(is_same) {
            Some(row) => {
                row.ids.push(id);
                row.bbox = geom::union(&row.bbox, &line.bbox);
            }
            None => rows.push(Row { ids: vec![id], bbox: line.bbox, formulas: BTreeSet::new() }),
        }
    }
    let mut by_source: BTreeMap<i64, usize> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        by_source.extend(row.ids.iter().map(|id| (lines[*id].source, i)));
    }
    for (i, (bbox, sources)) in regions.iter().enumerate() {
        for row in sources.iter().filter_map(|source| by_source.get(source)) {
            rows[*row].bbox = geom::union(&rows[*row].bbox, bbox);
            rows[*row].formulas.insert(i);
        }
    }
    rows.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    let mut group = ids.iter().filter_map(|id| lines[*id].paragraph).max().unwrap_or(-1) + 1;
    let mut start = 0;
    while start < rows.len() {
        let em = geom::median(rows[start].ids.iter().map(|id| height(&lines[*id])));
        let font = lines[rows[start].ids[0]].font.clone();
        let follows = |w: &[Row]| {
            lines[w[1].ids[0]].font == font
                && w[1].ids.iter().all(|id| (0.85..=1.15).contains(&(height(&lines[*id]) / em)))
                && (-0.15 * em..=0.8 * em).contains(&(w[1].bbox[1] - w[0].bbox[3]))
                && geom::overlap_x(&w[0].bbox, &w[1].bbox) >= 0.5
        };
        let count = 1 + rows[start..].windows(2).take_while(|w| follows(w)).count();
        let run = &rows[start..start + count];
        start += count;
        let members: Vec<Id> = run.iter().flat_map(|row| row.ids.iter().copied()).collect();
        let text = members.iter().map(|id| &*lines[*id].text).collect::<Vec<_>>().join(" ");
        let formulas: BTreeSet<usize> = run.iter().flat_map(|row| row.formulas.iter().copied()).collect();
        if count < 3 || formulas.len() < 2 || re!(r"\b[A-Za-z]{2,}\b").count(&text) < 20 {
            continue;
        }
        for id in members {
            let line = &mut lines[id];
            line.paragraph = Some(group);
            line.kind = Some(Kind::Text);
            line.cannot_be_title = true;
        }
        group += 1;
    }
}

/// References by author and year on a page that says nothing about them.
fn author_year_regions(page: &Page) -> Vec<BBox> {
    let is_text = |id: &&Id| {
        let l = &page.lines[**id];
        l.is_upright() && !is_marginal(l) && !l.is(Kind::PageFootnote)
    };
    let ids: Vec<Id> = page.ids.iter().filter(is_text).copied().collect();
    if ids.len() < 15 {
        return Vec::new();
    }
    let layout = Layout::new(&page.lines, &ids, page.size, 0, &page.all_boxes());
    let region = |(left, right): (f64, f64)| {
        let members: Vec<&Line> =
            page.lines.view(&ids).into_iter().filter(|l| left <= middle_x(l) && middle_x(l) < right).collect();
        if members.len() < 15 {
            return None;
        }
        let em = geom::median(members.iter().map(|l| height(l)));
        let whole = geom::hull(members.iter().map(|l| &l.bbox))?;
        let count = |test: &dyn Fn(&Line) -> bool| members.iter().filter(|l| test(l)).count();
        let starts = count(&|l| {
            (l.bbox[0] - whole[0]).abs() <= 0.4 * em
                && l.text.matches(',').count() >= 2
                && re!(r"^[A-Z][^,]+,\s*[A-Z]").is_match(&l.text)
        });
        let indented = count(&|l| 0.5 * em < l.bbox[0] - whole[0] && l.bbox[0] - whole[0] < 2.0 * em);
        let dated = count(&|l| re!(r"\b(?:19|20)\d{2}[a-z]?\.").is_match(&l.text));
        let in_parentheses = count(&|l| re!(r"\((?:19|20)\d{2}[a-z]?\)\.").is_match(&l.text));
        let is_list = starts >= 4 && dated >= 4 || starts >= 3 && in_parentheses >= 4;
        (is_list && indented as f64 >= members.len() as f64 / 3.0).then_some([
            left,
            whole[1] - 0.2 * em,
            right,
            whole[3] + 0.2 * em,
        ])
    };
    corridors(&layout).into_iter().filter_map(region).collect()
}

/// References with numbers. `is_open` tells that the page before ended with
/// references or that this one has a heading for them.
fn numbered_regions(page: &mut Page, is_open: bool) -> Vec<BBox> {
    type Entry<'a> = (&'a Line, Number);
    let lines = page.lines.view(&page.ids);
    let [width, page_height] = page.size;
    let entry = |l: &&Line| number(&l.text).filter(|_| l.is_upright() && !is_marginal(l));
    let mut entries: Vec<Entry> = lines.iter().filter_map(|l| Some((*l, entry(l)?))).collect();
    entries.sort_by(|a, b| geom::order(a.0.bbox[0], b.0.bbox[0]));
    let left_of = |cluster: &[Entry]| geom::median(cluster.iter().map(|(l, _)| l.bbox[0]));
    let mut clusters: Vec<Vec<Entry>> = Vec::new();
    for entry in entries {
        let (x, em) = (entry.0.bbox[0], height(entry.0));
        match clusters.last_mut().filter(|cluster| (x - left_of(cluster)).abs() <= 0.8 * em) {
            Some(cluster) => cluster.push(entry),
            None => clusters.push(vec![entry]),
        }
    }
    let least = if is_open { 2 } else { 3 };
    clusters.iter_mut().for_each(|cluster| cluster.sort_by(|a, b| geom::order(a.0.bbox[1], b.0.bbox[1])));
    clusters.retain(|cluster| {
        let b = &cluster[0].0.bbox;
        let is_under = |l: &&Line| is_heading(&l.text) && l.bbox[3] <= b[1] && geom::overlap_x(&l.bbox, b) >= 0.5;
        if cluster.len() == 1 && cluster[0].1.is_bracketed && lines.iter().any(is_under) {
            return true;
        }
        cluster.len() >= least
            && cluster.windows(2).filter(|w| w[1].1.value == w[0].1.value + 1).count() >= least - 1
            && (is_open || cluster.iter().all(|(_, number)| number.is_bracketed))
    });
    if clusters.is_empty() {
        return Vec::new();
    }
    let all = clusters.iter().map(Vec::len).sum::<usize>() as f64;
    let bracketed = clusters.iter().flatten().filter(|(_, number)| number.is_bracketed).count() as f64;
    clusters.sort_by(|a, b| geom::order(a[0].0.bbox[0], b[0].0.bbox[0]));
    let plain = |l: &Line| l.text.nfkc().collect::<String>();
    let abstracts: Vec<f64> = lines
        .iter()
        .filter(|l| re!(r"(?i)^\s*(?:abstract|摘要)\s*[:：]").is_match(&plain(l)))
        .map(|l| l.bbox[1])
        .collect();
    let mut regions = Vec::new();
    for (i, cluster) in clusters.iter().enumerate() {
        let em = geom::median(cluster.iter().map(|(l, _)| height(l)));
        let left = left_of(cluster);
        let next = clusters.get(i + 1).and_then(|next| geom::smallest(next.iter().map(|(l, _)| l.bbox[0])));
        let next = next.unwrap_or(width);
        let mut top = cluster[0].0.bbox[1];
        let is_near = |l: &Line| left - em <= l.bbox[0] && l.bbox[0] < next - em;
        let headings = lines.iter().filter(|l| is_heading(&l.text) && is_near(l));
        let floor = geom::largest(headings.map(|l| l.bbox[3])).unwrap_or(0.0);
        if is_open || i > 0 {
            let is_peer = |l: &&&Line| {
                let b = &l.bbox;
                left - em <= b[0]
                    && b[0] < left + 3.0 * em
                    && b[2] < next
                    && floor <= b[1]
                    && b[1] < top
                    && !is_marginal(l)
                    && !l.is_structural_title
                    && !l.is_section_title
                    && !is_heading(&l.text)
                    && (0.85..=1.15).contains(&(height(l) / em))
            };
            let above = geom::smallest(lines.iter().filter(is_peer).map(|l| l.bbox[1]));
            top = above.map_or(top, |above| above.min(top));
        }
        let ends_list = |l: &Line| {
            let is_alone = |other: &&Line| {
                std::ptr::eq(*other, l)
                    || !is_near(other)
                    || other.bbox[1] >= l.bbox[1]
                    || geom::overlap_x(&other.bbox, &l.bbox) < 0.2
                    || l.bbox[1] - other.bbox[3] >= 0.6 * em
            };
            is_near(l)
                && (re!(APPENDIX).is_match(&l.text)
                    || is_section(l) && number(&l.text).is_none() && lines.iter().all(is_alone))
        };
        let begins_article = |l: &Line| {
            let b = &l.bbox;
            geom::width(b) >= 0.6 * width
                && (geom::center_x(b) - width / 2.0).abs() <= 0.05 * width
                && re!(r"[A-Za-z]").count(&plain(l)) >= 20
                && number(&l.text).is_none()
                && abstracts.iter().any(|y| (2.0 * em..=20.0 * em).contains(&(y - b[3])))
        };
        let endings = lines.iter().filter(|l| top < l.bbox[1] && (ends_list(l) || begins_article(l)));
        let bottom = geom::smallest(endings.map(|l| l.bbox[1])).unwrap_or(0.94 * page_height);
        regions.push([left - em, top - 0.2 * em, next - em, bottom]);
    }
    page.references.are_bracketed = bracketed >= 0.75 * all;
    regions
}

/// The last line of the references of a page, if its entry goes on.
fn unfinished(page: &Page) -> Option<&Line> {
    let [left, top, right, bottom] = *page.references.regions.last()?;
    let is_inside = |l: &&Line| {
        l.is_upright()
            && !l.starts_caption
            && matches!(l.kind, None | Some(Kind::Text))
            && left <= middle_x(l)
            && middle_x(l) < right
            && (top..=bottom).contains(&geom::center_y(&l.bbox))
    };
    let lines: Vec<&Line> = page.lines().into_iter().filter(is_inside).collect();
    let last = lines.iter().copied().reduce(|a, b| if geom::by_top(&b.bbox, &a.bbox).is_gt() { b } else { a })?;
    let indent = last.bbox[0] - geom::smallest(lines.iter().map(|l| l.bbox[0]))?;
    let em = height(last);
    let has_ended = pyext::rstrip(&last.text).ends_with(['.', '。', '!', '?', '！', '？']);
    (lines.len() >= 2 && (0.45 * em..=4.0 * em).contains(&indent) && !has_ended).then_some(last)
}

/// Where references that began on an earlier page end in a column.
fn continued_bottom(members: &[&Line], page: &Page, (left, right): (f64, f64), tail: Option<&Line>) -> Option<f64> {
    let (top, floor) = (0.055 * page.size[1], 0.94 * page.size[1]);
    let is_stop = |l: &&&Line| top <= l.bbox[1] && (l.starts_caption || is_heading(&l.text) || is_section(l));
    let is_visual = |b: &&Block| {
        matches!(b.kind, Kind::Image | Kind::Table | Kind::Code | Kind::Equation)
            && top <= b.bbox[1]
            && b.bbox[1] < floor
            && right.min(b.bbox[2]) - left.max(b.bbox[0]) >= 0.35 * (right - left)
    };
    let stops = members.iter().filter(is_stop).map(|l| l.bbox[1]);
    let stops = stops.chain(page.blocks.iter().filter(is_visual).map(|b| b.bbox[1]));
    let limit = stops.fold(floor, f64::min);
    let y = |l: &Line| geom::center_y(&l.bbox);
    let is_text =
        |l: &&Line| l.is_upright() && top <= y(l) && y(l) < limit && !is_marginal(l) && !l.is(Kind::PageFootnote);
    let mut lines: Vec<&Line> = members.iter().copied().filter(is_text).collect();
    lines.sort_by(|a, b| geom::order(y(a), y(b)).then(geom::order(a.bbox[0], b.bbox[0])));
    let em = geom::median(lines.iter().map(|l| height(l)));
    let mut rows: Vec<Vec<&Line>> = Vec::new();
    for line in &lines {
        match rows.last_mut().filter(|row| y(line) - y(row[0]) <= 0.5 * em) {
            Some(row) => row.push(line),
            None => rows.push(vec![line]),
        }
    }
    rows.iter_mut().for_each(|row| row.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0])));
    let bottom_of = |row: &[&Line]| geom::largest(row.iter().map(|l| l.bbox[3])).unwrap_or(0.0);
    let text_of =
        |row: &Vec<&Line>| pyext::strip(&row.iter().map(|l| &*l.text).collect::<Vec<_>>().join(" ")).to_owned();
    let texts: Vec<String> = rows.iter().map(text_of).collect();
    let year = re!(r"(?:(?:^|[.,;])\s*(?:18|19|20)\d{2}[a-z]?\s*[.,;)]|\((?:18|19|20)\d{2}[a-z]?\))");
    let years: Vec<usize> = (0..texts.len()).filter(|i| year.is_match(&texts[*i])).collect();
    let has_author = |text: &str| re!(AUTHOR).is_match(text);
    if let [first, second, ..] = years[..] {
        let has_name = has_author(&texts[0])
            || re!(r"^(?:and\s+)?[A-ZÀ-Þ][^\W\d_]+\s+[A-ZÀ-Þ][^\W\d_]+").is_match(&texts[0])
            || re!(AUTHOR_DATE).is_match(&texts[0]);
        let has_link = || {
            re!(r"(?i)https?://|\bdoi\s*:|\barxiv\s*:").is_match(&texts[..=first].join(" "))
                && texts[first + 1..=second]
                    .iter()
                    .any(|text| number(text).is_some_and(|number| has_author(&text[number.end..])))
        };
        let is_near = |i: usize| rows[i][0].bbox[1] - bottom_of(&rows[i - 1]) <= 2.5 * em;
        if (has_name || has_link()) && (1..=first).all(is_near) {
            return Some(limit);
        }
    }
    let edge = geom::smallest(lines.iter().map(|l| l.bbox[0]))?;
    let mut bottom: Option<f64> = None;
    for (row, text) in rows.iter().zip(&texts) {
        let first = row[0];
        let starts = has_author(text) || re!(AUTHOR_DATE).is_match(text);
        let indent = (first.bbox[0] - edge) / em;
        let continues = match (bottom, tail) {
            (Some(bottom), _) => 0.45 < indent && indent <= 4.0 && first.bbox[1] - bottom <= 1.6 * em,
            (None, Some(tail)) => {
                (first.bbox[0] - tail.bbox[0]).abs() <= 0.5 * em
                    && first.font == tail.font
                    && (0.85 * em..=1.15 * em).contains(&height(tail))
                    && text.chars().next().is_some_and(|c| pyext::is_lower(c) || pyext::is_digit(c))
            }
            (None, None) => false,
        };
        if !starts && !continues {
            return bottom;
        }
        bottom = Some(bottom_of(row));
    }
    Some(limit)
}

/// Finds the references of a document.
pub fn mark(pages: &mut [Page]) {
    let (mut is_open, mut is_numbered) = (false, false);
    for index in 0..pages.len() {
        let page = &mut pages[index];
        let page_height = page.size[1];
        let (top, floor) = (0.055 * page_height, 0.94 * page_height);
        let headings: BTreeSet<i64> = page.lines().iter().filter(|l| is_heading(&l.text)).map(|l| l.source).collect();
        let numbered = numbered_regions(page, is_numbered || !headings.is_empty());
        if let Some(last) = numbered.last() {
            is_open = last[3] == floor;
            is_numbered = is_open;
            page.references.are_numbered = true;
            page.references.regions.extend(numbered);
            for id in &page.ids {
                let line = &mut page.lines[*id];
                if headings.contains(&line.source) {
                    line.kind = Some(Kind::ParagraphTitle);
                    line.is_structural_title = true;
                }
            }
            if !headings.is_empty() {
                release(&mut page.footnotes, &headings);
            }
            continue;
        }
        is_open &= !is_numbered;
        is_numbered = false;
        if !is_open && headings.is_empty() {
            let regions = author_year_regions(page);
            page.references.regions.extend(regions);
            continue;
        }
        let page = &pages[index];
        let lines = page.lines();
        let layout = Layout::new(&page.lines, &page.ids, page.size, 0, &page.all_boxes());
        let mut lanes = corridors(&layout);
        let mut is_inherited = is_open && !page.references.has_header;
        let mut tail = index.checked_sub(1).filter(|_| is_inherited).and_then(|before| unfinished(&pages[before]));
        if is_inherited && lanes.is_empty() {
            lanes.push((0.0, page.size[0]));
        }
        let mut regions = Vec::new();
        for (left, right) in lanes {
            let mut members: Vec<&Line> =
                lines.iter().copied().filter(|l| left <= middle_x(l) && middle_x(l) < right).collect();
            members.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
            if is_open && is_inherited {
                let bottom = continued_bottom(&members, page, (left, right), tail.take());
                regions.extend(bottom.map(|bottom| [left, top, right, bottom]));
                is_open = bottom == Some(floor);
                if !members.iter().any(|l| headings.contains(&l.source)) {
                    continue;
                }
                is_open = false;
            }
            let mut start = is_open.then_some(top);
            for line in members {
                let y = line.bbox[1];
                let is_start = headings.contains(&line.source);
                if !is_start && !(is_open && (re!(APPENDIX).is_match(&line.text) || is_section(line))) {
                    continue;
                }
                regions.extend(start.filter(|start| y > *start).map(|start| [left, start, right, y]));
                start = is_start.then_some(line.bbox[3]);
                is_open = is_start;
                is_inherited &= !is_start;
            }
            regions.extend(start.filter(|start| *start < floor).map(|start| [left, start, right, floor]));
        }
        pages[index].references.regions.extend(regions);
    }
}

/// Takes lines out of the footnotes.
fn release(footnotes: &mut Vec<BTreeSet<i64>>, sources: &BTreeSet<i64>) {
    footnotes.iter_mut().for_each(|note| note.retain(|source| !sources.contains(source)));
    footnotes.retain(|note| !note.is_empty());
}

/// Groups the lines of each reference.
pub fn group(lines: &mut Lines, ids: &[Id], references: &References, footnotes: &mut Vec<BTreeSet<i64>>) {
    let is_numbered = references.are_numbered;
    let mut group = 0;
    for region in &references.regions {
        let y = |l: &Line| geom::center_y(&l.bbox);
        let is_member = |id: &&Id| {
            let l = &lines[**id];
            l.is_upright()
                && region[0] <= middle_x(l)
                && middle_x(l) < region[2]
                && (region[1]..=region[3]).contains(&y(l))
                && !is_marginal(l)
                && !l.is(Kind::DocTitle)
                && if is_numbered {
                    geom::width(&l.bbox) <= 1.15 * geom::width(region) && re!(r"[^\W_]").is_match(&l.text)
                } else {
                    !l.is(Kind::PageFootnote)
                }
        };
        let mut members: Vec<Id> = ids.iter().filter(is_member).copied().collect();
        if members.len() < if is_numbered { 1 } else { 3 } {
            continue;
        }
        let em = geom::median(members.iter().map(|id| height(&lines[*id])));
        let left = geom::smallest(members.iter().map(|id| lines[*id].bbox[0])).unwrap_or(0.0);
        members.sort_by(|a, b| {
            let (a, b) = (&lines[*a], &lines[*b]);
            geom::order(y(a), y(b)).then(geom::order(a.bbox[0], b.bbox[0]))
        });
        // What follows the references: the authors, notes of the publisher.
        let is_after = |id: &&Id| {
            let text = &lines[**id].text;
            re!(r"[(（]\s*\d{4}\s*[—–-]").is_match(text) && re!(r"(?i)研究|博士|本科|教授|research|born").is_match(text)
                || re!(r"(?i)^(?:publisher[’']s\s+note|author\s+(?:information|contributions)|competing\s+interests)\b")
                    .is_match(pyext::strip(text))
                || re!(r"^\s*[［\[]?\s*(?:责任编辑|编者|编辑说明)\s*[:：]").is_match(text)
        };
        if let Some(end) = geom::smallest(members.iter().filter(is_after).map(|id| lines[*id].bbox[1])) {
            members.retain(|id| lines[*id].bbox[1] < end);
        }
        let indent = |id: &Id| lines[*id].bbox[0] - left;
        if !members.iter().any(|id| indent(id).abs() <= 0.5 * em) {
            continue;
        }
        let has_numbers = is_numbered && members.iter().any(|id| references.starts_entry(&lines[*id].text));
        let indented = members.iter().filter(|id| 0.5 * em < indent(id) && indent(id) < 4.0 * em).count();
        if !has_numbers && indented < 2 {
            continue;
        }
        let mut rows: Vec<Vec<Id>> = Vec::new();
        for id in &members {
            let center = |row: &[Id]| geom::median(row.iter().map(|id| y(&lines[*id])));
            match rows.last_mut().filter(|row| (y(&lines[*id]) - center(row)).abs() < 0.6 * em) {
                Some(row) => row.push(*id),
                None => rows.push(vec![*id]),
            }
        }
        for (i, mut row) in rows.into_iter().enumerate() {
            row.sort_by(|a, b| geom::order(lines[*a].bbox[0], lines[*b].bbox[0]));
            let first = &lines[row[0]];
            let starts = references.starts_entry(&first.text) || !has_numbers && first.bbox[0] - left <= 0.5 * em;
            group += i64::from(i == 0 || starts);
            for id in row {
                let line = &mut lines[id];
                line.paragraph = Some(group);
                if has_numbers {
                    line.reference_start = Some(starts);
                }
                line.kind = None;
                line.cannot_be_title = true;
            }
        }
        release(footnotes, &members.iter().map(|id| lines[*id].source).collect());
    }
}

/// The text of lines that may stand in any order.
pub fn text_of_members(members: &[&Line]) -> String {
    let mut unique: Vec<&Line> = Vec::new();
    for line in members {
        match unique.iter_mut().find(|other| other.source == line.source) {
            Some(other) => *other = line,
            None => unique.push(line),
        }
    }
    let y = |l: &Line| geom::center_y(&l.ink_or_box());
    unique.sort_by(|a, b| geom::order(y(a), y(b)).then(geom::order(a.bbox[0], b.bbox[0])));
    let mut rows: Vec<Vec<&Line>> = Vec::new();
    for line in unique {
        let is_in = |row: &&mut Vec<&Line>| {
            let em = scale(line, &line.ink_or_box()).max(geom::median(row.iter().map(|l| height(l))));
            (y(line) - geom::median(row.iter().map(|l| y(l)))).abs() <= 0.55 * em
        };
        match rows.last_mut().filter(is_in) {
            Some(row) => row.push(line),
            None => rows.push(vec![line]),
        }
    }
    let text_of = |mut row: Vec<&Line>| {
        row.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        let mut text = row[0].text.clone();
        for w in row.windows(2) {
            let is_mark = re!(r"^\[\d+\]").is_match(&w[1].text)
                && w[0].text.chars().next_back().is_some_and(pyext::is_alnum)
                && w[0].bbox[2] >= w[1].bbox[0];
            if is_mark {
                text.push_str(&w[1].text);
            } else {
                text = join::raw_lines([&*text, &w[1].text]);
            }
        }
        text
    };
    let texts: Vec<String> = rows.into_iter().map(text_of).collect();
    join::raw_lines(texts.iter().map(String::as_str))
}

/// The same, unless it differs from what is known only by spaces.
pub(crate) fn text_like(members: &[&Line], known: String) -> String {
    let text = text_of_members(members);
    let compact = |text: &str| re!(r"\s+").sub("", text).into_owned();
    if !known.is_empty() && compact(&known) == compact(&text) { known } else { text }
}

/// Orders the columns of text above the references.
pub fn order_body_above(lines: &Lines, blocks: Vec<Block>, page: &Page) -> Vec<Block> {
    let top = geom::smallest(page.references.regions.iter().map(|region| region[1]));
    let Some(top) = top.filter(|_| page.references.are_numbered) else { return blocks };
    let is_body = |i: &usize| {
        let b = &blocks[*i];
        b.kind == Kind::Text
            && b.bbox[3] < top
            && !b.lines.is_empty()
            && b.place.group.is_none()
            && geom::width(&b.bbox) >= 3.0 * geom::median(lines.view(&b.lines).iter().map(|l| height(l)))
    };
    let body: Vec<usize> = (0..blocks.len()).filter(is_body).collect();
    if body.len() < 4 {
        return blocks;
    }
    let ids: Vec<Id> = body.iter().flat_map(|i| blocks[*i].lines.iter().copied()).collect();
    let layout = Layout::new(lines, &ids, page.size, 0, &[]);
    if layout.lanes.len() < 2 {
        return blocks;
    }
    let lane = |i: &usize| layout.corridor(&blocks[*i].bbox).filter(|lane| *lane != (0.0, layout.width));
    let Some(lanes) = body.iter().map(|i| Some((lane(i)?.0, *i))).collect::<Option<Vec<_>>>() else { return blocks };
    let is_other = |b: &Block| matches!(b.kind, Kind::Image | Kind::Table | Kind::Equation | Kind::ParagraphTitle);
    if blocks[body[0]..=body[body.len() - 1]].iter().any(is_other) {
        return blocks;
    }
    let mut ordered = lanes;
    ordered.sort_by(|a, b| geom::order(a.0, b.0).then_with(|| geom::order(blocks[a.1].bbox[1], blocks[b.1].bbox[1])));
    let mut places: Vec<usize> = (0..blocks.len()).collect();
    for (place, (_, i)) in body.iter().zip(ordered) {
        places[*place] = i;
    }
    let mut slots: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    places.into_iter().filter_map(|i| slots[i].take()).collect()
}

/// Groups the lines with the affiliations of the authors on the first page.
pub fn group_affiliations(lines: &mut Lines, ids: &[Id], size: Size) {
    let tops = |test: &dyn Fn(&Line) -> bool| {
        geom::smallest(lines.view(ids).into_iter().filter(|l| test(l)).map(|l| l.bbox[1]))
    };
    let end = tops(&|l| roles::section(&l.text) == Some(roles::Section::Abstract))
        .or_else(|| tops(&|l| re!(r"(?i)^\s*[（(]?(?:received|accepted|published)\b").is_match(&l.text)));
    let Some(end) = end else { return };
    let is_candidate = |id: &&Id| {
        let l = &lines[**id];
        0.12 * size[1] <= l.bbox[1] && l.bbox[1] < end && l.is_upright()
    };
    let mut candidates: Vec<Id> = ids.iter().filter(is_candidate).copied().collect();
    let marker = |id: &Id| {
        let l = &lines[*id];
        let found = re!(r"^\s*(\d{1,2})\s+\D").captures(&l.text)?;
        Some((*id, pyext::parse_int(found.get(1)?.as_str())?))
    };
    let markers: Vec<(Id, i64)> = candidates.iter().filter_map(marker).collect();
    let Some(top) = geom::smallest(markers.iter().map(|(id, _)| lines[*id].bbox[1])) else { return };
    let is_institution = |id: &Id| {
        let text = &lines[*id].text;
        re!(r"(?i)university|institute|department|laboratory|centre|center|大学|学院|研究所|实验室|医院").is_match(text)
            || roles::field(text) == Some(roles::Field::Contact)
    };
    if !candidates.iter().any(is_institution) {
        return;
    }
    let left = geom::median(markers.iter().map(|(id, _)| lines[*id].bbox[0]));
    let mut numbers: BTreeMap<i64, i64> = markers.iter().map(|(id, number)| (lines[*id].source, *number)).collect();
    for line in lines.view(&candidates) {
        let text = pyext::strip(&line.text);
        if re!(r"^\d{1,2}\Z").is_match(text)
            && (line.bbox[0] - left).abs() < line.height
            && let Some(number) = pyext::parse_int(text)
        {
            numbers.insert(line.source, number);
        }
    }
    candidates.sort_by(|a, b| {
        let (a, b) = (&lines[*a], &lines[*b]);
        let y = |l: &Line| geom::center_y(&l.ink_or_box());
        geom::order(y(a), y(b)).then(geom::order(a.bbox[0], b.bbox[0]))
    });
    let mut group = None;
    let mut previous: Option<(f64, f64)> = None;
    for id in candidates {
        let line = &mut lines[id];
        if line.bbox[1] < top {
            continue;
        }
        if let Some(number) = numbers.get(&line.source) {
            group = Some(-number);
        } else if previous.is_some_and(|(bottom, em)| line.bbox[1] - bottom > 1.5 * line.height.max(em)) {
            group = None;
        }
        if re!(r"(?i)^(?:received|accepted|date|draft)\b").is_match(&line.text) {
            group = None;
        }
        if group.is_some() {
            line.paragraph = group;
            line.kind = None;
            line.cannot_be_title = true;
        }
        previous = Some((line.bbox[3], line.height));
    }
}

/// Whether the second block goes on with the text of the first.
fn continues(lines: &Lines, first: &Block, second: &Block) -> bool {
    let (a, b) = (&first.bbox, &second.bbox);
    let rows = lines.view(&first.lines);
    let em = geom::median(rows.iter().map(|l| height(l)));
    let text = pyext::rstrip(&first.content);
    let gap = b[1] - a[3];
    let starts_lower = second.content.chars().next().is_some_and(pyext::is_lower);
    let is_free = !second.place.breaks.is_protected;
    let goes_on = text.ends_with('-') && starts_lower || re!(r"^[•●▪]").is_match(text) && text.ends_with([':', '：']);
    if goes_on && (0.0..=1.5 * em).contains(&gap) {
        return true;
    }
    if is_free
        && re!(r"^\d{1,2}[.]\s").is_match(text)
        && (0.5 * em..=4.0 * em).contains(&(b[0] - a[0]))
        && (0.0..=em).contains(&gap)
    {
        return true;
    }
    let has_formulas = !first.math.is_empty() || first.in_formula || rows.iter().any(|l| l.in_formula_paragraph);
    if is_free
        && has_formulas
        && starts_lower
        && !re!(r"[.!?。！？]$").is_match(text)
        && (a[0] - b[0]).abs() <= em
        && (-em..=em).contains(&gap)
    {
        return true;
    }
    let is_aligned = second.in_formula
        && is_free
        && (a[0] - b[0]).abs() <= 0.5 * em
        && (a[2] - b[2]).abs() <= 0.5 * em
        && text.chars().next_back().is_some_and(pyext::is_alpha);
    let Some(last) = geom::first_max(rows, |l| l.ink_or_box()[1]).filter(|_| is_aligned) else { return false };
    let Some(end) = last.ink else { return false };
    lines.view(&second.lines).iter().any(|row| {
        row.ink.is_some_and(|ink| {
            (ink[0] - a[0]).abs() <= 0.5 * em
                && (end[2] - a[2]).abs() <= 0.5 * em
                && (0.0..=0.5 * em).contains(&(ink[1] - end[3]))
        }) && second.content.starts_with(&row.text)
            && row.text.chars().any(|c| pyext::category(c) == "Sm")
    })
}

/// Whether two blocks that lie over each other are one.
fn are_one(lines: &Lines, layouts: &BTreeMap<i32, Layout>, first: &Block, second: &Block, size: Size) -> bool {
    let (a, b) = (&first.bbox, &second.bbox);
    let later = if b[1] >= a[1] { second } else { first };
    let breaks = later.place.breaks;
    if breaks.by_shape || (breaks.is_explicit || breaks.by_rule) && first.place.rows.is_disjoint(&second.place.rows) {
        return false;
    }
    let is_next = continues(lines, first, second);
    let is_prefix = || {
        let em = geom::median(lines.view(&first.lines).iter().map(|l| height(l)));
        let is_first = geom::width(a) <= geom::width(b);
        let (narrow, host) = if is_first { (first, second) } else { (second, first) };
        let (n, h) = (&narrow.bbox, &host.bbox);
        narrow.lines.len() == 1
            && re!(r"^[^\W\d_]{1,2}\Z").is_match(pyext::strip(&narrow.content))
            && geom::width(n) <= 1.5 * em
            && (0.0..=1.5 * em).contains(&(h[0] - n[2]))
            && (h[1]..=h[3]).contains(&geom::center_y(n))
            && host.fonts.len() >= 2
    };
    if !is_next && a[3].min(b[3]) <= a[1].max(b[1])
        || geom::overlap_x(a, b) < 0.75 && !is_prefix()
        || first.place.group != second.place.group
    {
        return false;
    }
    if is_next {
        return true;
    }
    if first.place.hanging != second.place.hanging {
        return false;
    }
    let others = lines.view(&second.lines);
    lines.view(&first.lines).iter().any(|a| {
        others.iter().filter(|b| a.angle == b.angle).any(|b| {
            let (x, y) = (a.ink_or_box(), b.ink_or_box());
            let em = scale(a, &x).max(scale(b, &y));
            let upright = |b: &BBox| geom::upright(b, size, a.angle);
            let gap = (x[0] - y[2]).max(y[0] - x[2]);
            let is_across = || layouts.get(&a.angle).is_some_and(|l| l.separates(&upright(&x), &upright(&y)));
            geom::overlap_y(&x, &y) >= 0.25 && gap.max(0.0) <= 5.0 * em && !(gap > 0.5 * em && is_across())
        })
    })
}

/// Joins the parts of references, and blocks that lie over each other.
pub fn join_members(lines: &Lines, mut blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let all: Vec<Id> = blocks.iter().flat_map(|b| b.lines.iter().copied()).collect();
    let angles: BTreeSet<i32> = all.iter().map(|id| lines[*id].angle).collect();
    let layouts: BTreeMap<i32, Layout> =
        angles.into_iter().map(|angle| (angle, Layout::new(lines, &all, size, angle, &[]))).collect();
    let mut groups: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, block) in blocks.iter().enumerate() {
        if let Some(group) = block.place.group {
            groups.entry(group).or_default().push(i);
        }
    }
    let mut used = BTreeSet::new();
    for members in groups.into_values() {
        let mut block = join_blocks(&blocks, &members, false);
        block.content = text_like(&lines.view(&block.lines), std::mem::take(&mut block.content));
        blocks[members[0]] = block;
        used.extend(members[1..].iter().copied());
    }
    let mut index = 0;
    blocks.retain(|_| {
        index += 1;
        !used.contains(&(index - 1))
    });
    loop {
        let is_text = |i: &usize| blocks[*i].kind == Kind::Text && !blocks[*i].lines.is_empty();
        let texts: Vec<usize> = (0..blocks.len()).filter(is_text).collect();
        let mut pairs = texts.iter().enumerate().flat_map(|(at, i)| texts[at + 1..].iter().map(move |j| (*i, *j)));
        let found = pairs.find(|(i, j)| are_one(lines, &layouts, &blocks[*i], &blocks[*j], size));
        let Some((i, j)) = found else { return blocks };
        let mut block = join_blocks(&blocks, &[i, j], false);
        let widths = [geom::width(&blocks[i].bbox), geom::width(&blocks[j].bbox)];
        let heights = || lines.view(&block.lines).into_iter().map(height);
        let (low, high) = (geom::smallest(heights()), geom::largest(heights()));
        block.in_formula |= widths[0].min(widths[1]) < 0.4 * widths[0].max(widths[1])
            && low.zip(high).is_some_and(|(low, high)| low < 0.85 * high);
        block.content = text_like(&lines.view(&block.lines), std::mem::take(&mut block.content));
        blocks[i] = block;
        blocks.remove(j);
    }
}
