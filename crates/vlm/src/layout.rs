//! What the model says about a whole page: the kinds and places of its
//! blocks, in reading order.

use blocks::block::{BBox, Kind};
use pyext::log::Logger;
use pyext::re;

use crate::Block;

const LOG: Logger = Logger("vlm");

fn intersection(a: &BBox, b: &BBox) -> f64 {
    let (w, h) = (a[2].min(b[2]) - a[0].max(b[0]), a[3].min(b[3]) - a[1].max(b[1]));
    if w <= 0.0 || h <= 0.0 { 0.0 } else { w * h }
}

/// Which share of `inner` lies in `outer`.
pub(crate) fn cover(inner: &BBox, outer: &BBox) -> f64 {
    let area = (inner[2] - inner[0]).max(0.0) * (inner[3] - inner[1]).max(0.0);
    if area == 0.0 { 0.0 } else { intersection(inner, outer) / area }
}

/// The blocks of some kinds that lie in another one of other kinds.
pub(crate) fn covered(blocks: &[Block], kinds: &[Kind], outer: &[Kind]) -> Vec<bool> {
    let is_in = |at: usize, block: &Block| {
        let mut others = blocks.iter().enumerate().filter(|(i, b)| *i != at && outer.contains(&b.kind));
        kinds.contains(&block.kind) && others.any(|(_, other)| cover(&block.bbox, &other.bbox) >= 0.9)
    };
    blocks.iter().enumerate().map(|(at, block)| is_in(at, block)).collect()
}

/// Whether two blocks of a kind are the same one, found twice.
fn is_same(a: &Block, b: &Block) -> bool {
    let area = |b: &BBox| (b[2] - b[0]) * (b[3] - b[1]);
    let common = intersection(&a.bbox, &b.bbox);
    let union = pyext::fsum([area(&a.bbox), area(&b.bbox), -common]);
    (a.kind, a.angle) == (b.kind, b.angle) && union > 0.0 && common / union > 0.9
}

/// Coordinates from 0 to 1000 as shares of the page.
fn place(corners: [&str; 4]) -> Option<BBox> {
    let [x0, y0, x1, y1] = corners.map(|text| pyext::parse_int(text).filter(|v| (0..=1000).contains(v)));
    let (x0, y0, x1, y1) = (x0?, y0?, x1?, y1?);
    let bbox = [x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)];
    (x0 != x1 && y0 != y1).then(|| bbox.map(|v| v as f64 / 1000.0))
}

pub fn parse(answer: &str) -> Vec<Block> {
    let pattern = re!(concat!(
        r"(?s)<\|box_start\|>(\d+)\s+(\d+)\s+(\d+)\s+(\d+)<\|box_end\|><\|ref_start\|>(\w+?)<\|ref_end\|>",
        r"(?:(<\|rotate_(?:up|right|down|left)\|>))?(.*?)(?=<\|box_start\|>|\Z)"
    ));
    let mut out: Vec<Block> = Vec::new();
    let mut is_known = false;
    for found in pattern.captures_all(answer) {
        is_known = true;
        let Some(bbox) = place([&found[1], &found[2], &found[3], &found[4]]) else {
            LOG.warning(&format!("a block without a size is left out: {}", &found[0]));
            continue;
        };
        let kind = match &*found[5].to_lowercase() {
            "unknown" => Kind::Image,
            "inline_formula" => continue,
            name => match Kind::named(name).filter(|kind| is_answer(*kind)) {
                Some(kind) => kind,
                None => {
                    LOG.warning(&format!("a block of an unknown kind is left out: {}", &found[0]));
                    continue;
                }
            },
        };
        let angle = found.get(6).map(|turn| match turn.as_str() {
            "<|rotate_right|>" => 90,
            "<|rotate_down|>" => 180,
            "<|rotate_left|>" => 270,
            _ => 0,
        });
        let merges = kind == Kind::Text && found[7].contains("txt_contd_tgt");
        let block = Block { angle, merges, ..Block::new(kind, bbox) };
        if !out.iter().any(|known| is_same(&block, known)) {
            out.push(block);
        }
    }
    if !is_known && !pyext::strip(answer).is_empty() {
        LOG.warning("the model did not answer with blocks");
    }
    let mut is_inner = covered(&out, &[Kind::Text, Kind::Equation, Kind::EquationBlock], &[Kind::Table]).into_iter();
    out.retain(|_| is_inner.next() == Some(false));
    out
}

/// Whether the model may say that a block is of a kind.
fn is_answer(kind: Kind) -> bool {
    use Kind::*;
    !matches!(
        kind,
        ImageBody | TableBody | ChartBody | ChartCaption | ChartFootnote | CodeBody | AlgorithmBody | CodeFootnote
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_of_a_page() {
        let block = |b: &str, kind: &str, rest: &str| {
            format!("<|box_start|>{b}<|box_end|><|ref_start|>{kind}<|ref_end|>{rest}\n")
        };
        let answer = block("100 100 900 200", "text", "<|rotate_up|><|txt_contd_tgt|>")
            + &block("101 100 900 200", "text", "<|rotate_up|>")
            + &block("900 500 100 300", "table", "<|rotate_left|>")
            + &block("200 350 300 400", "equation", "<|rotate_up|>")
            + &block("0 0 0 10", "text", "")
            + &block("0 0 9 1001", "text", "");
        let blocks = parse(&answer);
        assert_eq!(blocks.len(), 2);
        assert!(blocks[0].merges);
        assert_eq!((blocks[1].kind, blocks[1].angle), (Kind::Table, Some(270)));
        assert_eq!(blocks[1].bbox, [0.1, 0.3, 0.9, 0.5]);
    }
}
