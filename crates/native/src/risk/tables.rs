//! Tables with rows or columns that got lost: the port of
//! `layout_table_risk.py` and `layout_table_integrity.py`.

use std::collections::{BTreeSet, HashMap};

use blocks::block::{Block, Kind};
use pyext::re;
use soup::Soup;

use super::conflicts::{self, Row};
use super::{Proof, STRONG, bbox, is_table_title, is_upright, letters, scaled, squeeze};
use crate::captions;
use crate::geom::{self, BBox};

pub fn is_amount(text: &str) -> bool {
    re!(r"^[-+−(]?\s*[$€£¥]?\s*(?:\d{1,3}(?:[, .’']\d{3})+|\d+)(?:[.,]\d{1,2})?\s*[%‰)]?\Z").is_match(text)
}

/// A strong caption of a table on a single line.
fn is_title(text: &str) -> bool {
    !text.contains('\n') && is_table_title(text) && captions::is_caption(text)
}

fn has_digit(text: &str) -> bool {
    text.chars().any(pyext::is_digit)
}

/// The rows of the HTML of a table.
struct Markup {
    soup: Soup,
    table: soup::Id,
}

impl Markup {
    fn parse(content: &str) -> Option<Self> {
        let soup = Soup::parse(content);
        let table = soup.find(0, "table")?;
        Some(Self { soup, table })
    }

    fn named(&self, parent: soup::Id, names: &[&str]) -> Vec<soup::Id> {
        let is_named = |id: &soup::Id| self.soup.name(*id).is_some_and(|name| names.contains(&name));
        self.soup.children(parent).iter().copied().filter(is_named).collect()
    }

    /// The rows directly in the table or in these parts of it.
    fn rows(&self, parts: &[&str]) -> Vec<soup::Id> {
        let children = self.soup.children(self.table).iter();
        let rows = |id: &soup::Id| match self.soup.name(*id) {
            Some("tr") => vec![*id],
            Some(name) if parts.contains(&name) => self.named(*id, &["tr"]),
            _ => Vec::new(),
        };
        children.flat_map(rows).collect()
    }

    fn cells(&self, row: soup::Id) -> Vec<soup::Id> {
        self.named(row, &["td", "th"])
    }

    fn text(&self, id: soup::Id) -> String {
        self.soup.text(id, "", false)
    }
}

const ALL: [&str; 3] = ["thead", "tbody", "tfoot"];

/// How many captions of figures are in a table that has only these and their sources.
fn figure_captions(content: &str) -> usize {
    let source = re!(r"(?i)(?:data sources?|sources?|数据来源|资料来源|来源)\s*[:：]\s*\S");
    if !source.is_match(content) {
        return 0;
    }
    let Some(table) = Markup::parse(content) else { return 0 };
    let rows = table.rows(&ALL);
    if !table.soup.find_all(table.table, &["img", "svg", "object"]).is_empty() {
        return 0;
    }
    let [first, middle @ .., last] = &rows[..] else { return 0 };
    if middle.is_empty() || middle.iter().any(|row| !super::is_blank(&table.text(*row))) {
        return 0;
    }
    let mut figures = BTreeSet::new();
    for cell in table.cells(*first) {
        let label = pyext::split_ws(&table.text(cell)).collect::<Vec<_>>().join(" ");
        if crate::paragraphs::starts_figure_caption(&label) && captions::is_caption(&label) {
            figures.extend(captions::number(&label));
        }
    }
    let is_source = |cell: &soup::Id| {
        let text = table.text(*cell);
        source.find(pyext::strip(&text)).is_some_and(|found| found.start == 0)
    };
    let sources = table.cells(*last).iter().filter(|cell| is_source(cell)).count();
    if figures.len() >= 2 && sources >= figures.len() { figures.len() } else { 0 }
}

fn fields(row: &str) -> Vec<&str> {
    re!(r"[ \t]{2,}").split(row)
}

