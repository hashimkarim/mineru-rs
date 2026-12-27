//! Boxes of glyphs that are much higher than their ink: the port of
//! `ink_geometry.py`.

use std::collections::HashMap;

use super::text::{Glyph, visual_rows};
use super::{Input, hull};
use crate::geom::{self, BBox};

struct Anchor {
    source: usize,
    baseline: f64,
    ink: BBox,
    bbox: BBox,
    inflation: f64,
}

struct Band {
    baseline: f64,
    height: f64,
    ink: BBox,
    bbox: BBox,
    inflation: f64,
}

fn body_height(mut heights: Vec<f64>) -> f64 {
    heights.sort_by(f64::total_cmp);
    heights[(0.75 * heights.len() as f64).ceil() as usize - 1]
}

fn bands(mut anchors: Vec<&Anchor>, body: f64) -> Vec<Band> {
    anchors.sort_by(|a, b| {
        geom::order(a.baseline, b.baseline).then(geom::order(a.ink[0], b.ink[0])).then(a.source.cmp(&b.source))
    });
    let mut groups: Vec<Vec<&Anchor>> = Vec::new();
    for anchor in anchors {
        let fits = |group: &&mut Vec<&Anchor>| {
            (anchor.baseline - geom::median(group.iter().map(|a| a.baseline))).abs() <= 0.15 * body
        };
        match groups.last_mut().filter(fits) {
            Some(group) => group.push(anchor),
            None => groups.push(vec![anchor]),
        }
    }
    let band = |group: Vec<&Anchor>| {
        let bounds = hull(group.iter().map(|a| &a.bbox));
        let edge = |i: usize| geom::median(group.iter().map(|a| a.bbox[i]));
        Band {
            baseline: geom::median(group.iter().map(|a| a.baseline)),
            height: body_height(group.iter().map(|a| geom::height(&a.ink)).collect()),
            ink: hull(group.iter().map(|a| &a.ink)),
            bbox: [bounds[0], edge(1), bounds[2], edge(3)],
            inflation: geom::median(group.iter().map(|a| a.inflation)),
        }
    };
    groups.into_iter().filter(|g| g.len() >= 2).map(band).collect()
}

/// Whether the border of a cell runs between two bands.
fn has_border(upper: &Band, lower: &Band, input: &Input) -> bool {
    if input.angle != 0 {
        return false;
    }
    let [x, y, end, _] = input.bbox;
    let (left, right) = (x + upper.ink[0].max(lower.ink[0]), x + upper.ink[2].min(lower.ink[2]));
    let (top, bottom) = (y + upper.ink[3], y + lower.ink[1]);
    let tolerance = 0.15 * upper.height.min(lower.height);
    input.rules.iter().filter(|r| r.is_horizontal).any(|rule| {
        let b = &rule.bbox;
        if b[1] < top || b[3] > bottom || b[0] > left || b[2] < right || b[0] < x - tolerance || b[2] > end + tolerance
        {
            return false;
        }
        let meets = |at: f64| {
            input.rules.iter().any(|v| {
                !v.is_horizontal
                    && v.bbox[1] <= y + upper.ink[1]
                    && v.bbox[3] >= y + lower.ink[3]
                    && (geom::center_x(&v.bbox) - at).abs() <= tolerance
            })
        };
        meets(b[0]) && meets(b[2])
    })
}

/// Whether the boxes put two lines of text on one row.
fn are_two_lines(upper: &Band, lower: &Band, em: f64, input: &Input) -> bool {
    let (small, large) = (upper.height.min(lower.height), upper.height.max(lower.height));
    if upper.inflation.min(lower.inflation) < 2.0
        || small < 2.0 / 3.0 * large
        || lower.baseline - upper.baseline < large
        || lower.ink[1] - upper.ink[3] < 0.1 * small
    {
        return false;
    }
    let common = upper.ink[2].min(lower.ink[2]) - upper.ink[0].max(lower.ink[0]);
    common >= 0.5 * geom::width(&upper.ink).min(geom::width(&lower.ink))
        && (visual_rows(vec![upper.bbox, lower.bbox], vec![0, 1], em).len() == 1 || has_border(upper, lower, input))
}

/// The ink of each glyph by its character.
fn inks(input: &Input, glyphs: &[Glyph]) -> Option<HashMap<usize, BBox>> {
    let wanted: HashMap<usize, ()> = glyphs.iter().map(|g| (g.source, ())).collect();
    if wanted.len() != glyphs.len() || glyphs.iter().any(|g| g.direction != Some(0)) {
        return None;
    }
    let mut boxes = HashMap::new();
    for c in input.chars.iter().filter(|c| wanted.contains_key(&c.index)) {
        let local = input.local(&geom::coerce(c.tight?)?)?;
        if boxes.insert(c.index, local).is_some() {
            return None;
        }
    }
    (boxes.len() == glyphs.len()).then_some(boxes)
}

/// Fits the boxes to the ink if they join lines that are apart.
pub fn fit(input: &Input, glyphs: &[Glyph], rows: &[Vec<usize>], em: f64) -> Option<Vec<Glyph>> {
    if rows.iter().all(|row| row.len() < 4) {
        return None;
    }
    let inks = inks(input, glyphs)?;
    let anchor = |g: &Glyph| {
        let origin = g.origin.filter(|_| g.text.chars().any(pyext::is_alnum))?;
        let ink = inks[&g.source];
        let inflation = geom::height(&g.bbox) / geom::height(&ink);
        Some(Anchor { source: g.source, baseline: origin[1], ink, bbox: g.bbox, inflation })
    };
    let anchors: Vec<Option<Anchor>> = glyphs.iter().map(anchor).collect();
    if anchors.iter().flatten().count() < 4 {
        return None;
    }
    let body = body_height(anchors.iter().flatten().map(|a| geom::height(&a.ink)).collect());
    let is_joined = |row: &Vec<usize>| {
        let bands = bands(row.iter().filter_map(|i| anchors[*i].as_ref()).collect(), body);
        (0..bands.len()).any(|i| bands[i + 1..].iter().any(|lower| are_two_lines(&bands[i], lower, em, input)))
    };
    if !rows.iter().any(is_joined) {
        return None;
    }
    let fitted = |g: &Glyph| {
        let ink = inks[&g.source];
        Glyph { bbox: [g.bbox[0], ink[1], g.bbox[2], ink[3]], ..g.clone() }
    };
    Some(glyphs.iter().map(fitted).collect())
}
