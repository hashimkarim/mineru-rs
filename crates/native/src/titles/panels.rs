//! Titles of panels that stand side by side, or above and below figures.

use std::collections::BTreeSet;

use pyext::re;

use super::{by_place, hull_of, is_title_or_open, set_title, words};
use crate::geom::{self, BBox};
use crate::model::{Id, Lines};

struct Run {
    seed: Id,
    rows: Vec<Id>,
    bbox: BBox,
}

fn ends_sentence(text: &str) -> bool {
    re!(r"[.!?。！？;；]$").is_match(pyext::strip(text))
}

/// The rows of a title that begins with a line.
fn title_rows(lines: &Lines, ordered: &[Id], seed: Id) -> Vec<Id> {
    let (first, mut rows) = (&lines[seed], vec![seed]);
    let em = first.height;
    let mut count = words(&first.text);
    for id in ordered {
        let (line, above) = (&lines[*id], &lines[rows[rows.len() - 1]].bbox);
        if *id != seed
            && line.is_upright()
            && line.bbox[1] > above[1]
            && is_title_or_open(line)
            && line.font == first.font
            && (line.bbox[0] - first.bbox[0]).abs() <= 0.3 * em
            && (0.9 * em..=1.1 * em).contains(&line.height)
            && (-0.2 * em..=0.8 * em).contains(&(line.bbox[1] - above[3]))
            && count + words(&line.text) <= 22
            && !ends_sentence(&line.text)
        {
            rows.push(*id);
            count += words(&line.text);
            if rows.len() == 3 {
                break;
            }
        }
    }
    rows
}

fn set_titles(lines: &mut Lines, runs: &[&Run]) {
    for run in runs {
        let band = lines[run.seed].source;
        for id in &run.rows {
            set_title(&mut lines[*id], band);
        }
    }
}

pub fn classify_panels(lines: &mut Lines, ids: &[Id], images: &[BBox], page_width: f64) {
    let ordered = by_place(lines, ids);
    let is_seed = |id: &&Id| {
        let l = &lines[**id];
        l.is_upright()
            && is_title_or_open(l)
            && !l.cannot_be_title
            && l.font.is_some()
            && (2..=12).contains(&words(&l.text))
            && !ends_sentence(&l.text)
    };
    let mut runs: Vec<Run> = Vec::new();
    let mut used: BTreeSet<Id> = BTreeSet::new();
    for seed in ordered.iter().filter(is_seed) {
        if used.contains(seed) {
            continue;
        }
        let rows = title_rows(lines, &ordered, *seed);
        used.extend(&rows);
        runs.push(Run { seed: *seed, bbox: hull_of(&lines.view(&rows)), rows });
    }
    for run in &runs {
        let (seed, b) = (&lines[run.seed], run.bbox);
        let em = seed.height;
        let is_above = |id: &Id| {
            let l = &lines[*id];
            *id != run.seed
                && l.is_upright()
                && (l.bbox[0] - b[0]).abs() <= 0.3 * em
                && (1.1 * em..=1.5 * em).contains(&l.height)
                && (-0.1 * em..=0.8 * em).contains(&(b[1] - l.bbox[3]))
        };
        if ids.iter().any(is_above) {
            continue;
        }
        let is_heavy = |id: Id| lines[id].weight.unwrap_or(0.0) >= 600.0;
        let looks_same = |other: &&Run| {
            let l = &lines[other.seed];
            l.font == seed.font && (0.9 * em..=1.1 * em).contains(&l.height)
        };
        let is_below =
            |other: &&Run| looks_same(other) && is_heavy(other.seed) && (other.bbox[0] - b[0]).abs() <= 0.3 * em;
        let has_figure = |other: &&Run| {
            let c = &other.bbox;
            images.iter().any(|v| {
                v[0] <= c[0] + em
                    && v[2] >= c[2] - em
                    && ((0.0..=3.0 * em).contains(&(c[1] - v[3])) || (0.0..=3.0 * em).contains(&(v[1] - c[3])))
                    && geom::height(v) >= 3.0 * em
            })
        };
        let below: Vec<&Run> = if is_heavy(run.seed) && geom::width(&b) <= 0.25 * page_width {
            runs.iter().filter(is_below).collect()
        } else {
            Vec::new()
        };
        let mut beside: Vec<&Run> =
            runs.iter().filter(looks_same).filter(|other| (other.bbox[1] - b[1]).abs() <= 0.5 * em).collect();
        beside.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        let has_content = |i: usize| {
            let (other, c) = (beside[i], beside[i].bbox);
            let right = beside.get(i + 1).map_or(page_width, |next| next.bbox[0] - em);
            let is_text = |id: &Id| {
                let l = &lines[*id];
                !other.rows.contains(id)
                    && l.kind.is_none()
                    && (l.bbox[0] - c[0]).abs() <= 0.4 * em
                    && c[3] <= l.bbox[1]
                    && l.bbox[1] <= c[3] + 3.0 * em
                    && l.bbox[2] < right
                    && l.height <= 0.9 * em
                    && words(&l.text) >= 4
            };
            let is_figure = |v: &BBox| {
                (v[0] - c[0]).abs() <= 1.5 * em
                    && c[3] <= v[1]
                    && v[1] <= c[3] + 4.0 * em
                    && v[2] <= right
                    && geom::height(v) >= 3.0 * em
            };
            ids.iter().any(is_text) || images.iter().any(is_figure)
        };
        let are_panels = beside.len() >= 2
            && beside.windows(2).all(|w| w[1].bbox[0] - w[0].bbox[2] >= 2.0 * em)
            && (0..beside.len()).all(has_content);
        if are_panels {
            set_titles(lines, &beside);
        }
        if below.len() >= 2 && below.iter().all(has_figure) {
            set_titles(lines, &below);
        }
    }
}
