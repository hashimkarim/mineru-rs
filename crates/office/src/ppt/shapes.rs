//! The shapes of a slide with their places, and tables made of them.

use std::collections::HashMap;

use super::Reader;
use super::kinds::*;
use super::text::{Links, Master, Paragraph, Text};
use crate::legacy::art::{self, Record};
use crate::legacy::{bytes_at, u16_at, u32_at};
use crate::{Result, wrong};

pub type BBox = [f64; 4];

/// Python gives up on groups in more groups than this.
const MAX_DEPTH: usize = 900;
const MAX_CELLS: usize = 4_000_000;

/// The coordinates inside of a group, and where it is on the slide.
#[derive(Clone, Copy)]
struct Space {
    inner: [i32; 4],
    outer: BBox,
}

impl Space {
    fn map(&self, rect: BBox) -> BBox {
        let inner = self.inner.map(f64::from);
        let scale = [0, 1].map(|i| (self.outer[i + 2] - self.outer[i]) / (inner[i + 2] - inner[i]).max(1.0));
        std::array::from_fn(|i| self.outer[i % 2] + (rect[i] - inner[i % 2]) * scale[i % 2])
    }
}

pub struct Shape<'a> {
    pub record: Record<'a>,
    pub bbox: BBox,
}

struct Group {
    /// The numbers of the shapes that are in it, but not in groups in it.
    shapes: Vec<usize>,
    /// How many shapes come before it.
    order: usize,
    is_table: bool,
}

/// All shapes of a slide, and the groups that they are in.
#[derive(Default)]
pub struct Shapes<'a> {
    pub all: Vec<Shape<'a>>,
    groups: Vec<Group>,
}

pub struct Cell {
    pub row: usize,
    pub rows: usize,
    pub columns: usize,
    pub paragraphs: Vec<Paragraph>,
}

pub struct Table {
    pub rows: usize,
    /// In the order of reading.
    pub cells: Vec<Cell>,
    pub bbox: BBox,
}

fn slide_rect(data: &[u8]) -> Option<BBox> {
    let [top, left, right, bottom] = [0, 2, 4, 6].map(|at| bytes_at(data, at).map(i16::from_le_bytes).map(f64::from));
    Some([left?, top?, right?, bottom?])
}

fn numbers(data: &[u8]) -> Option<[i32; 4]> {
    let data: [u8; 16] = bytes_at(data, 0)?;
    Some(std::array::from_fn(|i| i32::from_le_bytes([0, 1, 2, 3].map(|byte| data[i * 4 + byte]))))
}

fn child_rect(data: &[u8]) -> Option<BBox> {
    numbers(data).map(|rect| rect.map(f64::from))
}

fn bbox(children: &[Record], space: Option<Space>) -> Option<BBox> {
    let own = children.iter().filter(|child| child.kind == art::ANCHOR).find_map(|child| slide_rect(child.data));
    own.or_else(|| {
        let rect = children.iter().filter(|child| child.kind == CHILD_ANCHOR).find_map(|c| child_rect(c.data))?;
        Some(match space {
            Some(space) => space.map(rect),
            // Some files have EMU here.
            None if rect.iter().any(|value| value.abs() > 100_000.0) => rect.map(|value| value * 576.0 / 914_400.0),
            None => rect,
        })
    })
}

/// The space of a group whose own shape has these records.
fn space(children: &[Record], around: Option<Space>) -> Option<Space> {
    let own = || {
        let inner = children.iter().filter(|child| child.kind == GROUP).find_map(|child| numbers(child.data))?;
        if inner[2] <= inner[0] || inner[3] <= inner[1] {
            return None;
        }
        let anchor = children.iter().find(|child| matches!(child.kind, art::ANCHOR | CHILD_ANCHOR))?;
        let rect = if anchor.kind == art::ANCHOR { slide_rect(anchor.data) } else { child_rect(anchor.data) }?;
        Some(Space { inner, outer: around.map_or(rect, |around| around.map(rect)) })
    };
    own().or(around)
}

/// The middles of values that are close to each other.
fn clusters(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    let middle = |cluster: &Vec<f64>| pyext::pysum(cluster.iter().copied()) / cluster.len() as f64;
    let mut out: Vec<Vec<f64>> = Vec::new();
    for value in values {
        match out.last_mut().filter(|last| (value - middle(last)).abs() <= 8.0) {
            Some(last) => last.push(value),
            None => out.push(vec![value]),
        }
    }
    out.iter().map(middle).collect()
}

/// The boundary that is next to a value.
fn boundary(all: &[f64], value: f64) -> Option<usize> {
    let distance = |i: &usize| (all[*i] - value).abs();
    let nearest = (0..all.len()).min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
    Some(nearest).filter(|i| distance(i) <= 16.0)
}