/// Whether a table begins with running text before its caption.
fn starts_with_prose(rows: &[String]) -> bool {
    let fields: Vec<Vec<&str>> = rows.iter().map(|row| fields(row)).collect();
    fields.iter().enumerate().skip(5).any(|(index, cells)| {
        let [title] = cells[..] else { return false };
        if !is_title(title) {
            return false;
        }
        let is_prose = |cells: &&Vec<&str>| cells.len() == 1 && letters(cells[0]) >= 20;
        let before: Vec<&str> = fields[..index].iter().filter(is_prose).map(|cells| cells[0]).collect();
        let ends: usize = before.iter().map(|line| re!(r"[。！？]|[.!?](?=\s|$)").count(line)).sum();
        let after = &fields[index + 1..fields.len().min(index + 7)];
        before.len() >= 2 && ends >= 2 && after.iter().filter(|cells| cells.len() >= 3).count() >= 3
    })
}

/// Whether the only row of a table names columns that stand below it as text.
fn has_detached_columns(b: &BBox, content: &str, blocks: &[Block]) -> bool {
    if content.matches("<tr>").count() != 1 {
        return false;
    }
    let [left, _, right, bottom] = *b;
    let (width, height) = (geom::width(b), geom::height(b));
    let is_below = |o: &BBox| {
        let gap = o[1] - bottom;
        left - 0.015 * width <= o[0]
            && o[0] < o[2]
            && o[2] <= right + 0.015 * width
            && geom::width(o) < 0.55 * width
            && -0.15 * height <= gap
            && gap <= f64::min(0.025, 0.75 * height)
    };
    let is_text = |b: &&Block| matches!(b.kind, Kind::Text | Kind::ParagraphTitle | Kind::DocTitle) && is_upright(b);
    let mut row: Vec<(BBox, String)> = blocks
        .iter()
        .filter(is_text)
        .filter_map(|b| Some((b.bbox?, b)))
        .filter(|(o, _)| is_below(o))
        .map(|(o, b)| (o, b.plain()))
        .collect();
    row.sort_by(|a, b| geom::order(a.0[0], b.0[0]));
    if row.len() < 3 || row[row.len() - 1].0[2] - row[0].0[0] < 0.65 * width {
        return false;
    }
    let tops = || row.iter().map(|(o, _)| o[1]);
    let spread = geom::largest(tops()).unwrap_or(0.0) - geom::smallest(tops()).unwrap_or(0.0);
    if spread > 0.5 * height
        || row.windows(2).any(|pair| pair[0].0[2] > pair[1].0[0] + 0.005 * width)
        || row.iter().filter(|(_, text)| letters(text) >= 2).count() < 2
    {
        return false;
    }
    let Some(table) = Markup::parse(content) else { return false };
    let cells: Vec<soup::Id> = table
        .rows(&["tbody", "thead"])
        .into_iter()
        .flat_map(|row| table.soup.children(row).iter().copied().filter(|id| table.soup.name(*id).is_some()))
        .collect();
    let is_simple = |id: &soup::Id| {
        let is_one = |name: &str| table.soup.attr_str(*id, name).is_none_or(|v| v == "1");
        matches!(table.soup.name(*id), Some("td" | "th"))
            && is_one("colspan")
            && is_one("rowspan")
            && letters(&table.text(*id)) > 0
    };
    cells.len() >= row.len() && cells.iter().all(is_simple)
}

/// Whether a caption stands between the data of two tables.
fn has_caption_between(rows: &[String]) -> bool {
    let fields: Vec<Vec<&str>> = rows.iter().map(|row| fields(row)).collect();
    let is_data = |cells: &Vec<&str>| cells.len() >= 3 && cells.iter().filter(|cell| has_digit(cell)).count() >= 2;
    let data: Vec<usize> = fields.iter().map(|cells| usize::from(is_data(cells))).collect();
    let total: usize = data.iter().sum();
    let mut before = 0;
    for (cells, is_data) in fields.iter().zip(data) {
        if before >= 2 && total >= before + is_data + 2 && is_title(cells[0]) {
            return captions::number(cells[0]).is_some();
        }
        before += is_data;
    }
    false
}

