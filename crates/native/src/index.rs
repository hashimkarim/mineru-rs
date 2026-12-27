//! Tables of contents: the port of `index_blocks.py`.

use std::collections::BTreeSet;

use pyext::re;

use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::lanes;
use crate::model::{Id, Item, Kind, Line, Lines};

const LEAST_ROWS: usize = 5;

/// What a table of contents needs to be recognized.
#[derive(Clone, Copy, Debug, Default)]
pub struct Needs {
    pub heading: bool,
    /// A heading that says "Contents".
    pub explicit_heading: bool,
}

#[derive(Clone, Debug)]
struct Entry {
    members: Vec<Item>,
    bbox: BBox,
    content: String,
    ends_in_number: bool,
}

fn ends_in_number(content: &str) -> bool {
    re!(r"(?<![A-Za-z0-9０-９])(?:[0-9０-９]+|[ivxlcdmIVXLCDM]+)[\s.。．、,，;；:：)）\]】]*$")
        .is_match(pyext::rstrip(content))
}

fn is_heading(text: &str) -> bool {
    re!(r"(?i)^(?:(?:table\s+of\s+)?contents|目\s*录)\Z").is_match(pyext::strip(text))
}

fn line_height(line: &Line, bbox: &BBox) -> f64 {
    let height = lanes::scale(line, bbox);
    if !re!(r"(?:[.．·]\s*){3,}").is_match(&line.text) {
        return height;
    }
    // Leaders of dots make a line look lower than its letters are.
    let letters = line.chars.iter().filter(|c| pyext::all(&c.text, pyext::is_alnum));
    let heights = letters.map(|c| geom::height(&geom::upright(&c.bbox, [1.0, 1.0], line.angle)));
    let heights: Vec<f64> = heights.filter(|h| *h > 0.0).collect();
    if heights.is_empty() { height } else { height.max(geom::median(heights)) }
}

fn text_of(lines: &Lines, members: &[Item]) -> String {
    members.iter().map(|(id, _)| pyext::strip(&lines[*id].text)).collect::<Vec<_>>().join(" ")
}

impl Entry {
    fn new(lines: &Lines, members: Vec<Item>) -> Option<Self> {
        let bbox = geom::hull(members.iter().map(|(_, b)| b))?;
        let content = text_of(lines, &members);
        Some(Self { bbox, ends_in_number: ends_in_number(&content), content, members })
    }

    fn em(&self, lines: &Lines) -> f64 {
        geom::median(self.members.iter().map(|(id, b)| line_height(&lines[*id], b)))
    }

    fn first<'a>(&self, lines: &'a Lines) -> &'a Line {
        &lines[self.members[0].0]
    }

    fn has_sidecar(&self, width: f64, height: f64) -> bool {
        let last = &self.members[self.members.len() - 1].1;
        self.members.len() >= 2 && last[0] >= 0.75 * width && geom::width(last) <= (0.12 * width).max(4.0 * height)
    }
}

/// The rows of the page with this angle, as far as their lines have no role.
fn entries(lines: &Lines, ids: &[Id], size: Size, angle: i32) -> Vec<Entry> {
    let mut groups: Vec<((bool, i64), Vec<Item>)> = Vec::new();
    for id in ids {
        let line = &lines[*id];
        if line.angle != angle || line.kind.is_some() {
            continue;
        }
        let bbox = geom::upright(&line.bbox, size, angle);
        if geom::height(&bbox) > 1.7 * line_height(line, &bbox) {
            continue;
        }
        let key = (line.row.is_some(), line.row.unwrap_or(line.source));
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, members)) => members.push((*id, bbox)),
            None => groups.push((key, vec![(*id, bbox)])),
        }
    }
    let entry = |(_, mut members): (_, Vec<Item>)| {
        members.sort_by(|a, b| {
            let (first, second) = (&lines[a.0], &lines[b.0]);
            geom::order(a.1[0], b.1[0]).then((first.run, first.source).cmp(&(second.run, second.source)))
        });
        let texts = members.iter().map(|(id, _)| pyext::strip(&lines[*id].text)).filter(|t| !t.is_empty());
        let content = texts.collect::<Vec<_>>().join(" ");
        let bbox = geom::hull(members.iter().map(|(_, b)| b))?;
        (!content.is_empty()).then(|| Entry { bbox, ends_in_number: ends_in_number(&content), content, members })
    };
    let mut rows: Vec<Entry> = groups.into_iter().filter_map(entry).collect();
    let source = |row: &Entry| row.members.iter().map(|(id, _)| lines[*id].source).min();
    rows.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox).then_with(|| source(a).cmp(&source(b))));
    let mut output: Vec<Entry> = Vec::new();
    for row in rows {
        if let Some(previous) = output.last_mut() {
            let em = geom::height(&previous.bbox).max(geom::height(&row.bbox));
            if (geom::center_y(&row.bbox) - geom::center_y(&previous.bbox)).abs() <= 0.35 * em
                && (row.bbox[0] >= previous.bbox[2] || previous.bbox[0] >= row.bbox[2])
            {
                previous.members.extend(row.members);
                previous.members.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
                previous.bbox = geom::union(&previous.bbox, &row.bbox);
                previous.content = text_of(lines, &previous.members);
                previous.ends_in_number = ends_in_number(&previous.content);
                continue;
            }
        }
        output.push(row);
    }
    output
}

