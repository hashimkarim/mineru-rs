//! Tables with two columns of numbers and values that stand between them for
//! both: the port of `centered_values.py`.

use pyext::re;

use super::candidate::{Candidate, Spec, build_complete};
use super::text::{Row, Text, Token};
use super::{Input, Stroke, is_numeric_value};
use crate::geom;

fn center(token: &Token) -> f64 {
    geom::center_x(&token.bbox)
}

pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    if text.rows.len() < 6 || input.rules.len() < 4 {
        return None;
    }
    let [width, height] = input.size();
    let em = text.em;
    let strokes = input.strokes();
    let (mut horizontal, vertical): (Vec<&Stroke>, Vec<&Stroke>) = strokes.iter().partition(|r| r.is_horizontal);
    horizontal.sort_by(|a, b| geom::order(a.at, b.at));
    let [first, middle, last] = horizontal[..] else { return None };
    if first.at > 0.4 * em || height - last.at > 0.4 * em || horizontal.iter().any(|r| r.length() < 0.93 * width) {
        return None;
    }
    let (head, body) = text.rows.split_first()?;
    let edge = middle.at;
    if head.tokens.len() != 3
        || head.bbox[3] > edge
        || edge > body[0].bbox[1]
        || body[body.len() - 1].bbox[3] > last.at
        || body.iter().any(|r| !matches!(r.tokens.len(), 2 | 3))
    {
        return None;
    }
    let full: Vec<&Row> = body.iter().filter(|r| r.tokens.len() == 3).collect();
    let is_value =
        |t: &Token| is_numeric_value(&t.text) || re!(r"^[+−-]?\d+(?:\.\d+)?[Ee][+−-]?\d+\Z").is_match(&t.text);
    if full.len() < 3 || body.len() - full.len() < 2 || !full.iter().all(|r| r.tokens[1..].iter().all(is_value)) {
        return None;
    }
    let [left, right] = [1, 2].map(|i| geom::median(full.iter().map(|r| center(&r.tokens[i]))));
    let tolerance = 0.18 * em;
    let split = (left + right) / 2.0;
    let is_off =
        |r: &Row| (center(&r.tokens[1]) - left).abs() > tolerance || (center(&r.tokens[2]) - right).abs() > tolerance;
    if right - left < 2.0 * em || full.iter().any(|r| is_off(r)) || is_off(head) {
        return None;
    }
    let label_end = geom::largest(text.rows.iter().map(|r| r.tokens[0].bbox[2]))?;
    let value_start = geom::smallest(text.rows.iter().map(|r| r.tokens[1].bbox[0]))?;
    let (start, end) = (body[0].bbox[1], body[body.len() - 1].bbox[3]);
    let is_stub = |r: &&&Stroke| {
        label_end < r.at && r.at < value_start && end.min(r.end) - start.max(r.start) >= 0.8 * (end - start)
    };
    let mut stubs = vertical.iter().filter(is_stub);
    let stub = stubs.next().filter(|_| stubs.next().is_none())?.at;
    let (mut shared, mut wide) = (0, 0);
    let mut is_shared = vec![false];
    for row in body {
        let token = &row.tokens[1];
        let (b, x) = (&token.bbox, center(token));
        let is_single = row.tokens.len() == 3
            || (x - split).abs() > tolerance
                && ((x - left).abs() <= tolerance && b[2] <= split || (x - right).abs() <= tolerance && b[0] >= split);
        if !is_single {
            let is_crossed = |r: &&Stroke| left < r.at && r.at < right && r.start < row.bbox[3] && row.bbox[1] < r.end;
            if (x - split).abs() > tolerance || vertical.iter().any(is_crossed) {
                return None;
            }
            shared += 1;
            wide += usize::from(b[0] < split - em && split + em < b[2]);
        }
        is_shared.push(!is_single);
    }
    if shared < 2 || wide == 0 || body.windows(2).any(|w| w[0].bbox[3] > w[1].bbox[1]) {
        return None;
    }
    let mut ys = vec![0.0, edge];
    ys.extend(body.windows(2).map(|w| (w[0].bbox[3] + w[1].bbox[1]) / 2.0));
    ys.push(height);
    let xs = [0.0, stub, split, width];
    let mut specs = Vec::new();
    for (row, is_shared) in is_shared.into_iter().enumerate() {
        let cells: &[(usize, usize)] = if is_shared { &[(0, 1), (1, 3)] } else { &[(0, 1), (1, 2), (2, 3)] };
        specs.extend(
            cells
                .iter()
                .map(|(a, b)| Spec { colspan: b - a, ..Spec::single(row, *a, [xs[*a], ys[row], xs[*b], ys[row + 1]]) }),
        );
    }
    build_complete(&specs, text, "evidence=centered_body_values", false)
}