/// Whether two of the rows have a name and two numbers.
fn has_numeric_body(content: &str) -> bool {
    let Some(table) = Markup::parse(content) else { return false };
    let is_numeric = |row: &soup::Id| {
        let cells = table.cells(*row);
        let values: Vec<String> =
            cells.iter().map(|cell| pyext::split_ws(&table.text(*cell)).collect::<Vec<_>>().join(" ")).collect();
        !table.named(*row, &["td"]).is_empty()
            && values.iter().any(|v| letters(v) > 0)
            && values.iter().filter(|v| is_amount(v)).count() >= 2
    };
    table.rows(&["tbody", "tfoot"]).iter().filter(|row| is_numeric(row)).count() >= 2
}

/// How many rows below a table have their numbers in the same two columns.
pub fn continued_rows(b: &BBox, blocks: &[Block]) -> usize {
    struct Cell {
        bbox: BBox,
        text: String,
    }
    let [left, _, right, bottom] = *b;
    let width = right - left;
    let mut stop = f64::min(1.0, bottom + 0.48);
    let mut cells: Vec<Cell> = Vec::new();
    for block in blocks.iter().filter(|b| is_upright(b)) {
        let Some(o) = bbox(block) else { continue };
        if o[1] < bottom - 0.002 || o[1] >= stop || o[0] < left - 0.012 * width || o[2] > right + 0.012 * width {
            continue;
        }
        let ends_table = super::is_crop(block.kind)
            || block.kind.is_title()
            || matches!(block.kind, Kind::Caption | Kind::Table | Kind::Code);
        if ends_table && geom::width(&o) > 0.45 * width {
            stop = stop.min(o[1]);
        }
        if block.kind == Kind::Text && geom::height(&o) <= 0.045 && geom::width(&o) < 0.55 * width {
            let all = block.plain();
            let text = pyext::strip(&all);
            if !text.is_empty() {
                cells.push(Cell { bbox: o, text: text.to_string() });
            }
        }
    }
    if cells.len() < 9 {
        return 0;
    }
    let key = |c: &Cell| [c.bbox[1], c.bbox[0], c.bbox[2], c.bbox[3]];
    cells.sort_by(|a, b| {
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.text.cmp(&b.text))
    });
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    for cell in cells {
        let (y, height) = (cell.bbox[1], geom::height(&cell.bbox));
        if y >= stop {
            break;
        }
        match rows.last_mut() {
            Some(row) if y - row[0].bbox[1] <= 0.4 * f64::min(0.025, height).min(geom::height(&row[0].bbox)) => {
                row.push(cell);
            }
            _ => rows.push(vec![cell]),
        }
    }
    let mut alignments: Vec<(f64, f64, f64)> = Vec::new();
    for row in &rows {
        let extent = geom::hull(row.iter().map(|c| &c.bbox)).map_or(0.0, |b| geom::width(&b));
        if row.len() < 3 || !row.iter().any(|c| letters(&c.text) >= 2) || extent < 0.32 * width {
            continue;
        }
        let is_number = |c: &&Cell| geom::width(&c.bbox) < 0.22 * width && is_amount(&c.text);
        let mut numbers: Vec<(f64, f64)> = row.iter().filter(is_number).map(|c| (c.bbox[0], c.bbox[2])).collect();
        numbers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let pairs = numbers.windows(2).filter(|pair| pair[1].0 - pair[0].1 >= 0.025 * width);
        alignments.extend(pairs.map(|pair| (row[0].bbox[1], pair[0].1, pair[1].1)));
    }
    for (_, first, second) in alignments.iter().take_while(|(y, _, _)| y - bottom <= 0.05) {
        let is_like =
            |a: &&(f64, f64, f64)| (a.1 - first).abs() <= 0.018 * width && (a.2 - second).abs() <= 0.018 * width;
        let mut tops: Vec<f64> = alignments.iter().filter(is_like).map(|a| a.0).collect();
        tops.sort_by(|a, b| geom::order(*a, *b));
        tops.dedup();
        if tops.len() >= 3 && tops[tops.len() - 1] - tops[0] >= 0.038 {
            return tops.len();
        }
    }
    0
}

