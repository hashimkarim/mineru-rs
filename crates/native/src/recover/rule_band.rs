//! Tables with rules above and below the head and at the end, whose rows are
//! full: the port of `rule_band.py`.

use std::collections::BTreeSet;

use super::candidate::{self, Candidate, Options, Origin, Spec, plain_grid};
use super::columns::{Columns, has_formula, has_stable_gutters, is_token_split, occupancy};
use super::text::{Row, Text};
use super::{Input, distinct};

pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    let [width, height] = input.size();
    let strokes = input.strokes();
    let tolerance = (0.15 * text.em).max(1.0);
    let rails = distinct(strokes.iter().filter(|r| r.is_horizontal && r.length() >= 0.9 * width).map(|r| r.at));
    let [first, bottom, last] = rails[..] else { return None };
    let is_divider = strokes.iter().any(|r| !r.is_horizontal && tolerance < r.at && r.at < width - tolerance);
    if first > tolerance || height - last > tolerance || is_divider {
        return None;
    }
    let head: Vec<&Row> = text.rows.iter().filter(|r| r.bbox[3] <= bottom + 0.5).collect();
    let body: Vec<&Row> = text.rows.iter().filter(|r| r.bbox[1] >= bottom - 0.5).collect();
    if !(1..=3).contains(&head.len())
        || body.len() < 3
        || head.len() + body.len() != text.rows.len()
        || has_formula(text, bottom)
    {
        return None;
    }
    let columns = Columns::new(input, text, &strokes)?;
    let (tracks, cols) = (&columns.tracks, columns.count());
    let occupied: Vec<BTreeSet<usize>> = body.iter().map(|r| occupancy(text, r, tracks)).collect();
    let full: BTreeSet<usize> = (0..cols).collect();
    let common: BTreeSet<usize> = full.iter().copied().filter(|c| occupied.iter().all(|o| o.contains(c))).collect();
    // The first columns may be filled only once for several rows.
    let prefix = common.first().copied().unwrap_or(0);
    let mut starts: Vec<usize> = Vec::new();
    if prefix > 0 {
        starts = (0..body.len()).filter(|i| occupied[*i] == full).collect();
        if prefix < 2
            || cols - prefix < 2
            || common.len() != cols - prefix
            || starts.len() < 3
            || starts[0] != 0
            || occupied.iter().any(|o| *o != full && *o != common)
        {
            return None;
        }
        starts.push(body.len());
        if starts.windows(2).any(|w| w[1] - w[0] < 2) {
            return None;
        }
    } else if occupied.iter().any(|o| *o != full) || head.len() == 1 {
        return None;
    }
    let in_head: Vec<BTreeSet<usize>> = head.iter().map(|r| occupancy(text, r, tracks)).collect();
    if in_head.iter().flatten().collect::<BTreeSet<_>>().len() != cols
        || in_head.len() > 1 && in_head[in_head.len() - 1] != full
        || is_token_split(head.iter().copied(), tracks, (0.05 * text.width).max(0.25))
        || !has_stable_gutters(text, tracks, &columns.physical, bottom)
        || body.windows(2).any(|w| w[0].bbox[3] > w[1].bbox[1] + 0.5)
    {
        return None;
    }
    let mut ys = vec![bottom];
    ys.extend(body.windows(2).map(|w| (w[0].bbox[3] + w[1].bbox[1]) / 2.0));
    ys.push(height);
    let mut specs = plain_grid(tracks, &[0.0, bottom], 0);
    for i in 0..body.len() {
        for col in 0..cols {
            let end = match starts.iter().position(|s| *s == i) {
                _ if col >= prefix => i + 1,
                Some(at) => starts[at + 1],
                None => continue,
            };
            let bbox = [tracks[col], ys[i], tracks[col + 1], ys[end]];
            specs.push(Spec { rowspan: end - i, ..Spec::single(i + 1, col, bbox) });
        }
    }
    let options = Options { issues: vec!["evidence=physical_header_band"], uses_index: true, ..Options::default() };
    candidate::build(Origin::SparseMultiline, body.len() + 1, cols, &specs, text, options).filter(Candidate::is_sound)
}
