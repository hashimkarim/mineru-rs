//! Splits a paragraph into the entries of a list: the port of
//! `local_lists.py`.

use pdfdoc::paths::PathInfo;
use pyext::re;

use crate::block::Block;
use crate::geom::{self, BBox};
use crate::join;
use crate::lanes;
use crate::model::{Id, Kind, Line, Lines};

/// Whether a drawing may be a bullet.
pub fn may_be_bullet(path: &PathInfo) -> bool {
    path.filled && !path.stroked && path.rectangles.is_empty() && (8..=100).contains(&path.segments)
}

fn bullet(line: &Line, bullets: &[BBox], em: f64) -> Option<BBox> {
    let is_beside = |b: &&BBox| {
        let (width, height) = (geom::width(b), geom::height(b));
        (0.12 * em..=0.5 * em).contains(&width)
            && (0.12 * em..=0.5 * em).contains(&height)
            && (0.8..=1.2).contains(&(width / height))
            && (0.2 * em..=2.0 * em).contains(&(line.bbox[0] - b[2]))
            && ((b[1] + b[3] - line.bbox[1] - line.bbox[3]) / 2.0).abs() <= 0.4 * em
    };
    bullets.iter().find(is_beside).copied()
}

/// The list in a paragraph and its entries, if it holds one.
fn read(lines: &Lines, block: &Block, bullets: &[BBox]) -> Option<Vec<Block>> {
    let mut ids: Vec<Id> = block.lines.clone();
    ids.sort_by(|a, b| geom::by_top(&lines[*a].bbox, &lines[*b].bbox));
    let rows = lines.view(&ids);
    if block.kind != Kind::Text || rows.len() < 3 || rows.iter().any(|l| l.angle != 0) {
        return None;
    }
    let height = |l: &Line| lanes::scale(l, &l.bbox);
    let em = geom::median(rows.iter().map(|l| height(l)));
    if em <= 0.0
        || rows.iter().any(|l| !(0.85 * em..=1.15 * em).contains(&height(l)))
        || rows.windows(2).any(|w| !(-0.3 * em..=0.7 * em).contains(&(w[1].bbox[1] - w[0].bbox[3])))
    {
        return None;
    }
    let letter = |l: &Line| re!(r"^\s*([a-z])[.)]\s+\S").captures(&l.text)?.get(1)?.as_str().bytes().next();
    let letters: Vec<(usize, u8)> = rows.iter().enumerate().filter_map(|(i, l)| Some((i, letter(l)?))).collect();
    let has_letters = letters.len() >= 3 && letters[0].0 == 0 && letters.windows(2).all(|w| w[1].1 == w[0].1 + 1);
    let dots: Vec<Option<BBox>> = rows.iter().map(|l| bullet(l, bullets, em)).collect();
    let starts: Vec<usize> = if has_letters {
        letters.iter().map(|(i, _)| *i).collect()
    } else {
        (0..rows.len()).filter(|i| dots[*i].is_some()).collect()
    };
    if starts.len() < 3
        || starts[0] != 0
        || starts.iter().any(|i| (rows[*i].bbox[0] - rows[0].bbox[0]).abs() > 0.2 * em || rows[*i].font != rows[0].font)
    {
        return None;
    }
    let ends = starts[1..].iter().copied().chain([rows.len()]);
    let mut entries = Vec::new();
    for (start, end) in starts.iter().copied().zip(ends) {
        let members = &rows[start..end];
        if members.iter().any(|l| !(-0.2 * em..=2.0 * em).contains(&(l.bbox[0] - rows[start].bbox[0]))) {
            return None;
        }
        let mut entry = block.clone();
        entry.content = join::raw_lines(members.iter().map(|l| &*l.text));
        entry.lines = ids[start..end].to_vec();
        entry.local_lines = members.iter().map(|l| l.bbox).collect();
        entry.local_inks = entry.local_lines.clone();
        entry.heights = members.iter().map(|l| height(l)).collect();
        entry.has_ink = false;
        let dot = dots[start].filter(|_| !has_letters);
        entry.bbox = geom::hull(entry.local_lines.iter().chain(&dot))?;
        entries.push(entry);
    }
    let whole = geom::hull(entries.iter().map(|entry| &entry.bbox))?;
    entries.insert(0, Block::new(Kind::List, whole, 0, String::new()));
    Some(entries)
}

/// Splits paragraphs that are lists. `bullets` are the drawings that may stand
/// before their entries.
pub fn split(lines: &Lines, blocks: Vec<Block>, bullets: &[BBox]) -> Vec<Block> {
    blocks.into_iter().flat_map(|block| read(lines, &block, bullets).unwrap_or_else(|| vec![block])).collect()
}