/// Whether a caption runs across the columns of a table, with other data after it.
fn has_inner_caption(content: &str) -> bool {
    if !content.contains("colspan")
        || !re!(r"(?i)>\s*(?:table|tab\.|表)\s*[A-Z0-9一二三四五六七八九十]").is_match(content)
    {
        return false;
    }
    let Some(table) = Markup::parse(content) else { return false };
    let rows = table.rows(&ALL);
    let text = |cell: &soup::Id| pyext::strip(&table.text(*cell)).to_string();
    let values: Vec<Vec<String>> = rows.iter().map(|row| table.cells(*row).iter().map(text).collect()).collect();
    let is_data: Vec<bool> =
        values.iter().map(|cells| cells.iter().filter(|cell| has_digit(cell)).count() >= 2).collect();
    let count = |rows: &[bool]| rows.iter().filter(|is| **is).count();
    let is_wide = |row: soup::Id| {
        let span = |cell: &soup::Id| table.soup.attr_str(*cell, "colspan").and_then(pyext::parse_float);
        table.cells(row).iter().filter_map(span).any(|n| n >= 3.0)
    };
    (2..rows.len().saturating_sub(2)).any(|i| {
        matches!(&values[i][..], [title] if is_title(title))
            && is_wide(rows[i])
            && count(&is_data[..i]) >= 2
            && count(&is_data[i + 1..]) >= 2
            && values[i + 1].iter().filter(|cell| letters(cell) > 0).count() >= 2
            && captions::number(&values[i][0]).is_some()
    })
}

/// The points for tables that hold other things or lost some of theirs.
pub fn structure(blocks: &[Block]) -> i32 {
    let mut points = 0;
    for block in blocks.iter().filter(|b| b.kind == Kind::Table && is_upright(b) && b.is_plain()) {
        let Some(b) = bbox(block) else { continue };
        let content = block.plain();
        if content.is_empty() {
            continue;
        }
        let (width, height) = (geom::width(&b), geom::height(&b));
        let rows = || -> Vec<String> {
            let lines = pyext::split_lines(&content).into_iter().filter(|row| !super::is_blank(row));
            lines.map(captions::normalize).collect()
        };
        if points == 0 {
            let is_grid = content.starts_with("<table")
                && content.matches("<tr").count() >= 3
                && height >= 0.035
                && width >= 0.22;
            let is_projection =
                !pyext::lstrip(&content).starts_with('<') && re!(r"(?im)^\s*(?:tab|表)").is_match(&content);
            if has_detached_columns(&b, &content, blocks)
                || (is_grid && continued_rows(&b, blocks) > 0 && has_numeric_body(&content))
                || (is_projection && has_caption_between(&rows()))
            {
                points = 30;
            }
        }
        if height < 0.1 {
            continue;
        }
        if pyext::lstrip(&content).to_lowercase().starts_with("<table") {
            if has_inner_caption(&content) || figure_captions(&content) > 0 {
                return STRONG;
            }
            continue;
        }
        if height >= 0.2 && width >= 0.5 && starts_with_prose(&rows()) {
            return STRONG;
        }
    }
    points
}

fn is_value(text: &str) -> bool {
    re!(r"^[()\d.,±+−–%/-]+\Z").is_match(text) && re!(r"\d+(?:\.\d+)?").is_match(text)
}

