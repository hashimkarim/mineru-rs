//! Lines that were cut between words: the port of
//! `layout_spatial_confidence.py`.

use blocks::block::{Block, Kind};

use super::{bbox, is_upright, letters, lines};
use crate::geom::{self, BBox};

#[derive(Clone)]
struct Piece {
    center: f64,
    height: f64,
    bbox: BBox,
    /// The width of a character.
    advance: f64,
    text: String,
}

struct Split {
    bbox: BBox,
    cuts: Vec<f64>,
    advance: f64,
}

fn split_lines(blocks: &[Block]) -> Vec<Split> {
    let is_owner =
        |b: &&Block| matches!(b.kind, Kind::Table | Kind::Image | Kind::Chart | Kind::Code | Kind::Algorithm);
    let owners: Vec<BBox> = blocks.iter().filter(is_owner).filter_map(bbox).collect();
    let mut pieces: Vec<Piece> = Vec::new();
    for block in blocks.iter().filter(|b| matches!(b.kind, Kind::Text | Kind::ParagraphTitle) && is_upright(b)) {
        let Some(b) = bbox(block) else { continue };
        let height = geom::height(&b);
        if height > 0.06 || owners.iter().any(|owner| geom::share_in(&b, owner) >= 0.8) {
            continue;
        }
        if lines(block).len() > 1 {
            let centers = || lines(block).iter().filter_map(|l| geom::coerce(*l)).map(|l| geom::center_y(&l));
            if let (Some(low), Some(high)) = (geom::smallest(centers()), geom::largest(centers()))
                && high - low > 0.5 * height
            {
                continue;
            }
        }
        let text = pyext::strip(&block.plain()).to_string();
        if letters(&text) > 0 {
            let advance = geom::width(&b) / pyext::len(&text) as f64;
            pieces.push(Piece { center: geom::center_y(&b), height, bbox: b, advance, text });
        }
    }
    let key = |p: &Piece| [p.center, p.height, p.bbox[0], p.bbox[1], p.bbox[2], p.bbox[3], p.advance];
    let compare = |a: &Piece, b: &Piece| {
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.text.cmp(&b.text))
    };
    pieces.sort_by(compare);
    let mut bands: Vec<Vec<Piece>> = Vec::new();
    for piece in pieces {
        match bands.last_mut() {
            Some(band) if piece.center - band[0].center <= 0.48 * piece.height.max(band[0].height) => band.push(piece),
            _ => bands.push(vec![piece]),
        }
    }
    let mut out = Vec::new();
    for mut band in bands {
        band.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        let mut chain: Vec<Piece> = Vec::new();
        for piece in band {
            if let Some(last) = chain.last() {
                let gap = piece.bbox[0] - last.bbox[2];
                let advance = piece.advance.min(last.advance);
                let is_similar = piece.height.min(last.height) >= 0.48 * piece.height.max(last.height);
                if !is_similar || !(-0.35 * advance <= gap && gap <= 1.5 * advance) {
                    out.extend(joined(&chain));
                    chain.clear();
                }
            }
            chain.push(piece);
        }
        out.extend(joined(&chain));
    }
    out.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    out
}

fn joined(chain: &[Piece]) -> Option<Split> {
    if chain.len() < 3 {
        return None;
    }
    let text: String = chain.iter().map(|p| &*p.text).collect();
    let count = letters(&text);
    if count < 16 || (count as f64) < 0.65 * pyext::len(&text) as f64 {
        return None;
    }
    Some(Split {
        bbox: geom::hull(chain.iter().map(|p| &p.bbox))?,
        cuts: chain[1..].iter().map(|p| p.bbox[0]).collect(),
        advance: geom::median(chain.iter().map(|p| p.advance)),
    })
}

fn has_cut(cuts: &[f64], x: f64, tolerance: f64) -> bool {
    cuts.get(cuts.partition_point(|cut| *cut < x - tolerance)).is_some_and(|cut| *cut <= x + tolerance)
}

/// The points for lines of one column that are cut in different places.
pub fn points(blocks: &[Block]) -> i32 {
    if blocks.len() < 6 {
        return 0;
    }
    let lines = split_lines(blocks);
    let mut best = 0;
    for (i, first) in lines.iter().enumerate() {
        let [left, top, right, bottom] = first.bbox;
        let (height, width) = (bottom - top, right - left);
        let mut group = vec![first];
        for line in &lines[i + 1..] {
            let [x, y, end, base] = line.bbox;
            if y - top > 10.0 * height {
                break;
            }
            if y - group[group.len() - 1].bbox[1] < 0.6 * height
                || !(0.65 * height <= base - y && base - y <= 1.55 * height)
            {
                continue;
            }
            let own = end - x;
            if width.min(own) >= 0.4 * width.max(own) && right.min(end) - left.max(x) >= 0.7 * width.min(own) {
                group.push(line);
            }
        }
        if group.len() < 2 {
            continue;
        }
        let (mut cuts, mut rows) = (0, 0);
        for (at, line) in group.iter().enumerate() {
            let is_loose = |x: &&f64| {
                let others = group.iter().enumerate().filter(|(i, _)| *i != at);
                let aligned = others.filter(|(_, o)| has_cut(&o.cuts, **x, line.advance.min(o.advance))).count();
                2 * aligned < group.len()
            };
            let count = line.cuts.iter().filter(is_loose).count();
            rows += usize::from(count > 0);
            cuts += count.min(4);
        }
        if rows >= 2 {
            best = best.max(60.min(3 * cuts as i32));
        }
    }
    best
}