/// Contents without page numbers, whose entries are counted from 1: the place
/// of the heading and the entries.
fn numbered(lines: &Lines, rows: &[Entry]) -> Vec<(usize, Vec<Entry>)> {
    let start = re!(r"^(\d+)[.)]\s*(\S.+)$");
    let parts = |text: &str| {
        let found = start.captures(text)?;
        Some((pyext::parse_int(found.get(1)?.as_str())?, found.get(2)?.as_str().to_string()))
    };
    let mut output = Vec::new();
    for (at, pair) in rows.windows(2).enumerate() {
        let (heading, first) = (&pair[0], &pair[1]);
        if !is_heading(&heading.content) {
            continue;
        }
        let em = first.em(lines);
        let font = &first.first(lines).font;
        if parts(&first.content).is_none_or(|(number, _)| number != 1)
            || em <= 0.0
            || font.is_none()
            || !(0.0..=6.0 * em).contains(&(first.bbox[1] - heading.bbox[3]))
            || !(1.1..=3.0).contains(&(heading.em(lines) / em))
        {
            continue;
        }
        let mut found: Vec<Entry> = Vec::new();
        for row in &rows[at + 1..] {
            if re!(r"^\d+\Z").is_match(&row.content) && row.em(lines) < 0.5 * em {
                continue;
            }
            let Some((number, title)) = parts(&row.content) else { break };
            let is_apart = |last: &Entry| {
                !(0.8 * em..=3.0 * em).contains(&(geom::center_y(&row.bbox) - geom::center_y(&last.bbox)))
            };
            if number != found.len() as i64 + 1
                || row.ends_in_number
                || re!(r"[A-Za-z]+").count(&title) > 14
                || re!(r"[\u4e00-\u9fff]").count(&title) > 50
                || re!(r"[.!?。！？]\s*$").is_match(&title)
                || !(0.9..=1.1).contains(&(row.em(lines) / em))
                || row.members.iter().any(|(id, _)| lines[*id].font != *font)
                || (row.bbox[0] - first.bbox[0]).abs() > 0.5 * em
                || found.last().is_some_and(is_apart)
            {
                break;
            }
            found.push(row.clone());
        }
        if found.len() >= LEAST_ROWS {
            output.push((at, found));
        }
    }
    output
}

/// Parts the rows where there is a gap or a heading.
fn bands(lines: &Lines, rows: &[Entry]) -> Vec<std::ops::Range<usize>> {
    let tallest = |row: &Entry| geom::largest(row.members.iter().map(|(id, _)| line_height(&lines[*id], &row.bbox)));
    let height = geom::median(rows.iter().filter_map(tallest));
    let most = 3.25 * height.max(0.1);
    let mut output: Vec<std::ops::Range<usize>> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let goes_on =
            i > 0 && !is_heading(&row.content) && geom::center_y(&row.bbox) - geom::center_y(&rows[i - 1].bbox) <= most;
        match output.last_mut() {
            Some(band) if goes_on => band.end = i + 1,
            _ => output.push(i..i + 1),
        }
    }
    output
}

/// Leaves out what stands before the first and after the last entry with a
/// page number.
fn trim(rows: &[Entry], band: std::ops::Range<usize>) -> std::ops::Range<usize> {
    let (mut start, mut end) = (band.start, band.end);
    while start < end && !rows[start].ends_in_number {
        start += 1;
    }
    let is_loose = |row: &Entry| !row.ends_in_number || re!(r"^[\d\sivxlcdmIVXLCDM]+\Z").is_match(&row.content);
    while end > start && is_loose(&rows[end - 1]) {
        end -= 1;
    }
    start..end
}