/// Where a cell goes on after these values, that may have spaces between
/// their characters but not between each other.
fn after_values(cell: &str, values: &[&str]) -> Option<usize> {
    let mut rest = cell;
    for value in values {
        for (i, c) in value.chars().enumerate() {
            rest = if i > 0 { pyext::lstrip(rest) } else { rest }.strip_prefix(c)?;
        }
    }
    Some(cell.len() - rest.len())
}

/// Whether two cells of one row hold the numbers of several rows of the page.
fn has_joined_columns(rows: &[&Row], cells: &[(usize, String)], depth: usize, is_measured: bool) -> bool {
    let written: BTreeSet<&str> = rows.iter().flat_map(|row| &row.words).map(|word| &**word).collect();
    let cells: Vec<&(usize, String)> = cells.iter().filter(|(_, cell)| !written.contains(&*squeeze(cell))).collect();
    let formatted = re!(r"^[+-]?(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?%?\Z");
    let is_single = |(_, cell): &&&(usize, String)| depth == 2 && formatted.is_match(&squeeze(cell));
    let singles: BTreeSet<usize> = cells.iter().filter(is_single).map(|(j, _)| *j).collect();
    if cells.len() - singles.len() < 2 {
        return false;
    }
    let mut is_ambiguous_pair = false;
    let mut hits: HashMap<usize, Vec<(usize, BBox, bool)>> = HashMap::new();
    for (i, row) in rows.iter().enumerate() {
        for (b, value) in row.parts.iter().zip(&row.words).filter(|(_, value)| is_value(value)) {
            let mut values = vec![&**value];
            let end = if is_measured { rows.len().min(i + 2) } else { rows.len() };
            for next in &rows[i + 1..end] {
                let is_below = |(o, text): &(&BBox, &String)| {
                    let shift = (o[0] - b[0]).abs().min((o[2] - b[2]).abs());
                    shift.min((o[0] + o[2] - b[0] - b[2]).abs() / 2.0) < row.em && is_value(text)
                };
                let found: Vec<&str> =
                    next.parts.iter().zip(&next.words).filter(is_below).map(|(_, text)| &**text).collect();
                match found[..] {
                    [] => continue,
                    [text] => values.push(text),
                    _ => break,
                }
                if values.len() == depth {
                    break;
                }
            }
            if values.len() < depth || values.iter().collect::<BTreeSet<_>>().len() < 2 {
                continue;
            }
            let mut is_split = false;
            if let ([first, second], 2) = (&values[..], depth) {
                if !first.starts_with('(')
                    && ((second.starts_with('(') && second.ends_with(')'))
                        || (second.ends_with('%') && !first.ends_with('%')))
                {
                    continue;
                }
                is_split = first.ends_with(['.', ','])
                    || second.starts_with(['.', ','])
                    || (first.contains('.') && pyext::all(second, pyext::is_digit));
            }
            if is_measured && !values.iter().all(|v| re!(r"^(?:\d+\.\d+|\d{2,})\Z").is_match(v)) {
                continue;
            }
            for (j, cell) in &cells {
                let end = after_values(cell, &values);
                if end.is_none_or(|end| depth == 2 && end < cell.len()) {
                    continue;
                }
                let is_ambiguous = is_split || singles.contains(j);
                let own = hits.entry(i).or_default();
                for (column, before, was_ambiguous) in own.iter() {
                    if column != j && before[2] < b[0] {
                        if !is_ambiguous && !was_ambiguous {
                            return true;
                        }
                        is_ambiguous_pair = true;
                    }
                }
                own.push((*j, *b, is_ambiguous));
            }
        }
    }
    if is_ambiguous_pair && !is_measured {
        let rest = cells.iter().filter(|(j, _)| !singles.contains(j)).map(|(_, cell)| cell.clone());
        return has_joined_columns(rows, &rest.enumerate().collect::<Vec<_>>(), 3, false);
    }
    false
}