fn table(cells: Vec<(BBox, Option<Text>)>, edges: [Vec<f64>; 2]) -> Option<Table> {
    if cells.len() < 4 {
        return None;
    }
    let edges = edges.map(clusters);
    let [columns, rows] = [0, 1].map(|i| edges[i].len() - 1);
    if rows < 2 || columns < 2 || rows * columns > MAX_CELLS {
        return None;
    }
    let mut is_taken = vec![false; rows * columns];
    let mut found = Vec::new();
    for (bbox, text) in cells {
        let ends = [0, 1, 2, 3].map(|i| boundary(&edges[i % 2], bbox[i]));
        let [Some(left), Some(top), Some(right), Some(bottom)] = ends else { return None };
        if right <= left || bottom <= top {
            return None;
        }
        for row in top..bottom {
            for slot in &mut is_taken[row * columns + left..row * columns + right] {
                if std::mem::replace(slot, true) {
                    return None;
                }
            }
        }
        let paragraphs = text.map_or(Vec::new(), |text| text.paragraphs);
        found.push((left, Cell { row: top, rows: bottom - top, columns: right - left, paragraphs }));
    }
    if is_taken.contains(&false) {
        return None;
    }
    found.sort_by_key(|(left, cell)| (cell.row, *left));
    let [first, last] = [0, usize::MAX].map(|i| [0, 1].map(|axis| edges[axis][i.min(edges[axis].len() - 1)]));
    let bbox = [first[0], first[1], last[0], last[1]];
    Some(Table { rows, cells: found.into_iter().map(|(_, cell)| cell).collect(), bbox })
}

impl<'a> Reader<'a> {
    /// The numbers that a shape sets.
    pub fn properties(&self, shape: &Record<'a>) -> Result<HashMap<u16, u32>> {
        let mut out = HashMap::new();
        for child in self.children(shape)? {
            if matches!(child.kind, art::PROPERTIES | art::MORE_PROPERTIES) {
                let own = child.data.as_chunks::<6>().0.iter().take(child.instance.into());
                out.extend(own.map(|p| (u16_at(p, 0).unwrap_or(0) & 0x3fff, u32_at(p, 2).unwrap_or(0))));
            }
        }
        Ok(out)
    }

    pub fn shapes(&self, slide: &Record<'a>) -> Result<Shapes<'a>> {
        let mut out = Shapes::default();
        self.walk(slide, None, None, 0, &mut out)?;
        Ok(out)
    }

    fn walk(
        &self,
        record: &Record<'a>,
        around: Option<Space>,
        group: Option<usize>,
        depth: usize,
        out: &mut Shapes<'a>,
    ) -> Result<()> {
        if depth > MAX_DEPTH {
            return wrong("shapes are nested too deeply");
        }
        let children = self.children(record)?;
        if record.kind == art::SHAPE_CONTAINER {
            if let Some(bbox) = bbox(&children, around).filter(|bbox| bbox[2] > bbox[0] && bbox[3] > bbox[1]) {
                if let Some(group) = group {
                    out.groups[group].shapes.push(out.all.len());
                }
                out.all.push(Shape { record: *record, bbox });
            }
            return Ok(());
        }
        if record.kind != GROUP_CONTAINER {
            return children.iter().try_for_each(|child| self.walk(child, around, group, depth + 1, out));
        }
        let [own, children @ ..] = &children[..] else { return Ok(()) };
        let space = space(&self.children(own)?, around);
        let is_table = self.properties(own)?.get(&TABLE_FLAGS).is_some_and(|flags| flags & 1 != 0);
        out.groups.push(Group { shapes: Vec::new(), order: out.all.len(), is_table });
        let group = Some(out.groups.len() - 1);
        children.iter().try_for_each(|child| self.walk(child, space, group, depth + 1, out))
    }

    /// The tables of a slide, and which shapes they are made of.
    pub fn tables(
        &self,
        shapes: &Shapes<'a>,
        outline: &[Text],
        master: &Master,
        links: &Links,
    ) -> Result<(Vec<Table>, Vec<bool>)> {
        let mut out = Vec::new();
        let mut is_used = vec![false; shapes.all.len()];
        let mut groups: Vec<&Group> = shapes.groups.iter().collect();
        groups.sort_by_key(|group| (!group.is_table, group.order));
        for group in groups {
            let mut cells = Vec::new();
            let mut edges = [Vec::new(), Vec::new()];
            for shape in group.shapes.iter().map(|i| &shapes.all[*i]) {
                let form = self.children(&shape.record)?.iter().find(|r| r.kind == art::SHAPE).map(|r| r.instance);
                let bbox = shape.bbox;
                let is_thin = [0, 1].map(|axis| bbox[axis + 2] - bbox[axis] <= 2.0);
                let is_line = matches!(form, Some(20 | 32..=40)) || is_thin.contains(&true);
                if !is_line && form != Some(1) {
                    continue;
                }
                for axis in [0, 1] {
                    if !is_line || is_thin[axis] {
                        edges[axis].extend([bbox[axis], bbox[axis + 2]]);
                    }
                }
                if !is_line {
                    cells.push((bbox, self.text_of(&shape.record, outline, master, links)?));
                }
            }
            if let Some(table) = table(cells, edges) {
                out.push(table);
                group.shapes.iter().for_each(|i| is_used[*i] = true);
            } else if group.is_table {
                super::LOG.warning("a table is read as single shapes");
            }
        }
        Ok((out, is_used))
    }
}
