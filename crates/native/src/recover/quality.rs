//! Whether the text of a table can be trusted: the port of `text_quality.py`
//! and `collapsed_rows.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use docvortex_core::tables;
use pyext::re;

use super::Input;
use super::candidate::{Candidate, Origin};
use super::text::{self, Glyph, Text};
use crate::spatial::plain;

/// Whether many characters are control characters or stand for unknown ones.
pub fn is_garbled<'a>(parts: impl IntoIterator<Item = &'a str>) -> bool {
    let (mut total, mut bad) = (0, 0);
    for part in parts {
        for c in plain(part).chars() {
            let is_bad =
                (c < ' ' && !matches!(c, '\t' | '\r' | '\n')) || ('\u{7f}'..='\u{9f}').contains(&c) || c == '\u{fffd}';
            if is_bad || !pyext::is_space(c) {
                total += 1;
                bad += usize::from(is_bad);
            }
        }
    }
    bad >= 2 && bad * 20 >= total
}

pub fn is_input_garbled(input: &Input) -> bool {
    let boxes = input.chars.iter().map(|c| Some(c.bbox)).collect();
    let selected = tables::select_boxes(boxes, input.bbox, input.angle);
    let shown = selected.iter().filter(|(_, _, local)| local.is_some()).map(|(i, _, _)| &input.chars[*i]);
    is_garbled(shown.filter(|c| !c.is_generated).map(|c| c.text.as_str()))
}

/// The lines of a cell by their rows on the page.
type Lines = BTreeMap<usize, String>;

fn number(text: &str) -> Option<i128> {
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

/// Whether the first column counts up and the last one has values.
fn counts_up(keys: &Lines, values: &Lines) -> bool {
    let id = |(row, key): (&usize, &String)| {
        values.get(row).and_then(|v| number(v))?;
        number(key)
    };
    let ids: Option<Vec<i128>> = keys.iter().map(id).collect();
    keys.len() >= 4 && ids.is_some_and(|ids| ids.windows(2).all(|w| w[1] == w[0] + 1))
}

/// Whether two numbers beside one label differ from those beside another.
fn has_measures(labels: &[(usize, &str)], cells: &BTreeMap<usize, Lines>, col: usize) -> bool {
    let plain = re!(r"^[+−-]?(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?\Z");
    let mut measures: Vec<BTreeMap<usize, &str>> = Vec::new();
    for lines in cells.range(col + 1..).map(|(_, lines)| lines) {
        let numbers: BTreeMap<usize, &str> =
            lines.iter().filter(|(_, v)| plain.is_match(v)).map(|(row, v)| (*row, v.as_str())).collect();
        let is_one_number = || plain.is_match(&numbers.values().copied().collect::<String>());
        if numbers.len() < 2 || numbers.len() == 2 && is_one_number() {
            continue;
        }
        measures.push(numbers);
    }
    labels.iter().any(|(row, label)| {
        let mut once: BTreeSet<usize> = BTreeSet::new();
        for numbers in &measures {
            let Some(own) = numbers.get(row) else { continue };
            let others = labels.iter().filter(|(r, _)| numbers.get(r).is_some_and(|v| v != own));
            for (other, name) in others {
                if once.contains(other) && name != label {
                    return true;
                }
            }
            once.extend(labels.iter().filter(|(r, _)| numbers.get(r).is_some_and(|v| v != own)).map(|(r, _)| *r));
        }
        false
    })
}

/// Whether rows of the table ended up in one row of the grid.
pub fn has_joined_rows(found: &Candidate, text: &Text) -> bool {
    if text.rows.len() <= found.rows || !matches!(found.origin, Origin::VectorGrid | Origin::SparseMultiline) {
        return false;
    }
    let glyphs: HashMap<usize, &Glyph> = text.glyphs.iter().map(|g| (g.source, g)).collect();
    let mut body: BTreeMap<usize, BTreeMap<usize, Lines>> = BTreeMap::new();
    for cell in found.cells.iter().filter(|c| c.spec.row > 0 && c.spec.rowspan == 1 && c.spec.colspan == 1) {
        let mut rows: BTreeMap<usize, Vec<&Glyph>> = BTreeMap::new();
        for glyph in cell.sources.iter().filter_map(|s| glyphs.get(s)) {
            rows.entry(glyph.row).or_default().push(glyph);
        }
        if rows.len() > 1 {
            let line = |glyphs: Vec<&Glyph>| pyext::strip(&text::cell_text(&glyphs, text.em, None)).to_string();
            let lines = rows.into_iter().map(|(row, glyphs)| (row, line(glyphs))).collect();
            body.entry(cell.spec.row).or_default().insert(cell.spec.col, lines);
        }
    }
    let last = found.cols - 1;
    body.values().any(|cells| {
        if found.rows == 2
            && last >= 2
            && let (Some(first), Some(last)) = (cells.get(&0), cells.get(&last))
            && counts_up(first, last)
        {
            return true;
        }
        cells.iter().any(|(col, lines)| {
            let is_label = |v: &str| v.chars().next().is_some_and(pyext::is_alpha);
            let labels: Vec<(usize, &str)> =
                lines.iter().filter(|(_, v)| is_label(v)).map(|(row, v)| (*row, v.as_str())).collect();
            labels.len() >= 2 && has_measures(&labels, cells, *col)
        })
    })
}