fn is_stable(rows: &[Entry], width: f64, has_heading: bool) -> bool {
    if rows.len() < LEAST_ROWS || width <= 0.0 {
        return false;
    }
    let count = rows.len() as f64;
    let share = |test: &dyn Fn(&Entry) -> bool| rows.iter().filter(|r| test(r)).count() as f64 / count;
    if !has_heading {
        let numbers = re!(r"(?<!\S)[(（]?[+-]?\d[\d,]*(?:\.\d+)?[)）]?(?!\S)");
        let numeric = rows.iter().filter(|r| numbers.count(&r.content) >= 3).count();
        if numeric as f64 >= (0.5 * count).max(3.0) {
            return false;
        }
    }
    let numbered: Vec<&Entry> = rows.iter().filter(|r| r.ends_in_number).collect();
    if (numbered.len() as f64) < (0.7 * count).ceil().max(4.0) {
        return false;
    }
    let height = geom::median(rows.iter().map(|r| geom::height(&r.bbox).max(0.1)));
    let right = geom::median(numbered.iter().map(|r| r.bbox[2]));
    let slack = (1.5 * height).max(0.02 * width);
    let aligned = numbered.iter().filter(|r| (r.bbox[2] - right).abs() <= slack).count() as f64;
    let (least_right, least_width) = if has_heading { (0.5, 0.4) } else { (0.75, 0.55) };
    if right < least_right * width || aligned / (numbered.len() as f64) < 0.7 {
        return false;
    }
    if share(&|r| geom::width(&r.bbox) >= least_width * width) < 0.7
        && rows.iter().filter(|r| r.has_sidecar(width, height)).count() < 2
        || share(&|r| r.bbox[0] <= 0.3 * width) < 0.7
    {
        return false;
    }
    let pitches: Vec<f64> = rows.windows(2).map(|w| geom::center_y(&w[1].bbox) - geom::center_y(&w[0].bbox)).collect();
    if pitches.iter().any(|p| *p <= 0.0) {
        return false;
    }
    let usual = geom::median(pitches.iter().copied());
    let regular = pitches.iter().filter(|p| (0.55 * usual..=1.75 * usual).contains(p)).count();
    regular as f64 / pitches.len() as f64 >= 0.7
}

/// The row before the entries, if it is their heading.
fn heading_of(rows: &[Entry], band: &std::ops::Range<usize>, width: f64) -> Option<usize> {
    let at = band.start.checked_sub(1).filter(|_| !band.is_empty())?;
    let heading = &rows[at];
    let is_explicit = is_heading(&heading.content);
    let height = geom::median(rows[band.clone()].iter().map(|r| geom::height(&r.bbox).max(0.1)));
    let is_centered = (geom::center_x(&heading.bbox) - 0.5 * width).abs() <= 0.15 * width;
    let pitch = geom::center_y(&rows[band.start].bbox) - geom::center_y(&heading.bbox);
    let most = if is_explicit { 12.0 } else { 5.0 };
    let fits = !heading.ends_in_number
        && geom::width(&heading.bbox) <= 0.4 * width
        && (is_centered || is_explicit)
        && (1.25 * height..=most * height).contains(&pitch);
    fits.then_some(at)
}

/// Takes in "Part I" before the first entry if other such rows follow.
fn with_section(lines: &Lines, rows: &[Entry], band: std::ops::Range<usize>) -> std::ops::Range<usize> {
    let marker = re!(r"(?i)^(?:part|chapter|section|book|volume|vol\.)\s+(?:[IVXLCDM]+|\d+)[.：:\s]");
    if band.is_empty() || band.start == 0 {
        return band;
    }
    let previous = &rows[band.start - 1];
    let font = &previous.first(lines).font;
    let em = previous.em(lines);
    if previous.ends_in_number
        || !marker.is_match(&previous.content)
        || font.is_none()
        || em <= 0.0
        || !(0.25 * em..=3.0 * em).contains(&(rows[band.start].bbox[1] - previous.bbox[3]))
    {
        return band;
    }
    let is_peer = |row: &&Entry| {
        !row.ends_in_number
            && marker.is_match(&row.content)
            && row.first(lines).font == *font
            && (0.9..=1.1).contains(&(row.em(lines) / em))
            && (row.bbox[0] - previous.bbox[0]).abs() <= 0.5 * em
    };
    if rows[band.clone()].iter().filter(is_peer).count() >= 2 { band.start - 1..band.end } else { band }
}

