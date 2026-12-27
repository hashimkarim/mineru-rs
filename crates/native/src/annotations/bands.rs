//! Captions and legends that stand below a figure as a band across it: the
//! port of `annotation_bands.py`.

use std::collections::BTreeSet;

use pyext::re;

use super::is_note;
use crate::block::Block;
use crate::captions::is_caption;
use crate::geom::{self, BBox};
use crate::model::{Kind, Lines, Rule};
use crate::paragraphs::join_blocks;
use crate::references::text_like;

/// The caption below a figure, which may end with a legend.
struct Band {
    left: f64,
    right: f64,
    bottom: f64,
    em: f64,
}

/// Rows of blocks, split at wide gaps.
fn rows_of(blocks: &[Block], mut legend: Vec<usize>, em: f64) -> Vec<Vec<usize>> {
    let bbox = |i: &usize| &blocks[*i].bbox;
    legend.sort_by(|i, j| {
        geom::order(geom::center_y(bbox(i)), geom::center_y(bbox(j))).then(geom::order(bbox(i)[0], bbox(j)[0]))
    });
    let mut whole: Vec<Vec<usize>> = Vec::new();
    for i in legend {
        let y = geom::center_y(bbox(&i));
        match whole.iter_mut().rev().find(|row| (geom::center_y(bbox(&row[0])) - y).abs() < 0.65 * em) {
            Some(row) => row.push(i),
            None => whole.push(vec![i]),
        }
    }
    let mut rows = Vec::new();
    for mut row in whole {
        row.sort_by(|i, j| geom::order(bbox(i)[0], bbox(j)[0]));
        rows.extend(row.chunk_by(|i, j| bbox(j)[0] - bbox(i)[2] <= 3.0 * em).map(<[usize]>::to_vec));
    }
    rows
}

/// The entries of the legend between a caption and the rule below it.
fn legend(blocks: &[Block], removed: &BTreeSet<usize>, band: &Band, rules: &[Rule]) -> Vec<(Block, Vec<usize>)> {
    let Band { left, right, bottom, em } = *band;
    let width = right - left;
    let is_end = |rule: &&Rule| {
        rule.is_horizontal
            && rule.bbox[1] > bottom
            && geom::width(&rule.bbox) >= 0.8 * width
            && (rule.bbox[0] - left).abs() < 2.0 * em
    };
    let Some(end) = geom::smallest(rules.iter().filter(is_end).map(|rule| rule.bbox[1])) else { return Vec::new() };
    let is_entry = |i: &usize| {
        let (block, b) = (&blocks[*i], &blocks[*i].bbox);
        !removed.contains(i)
            && !block.lines.is_empty()
            && matches!(block.kind, Kind::Text | Kind::ParagraphTitle)
            && bottom <= b[1]
            && b[1] < end
            && left - em <= b[0]
            && b[0] < right
    };
    let entries: Vec<usize> = (0..blocks.len()).filter(is_entry).collect();
    let is_symbol = |i: &&usize| {
        let mut text = pyext::strip(&blocks[**i].content).chars();
        text.next().is_some_and(pyext::is_alpha) && text.next().is_none()
    };
    if entries.iter().filter(is_symbol).count() < 3 {
        return Vec::new();
    }
    let is_title = |i: &usize| blocks[*i].kind == Kind::ParagraphTitle;
    let headings: Vec<f64> = entries.iter().filter(|i| is_title(i)).map(|i| blocks[*i].bbox[1]).collect();
    let rows = rows_of(blocks, entries, em);
    let begins = |row: &&Vec<usize>| pyext::len(&blocks[row[0]].content) > 2;
    let mut starts: Vec<f64> = rows.iter().filter(begins).map(|row| blocks[row[0]].bbox[0]).collect();
    starts.sort_by(|a, b| geom::order(*a, *b));
    let mut columns: Vec<Vec<f64>> = Vec::new();
    for start in starts {
        match columns.last_mut().filter(|column| start - geom::median(column.iter().copied()) <= 1.5 * em) {
            Some(column) => column.push(start),
            None => columns.push(vec![start]),
        }
    }
    let lefts: Vec<f64> = columns.into_iter().filter(|column| column.len() >= 3).map(geom::median).collect();
    let note = |row: Vec<usize>| {
        let mut note = join_blocks(blocks, &row, true);
        note.kind = Kind::Footnote;
        if lefts.len() >= 2 && geom::width(&note.bbox) < 0.65 * width {
            let tops = headings.iter().copied().filter(|top| *top <= note.bbox[1] + 0.25 * em);
            let nearest = geom::first_min(lefts.iter().copied(), |start| (start - note.bbox[0]).abs());
            let lane = if row.iter().any(is_title) { left - em } else { nearest.unwrap_or(left) };
            note.legend = Some((tops.fold(bottom, f64::max), lane));
        }
        (note, row)
    };
    rows.into_iter().map(note).collect()
}

