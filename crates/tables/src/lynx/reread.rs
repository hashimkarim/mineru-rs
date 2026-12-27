//! Splits words that go over several cells, and reads what is missing: the
//! port of `lynxtsr/reread.py`.

use std::collections::HashSet;
use std::sync::Arc;

use imgops::Rgb;
use vision::Result;
use vision::text::Model;

use super::cells::{align, owners};
use super::{Cell, Span, text_of};
use crate::BBox;
use crate::gaps::{self, Box, ink};
use crate::marks;
use crate::pixels::{Gray, bisect_right, columns as ink_columns, round, share};

/// Cuts a word at the white space next to the edges of columns.
fn pieces(gray: &Gray, [x0, y0, x1, y1]: Box, edges: &[f64]) -> Vec<Box> {
    let height = (y1 - y0) as f64;
    let inset = round(0.12 * height) as usize;
    let line = ink(&gray.crop(x0, y0 + inset, x1, (y1 - inset).max(y0 + inset)));
    let has_ink = ink_columns(&line, 0..line.h);
    let free: Vec<f64> = has_ink.iter().enumerate().filter(|(_, v)| !**v).map(|(x, _)| (x + x0) as f64).collect();
    let mut gaps = Vec::new();
    for edge in edges {
        let near = (edge - 0.35 * height).floor()..=(edge + 0.35 * height).ceil();
        let near = || free.iter().copied().filter(|x| near.contains(x));
        let left = near().rfind(|x| x <= edge);
        let right = near().find(|x| x >= edge);
        if let Some((end, start)) = left.or(right).zip(right.or(left)) {
            gaps.push((end as usize, start as usize));
        }
    }
    if gaps.is_empty() {
        return vec![];
    }
    let mut out = Vec::new();
    let mut start = x0;
    for (end, next) in gaps.into_iter().chain([(x1, x1)]) {
        // the ink of a piece is measured against the piece alone
        if end > start && (end - start) as f64 > 0.15 * height {
            let piece = gray.crop(start, y0 + inset, end, (y1 - inset).max(y0 + inset));
            if ink(&piece).data.contains(&true) {
                out.push([start, y0, end, y1]);
            }
        }
        start = start.max(next);
    }
    out
}

fn overlaps([x0, y0, x1, y1]: &Box, others: &[BBox]) -> bool {
    let [x0, y0, x1, y1] = [x0, y0, x1, y1].map(|v| *v as f64);
    others.iter().any(|[l, t, r, b]| x1.min(*r) > x0.max(*l) && y1.min(*b) > y0.max(*t))
}

/// A word that several cells share.
struct Split {
    cell: usize,
    word: Span,
    targets: Vec<usize>,
    pieces: Vec<Box>,
}

fn is_slanted(word: &Span, height: f64) -> bool {
    let q = &word.word.quad;
    let off = [q[0][1] - q[1][1], q[3][1] - q[2][1], q[0][0] - q[3][0], q[1][0] - q[2][0]];
    off.iter().any(|d| d.abs() > share(0.15, height).max(1.0))
}