/// Joins the second line of an entry's label to it.
fn join_labels(lines: &Lines, rows: &[Entry]) -> Vec<Entry> {
    let mut output: Vec<Entry> = Vec::new();
    for row in rows {
        if let Some(previous) = output.last_mut() {
            let em = previous.em(lines);
            let last = previous.members[previous.members.len() - 1];
            let font = &previous.first(lines).font;
            if previous.ends_in_number
                && !row.ends_in_number
                && previous.members.len() >= 2
                && re!(r"^[\d０-９ivxlcdmIVXLCDM]+\Z").is_match(pyext::strip(&lines[last.0].text))
                && last.1[0] > previous.bbox[0] + 8.0 * em
                && !re!(r"(?i)^(?:part|chapter|section|\d+[.)])\b").is_match(&row.content)
                && font.is_some()
                && row.members.iter().all(|(id, _)| lines[*id].font == *font)
                && (0.9..=1.1).contains(&(row.em(lines) / em))
                && (row.bbox[0] - previous.bbox[0]).abs() <= 0.5 * em
                && (-0.25 * em..=0.75 * em).contains(&(row.bbox[1] - previous.bbox[3]))
                && row.bbox[2] < last.1[0] - em
            {
                let mut members = previous.members.clone();
                members.pop();
                members.extend(&row.members);
                members.push(last);
                if let Some(joined) = Entry::new(lines, members) {
                    *previous = Entry { ends_in_number: true, ..joined };
                }
                continue;
            }
        }
        output.push(row.clone());
    }
    output
}

/// Gives the lines of these rows their role and makes a block of them.
fn claim(lines: &mut Lines, rows: &[Entry], heading: Option<&Entry>, angle: i32, size: Size) -> Option<Block> {
    for (id, _) in heading.iter().flat_map(|row| &row.members) {
        lines[*id].kind = Some(Kind::ParagraphTitle);
    }
    let ids: Vec<Id> = rows.iter().flat_map(|row| row.members.iter().map(|(id, _)| *id)).collect();
    for id in &ids {
        lines[*id].kind = Some(Kind::Index);
    }
    let members = lines.view(&ids);
    let content = rows.iter().map(|row| row.content.as_str()).collect::<Vec<_>>().join("\n");
    let mut block = Block::new(Kind::Index, geom::hull(members.iter().map(|l| &l.bbox))?, angle, content);
    block.tight = lanes::ink_hull(&members, size);
    block.retain(&members);
    Some(block)
}

/// Finds tables of contents outside the `containers` and gives their lines and
/// headings a role.
pub fn extract(lines: &mut Lines, ids: &[Id], size: Size, containers: &[BBox], needs: Needs) -> Vec<Block> {
    let angles: BTreeSet<i32> =
        ids.iter().map(|id| &lines[*id]).filter(|l| l.kind.is_none()).map(|l| l.angle).collect();
    let mut blocks = Vec::new();
    for angle in angles {
        let mut rows = entries(lines, ids, size, angle);
        if rows.len() < LEAST_ROWS {
            continue;
        }
        let width = geom::upright_size(size, angle)[0];
        let boxes: Vec<BBox> = containers.iter().map(|b| geom::upright(b, size, angle)).collect();
        rows.retain(|row| !boxes.iter().any(|b| geom::share_of_smaller(&row.bbox, b) >= 0.35));
        for (heading, found) in numbered(lines, &rows) {
            blocks.extend(claim(lines, &found, Some(&rows[heading]), angle, size));
        }
        rows.retain(|row| !row.members.iter().any(|(id, _)| lines[*id].is(Kind::Index)));
        for band in bands(lines, &rows) {
            let band = trim(&rows, band);
            let heading = heading_of(&rows, &band, width);
            let is_explicit = heading.is_some_and(|i| is_heading(&rows[i].content));
            if needs.explicit_heading && !is_explicit
                || !is_stable(&rows[band.clone()], width, is_explicit)
                || needs.heading && heading.is_none()
            {
                continue;
            }
            let band = with_section(lines, &rows, band);
            let found = join_labels(lines, &rows[band]);
            blocks.extend(claim(lines, &found, heading.map(|i| &rows[i]), angle, size));
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, x: f64, y: f64, width: f64) -> Line {
        Line { height: 10.0, ..Line::new(text.into(), [x, y, x + width, y + 10.0], 0) }
    }

    #[test]
    fn contents_with_page_numbers() {
        let mut page = vec![line("Contents", 280.0, 40.0, 50.0)];
        page.extend(
            (1..8).map(|i| line(&format!("{i} Chapter .... {}", i * 7), 60.0, 60.0 + 15.0 * f64::from(i), 480.0)),
        );
        page.push(line("Some text", 60.0, 400.0, 100.0));
        (0..).zip(&mut page).for_each(|(i, line)| line.source = i);
        let mut lines = Lines::new(page);
        let ids: Vec<Id> = lines.ids().collect();
        let needs = Needs { heading: true, explicit_heading: true };
        let blocks = extract(&mut lines, &ids, [600.0, 800.0], &[], needs);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].content.lines().count(), 7);
        assert!(lines[0].is(Kind::ParagraphTitle) && lines[7].is(Kind::Index) && lines[8].kind.is_none());
    }
}