/// Finds the caption of a figure whose number stands apart, and the legend
/// that follows it.
pub fn recover_bands(lines: &Lines, blocks: &mut Vec<Block>, rules: &[Rule]) {
    let mut removed: BTreeSet<usize> = BTreeSet::new();
    let images: Vec<usize> = (0..blocks.len()).filter(|i| blocks[*i].kind == Kind::Image).collect();
    for image in images {
        let a = blocks[image].bbox;
        let is_seed = |i: &usize| {
            let (block, b) = (&blocks[*i], &blocks[*i].bbox);
            !block.lines.is_empty()
                && b[0] < a[2]
                && is_caption(&block.content)
                && re!(r"(?i)^\s*(?:fig(?:ure)?\.?|diagram|图)\s*(?:\d+[A-Za-z]?|[IVX]+)[.:：]?\s*\Z")
                    .is_match(&block.content)
                && ((b[3] - a[1]).abs() < 1.5 * block.em() || 0.0 <= b[1] - a[3] && b[1] - a[3] < 4.0 * block.em())
        };
        let distance = |b: &BBox| (b[3] - a[1]).abs().min((b[1] - a[3]).abs());
        let seeds = (0..blocks.len()).filter(is_seed);
        let Some(seed) = geom::first_min(seeds, |i| distance(&blocks[*i].bbox)) else { continue };
        let em = blocks[seed].em();
        let is_leading = blocks[seed].bbox[3] <= a[1] + em;
        blocks[image].number = Some(image);
        blocks[seed].kind = Kind::Caption;
        blocks[seed].note_of = Some(image);
        let is_below = |i: &usize| {
            let block = &blocks[*i];
            *i != image
                && !removed.contains(i)
                && !block.lines.is_empty()
                && matches!(block.kind, Kind::Text | Kind::ParagraphTitle | Kind::Caption | Kind::Footnote)
                && block.bbox[1] >= a[3] - 0.25 * em
                && geom::overlap_x(&block.bbox, &a) >= 0.5
        };
        let mut below: Vec<usize> = (0..blocks.len()).filter(is_below).collect();
        below.sort_by(|i, j| geom::by_top(&blocks[*i].bbox, &blocks[*j].bbox));
        let Some(first) = below.first().map(|first| blocks[if is_leading { *first } else { seed }].bbox) else {
            continue;
        };
        if first[1] - a[3] > 4.0 * em {
            continue;
        }
        let mut band = Band { left: first[0], right: first[2].max(a[2]), bottom: first[1], em };
        if !is_leading {
            let rows = below.iter().map(|i| &blocks[*i].bbox).filter(|b| b[1] <= first[3] + em);
            band.right = rows.fold(band.right, |right, b| right.max(b[2]));
        }
        let mut group = Vec::new();
        for i in below {
            let (block, b) = (&blocks[i], &blocks[i].bbox);
            if b[0] < band.left - em || b[2] > band.right + em {
                continue;
            }
            if b[1] - band.bottom > 1.4 * em
                || is_leading && geom::width(b) < 0.65 * (band.right - band.left)
                || i != seed && is_caption(&block.content)
                || is_note(&block.content)
            {
                break;
            }
            group.push(i);
            band.bottom = band.bottom.max(b[3]);
        }
        if group.is_empty() {
            continue;
        }
        let mut caption = join_blocks(blocks, &group, false);
        caption.content = text_like(&lines.view(&caption.lines), std::mem::take(&mut caption.content));
        caption.kind = Kind::Caption;
        caption.note_of = Some(image);
        removed.extend(group);
        blocks.push(caption);
        if is_leading {
            for (mut note, row) in legend(blocks, &removed, &band, rules) {
                note.note_of = Some(image);
                blocks.push(note);
                removed.extend(row);
            }
        }
    }
    let mut index = 0;
    blocks.retain(|_| {
        index += 1;
        !removed.contains(&(index - 1))
    });
}