/// Whether several rows of the page became one row of the table.
fn has_collapsed_rows(block: &Block, bounds: &BBox, proof: &Proof) -> bool {
    let content = block.plain();
    let is_large = block.bbox.is_some_and(|b| geom::area(&b) >= 0.04);
    if !block.is_plain() || !is_large || !pyext::lstrip(&content).starts_with("<table") {
        return false;
    }
    let Some(table) = Markup::parse(&content) else { return false };
    let all = table.rows(&ALL);
    let is_data = |row: &&soup::Id| {
        let is_head = table.soup.parent(**row).and_then(|id| table.soup.name(id)) == Some("thead");
        !is_head && !table.named(**row, &["td"]).is_empty()
    };
    let data: Vec<soup::Id> = all.iter().filter(is_data).copied().collect();
    let cells = |row: &soup::Id| -> Vec<(usize, String)> {
        let own = table.named(*row, &["td"]).into_iter();
        own.filter(|cell| table.soup.find_all(*cell, &["br", "p", "div", "table"]).is_empty())
            .map(|cell| pyext::strip(&table.text(cell)).to_string())
            .enumerate()
            .collect()
    };
    let is_candidate = |cells: &Vec<(usize, String)>| {
        let has_several =
            |(_, cell): &&(usize, String)| re!(r"\d+(?:\.\d+)?").count(cell) >= 2 || re!(r"\d{2,}").is_match(cell);
        cells.iter().filter(has_several).count() >= 2
    };
    let candidates: Vec<Vec<(usize, String)>> = data.iter().map(cells).filter(is_candidate).collect();
    if candidates.is_empty() {
        return false;
    }
    let rows = conflicts::rows(proof, bounds, true);
    let rows: Vec<&Row> = rows.iter().filter(|row| row.parts.len() >= 2).collect();
    let count = rows.len();
    let any = |depth: usize, is_measured: bool| {
        candidates.iter().any(|cells| has_joined_columns(&rows, cells, depth, is_measured))
    };
    (count == all.len() + 1 && count >= 3 && any(2, true))
        || (count >= 4 && (all.len() <= 2 || data.len() == 1) && any(3, false))
        || (count >= 3.max(all.len() + 2) && any(2, false))
}

/// The points for rows that are missing in tables or right below them.
pub fn lost_rows(blocks: &[Block], proof: &Proof) -> i32 {
    let [width, height] = proof.size;
    let owners: Vec<BBox> = blocks.iter().filter_map(|b| b.bbox).map(|b| scaled(&b, proof.size)).collect();
    let mut points = 0;
    for block in blocks.iter().filter(|b| b.kind == Kind::Table && is_upright(b)) {
        let Some(b) = block.bbox.filter(|b| geom::height(b) >= 0.08) else { continue };
        let bounds = scaled(&b, proof.size);
        if has_collapsed_rows(block, &bounds, proof) {
            return 50;
        }
        let [x, _, end, bottom] = bounds;
        let band = [x - 0.02 * width, bottom - 0.005 * height, end + 0.02 * width, bottom + 0.045 * height];
        let is_lost = |row: &Row| {
            let value = row.words.join(" ");
            let is_note = re!(r"(?i)^(?:notes?\b|sources?\b|注[：:]|资料来源|数据来源|来源)").is_match(&value);
            if is_note
                || !re!(r"\d+(?:\.\d+)?").is_match(&value)
                || row.parts.iter().any(|part| owners.iter().any(|owner| geom::share_in(part, owner) >= 0.5))
            {
                return false;
            }
            let base = geom::largest(row.parts.iter().map(|part| part[3])).unwrap_or(0.0);
            let is_rule = |rule: &BBox| {
                base <= rule[1] && rule[1] <= band[3] && end.min(rule[2]) - x.max(rule[0]) >= 0.7 * (end - x)
            };
            (row.parts.len() >= 2 && proof.drawings().horizontal().any(is_rule))
                || re!(r"(?i)合计|总计|小计|\b(?:total|subtotal|sum)\b").is_match(&value)
        };
        if conflicts::rows(proof, &band, true).iter().any(is_lost) {
            points = 30;
        }
    }
    points
}