/// The text of each cell.
pub fn refine(
    reader: &Model,
    image: &Rgb,
    gray: &Gray,
    cells: &mut [Cell],
    rows: &[f64],
    columns: &[f64],
) -> Result<Vec<String>> {
    let owners = owners(cells, rows.len() - 1, columns.len() - 1);
    let moved = align(image, cells, rows, columns, &owners);
    let columns = moved.as_deref().unwrap_or(columns);
    let (row_edges, column_edges) = (&rows[1..rows.len() - 1], &columns[1..columns.len() - 1]);
    let (w, h) = (gray.w as f64, gray.h as f64);

    let mut splits: Vec<Split> = Vec::new();
    let mut heights = Vec::new();
    let mut objects: Vec<BBox> = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        for word in &cell.spans {
            let [x0, y0, x1, y1] = word.bbox;
            if !word.is_text() {
                objects.push(word.word.picture().unwrap_or(word.bbox));
                continue;
            }
            let height = y1 - y0;
            if x1 - x0 >= share(0.6, height) {
                heights.push(height);
            }
            if x1 - x0 < share(1.2, height) || word.text().contains('$') || is_slanted(word, height) {
                continue;
            }
            let owner = owners.row(bisect_right(row_edges, (y0 + y1) / 2.0));
            let margin = share(0.3, height);
            let is_inside = |e: f64| e > f64::from((x0 + margin) as f32) && e < f64::from((x1 - margin) as f32);
            let edges = column_edges.iter().enumerate().filter(|(c, e)| is_inside(**e) && owner[*c] != owner[c + 1]);
            let edges: Vec<f64> = edges.map(|(_, e)| *e).collect();
            let place = [x0.trunc().max(0.0), y0.trunc().max(0.0), x1.ceil().min(w), y1.ceil().min(h)];
            if edges.is_empty() || place[0] >= place[2] || place[1] >= place[3] {
                continue;
            }
            let pieces = pieces(gray, place.map(|v| v as usize), &edges);
            let target = |p: &Box| owner[bisect_right(column_edges, (p[0] + p[2]) as f64 / 2.0)];
            let targets: Vec<usize> = pieces.iter().map(target).collect();
            if targets.iter().collect::<HashSet<_>>().len() >= 2 {
                splits.push(Split { cell: i, word: word.clone(), targets, pieces });
            }
        }
    }

    let mut kept = objects.clone();
    let places: Vec<Box> = splits.iter().flat_map(|s| s.pieces.iter().copied()).collect();
    let mut found = gaps::read(reader, image, &places)?.into_iter();
    for split in splits {
        let texts: Vec<(String, f64)> = found.by_ref().take(split.pieces.len()).collect();
        let boxes = split.pieces.iter().map(|b| b.map(|v| v as f64));
        if !texts.iter().all(|(text, score)| !text.is_empty() && *score >= 0.5) {
            kept.extend(boxes);
            continue;
        }
        cells[split.cell].spans.retain(|s| s.text.is_some() || !Arc::ptr_eq(&s.word, &split.word.word));
        for ((target, bbox), (text, _)) in split.targets.iter().zip(boxes).zip(texts) {
            cells[*target].spans.push(Span { bbox, word: split.word.word.clone(), text: Some(text) });
        }
    }

    let text_height = (heights.len() >= 3).then(|| pyext::median(&heights));
    let mut places = Vec::new();
    let mut targets = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        if cell.spans.iter().any(|s| !pyext::strip(s.text()).is_empty()) {
            continue;
        }
        for place in gaps::lines(gray, &cell.bbox, text_height) {
            if !overlaps(&place, &kept) {
                places.push(place);
                targets.push(i);
            }
        }
    }
    let nothing = Arc::new(crate::Word { quad: [[0.0; 2]; 4], text: String::new(), kind: crate::Kind::Text });
    let mut extra: Vec<Vec<Span>> = vec![Vec::new(); cells.len()];
    for ((i, place), (text, score)) in targets.iter().zip(&places).zip(gaps::read(reader, image, &places)?) {
        if !text.is_empty() && score >= 0.5 {
            let bbox = place.map(|v| v as f64);
            extra[*i].push(Span { bbox, word: nothing.clone(), text: Some(text) });
        }
    }
    let all = cells.iter().zip(extra).map(|(cell, extra)| text_of(&[&cell.spans[..], &extra[..]].concat()));
    let mut texts: Vec<String> = all.collect();

    if objects.is_empty() {
        reread_tall(reader, image, gray, cells, &mut texts)?;
        let single = cells.iter().enumerate().filter(|(_, c)| c.rows.len() == 1 && c.columns.len() == 1);
        let single: Vec<(usize, marks::Cell)> = single
            .map(|(i, c)| {
                (i, marks::Cell { row: c.rows.start, column: c.columns.start, text: texts[i].clone(), bbox: c.bbox })
            })
            .collect();
        for (i, text) in marks::repair(gray, &single, text_height) {
            texts[i] = text.into();
        }
    }
    Ok(texts)
}

/// A word that was read over several rows can belong to one of them only,
/// if something was then found in another. It is read again there.
fn reread_tall(reader: &Model, image: &Rgb, gray: &Gray, cells: &[Cell], texts: &mut [String]) -> Result<()> {
    let is_new: Vec<bool> = cells.iter().zip(&*texts).map(|(c, t)| c.spans.is_empty() && !t.is_empty()).collect();
    if !is_new.contains(&true) {
        return Ok(());
    }
    let middle = |cell: &Cell| (cell.bbox[1] + cell.bbox[3]) / 2.0;
    let mut places: Vec<Box> = Vec::new();
    let mut targets = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        let [word] = &cell.spans[..] else { continue };
        let [x0, y0, x1, y1] = word.bbox;
        let is_inside = (y0..=y1).contains(&middle(cell));
        if y1 - y0 < 1.5 * (x1 - x0) || pyext::len(pyext::strip(word.text())) < 2 || !is_inside {
            continue;
        }
        let x = (x0 + x1) / 2.0;
        let is_covered = |c: &Cell| c.bbox[0] <= x && x < c.bbox[2] && y0 <= middle(c) && middle(c) <= y1;
        if !cells.iter().zip(&is_new).any(|(c, is_new)| *is_new && is_covered(c)) {
            continue;
        }
        let [[left, top, right, bottom]] = gaps::lines(gray, &cell.bbox, None)[..] else { continue };
        let left = (left as i64).min(x0 as i64).max(round(cell.bbox[0]) + 1).max(0);
        let right = (right as i64).max(x1.ceil() as i64).min(round(cell.bbox[2]) - 1).min(gray.w as i64);
        if right > left {
            places.push([left as usize, top, right as usize, bottom]);
            targets.push(i);
        }
    }
    for (i, (text, score)) in targets.into_iter().zip(gaps::read(reader, image, &places)?) {
        if !text.is_empty() && score >= 0.6 {
            texts[i] = text;
        }
    }
    Ok(())
}
