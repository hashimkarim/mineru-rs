//! Tables, whose cells the structure gives and whose frame is drawn.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use blocks::block::{Content, Kind};
use native::geom::{self, BBox};
use pdfdoc::paths::{Line as Rule, Orientation, PathInfo};

use super::{Assembler, Kept, Rejected, Tagged, all_glyphs, spans};
use crate::page::{self, Object};
use crate::tree::NodeId;

const MOST_SLOTS: usize = 100_000;

/// The box of all rows of text but the first, if there are at least three.
fn body_of(members: &[Arc<Object>]) -> Option<BBox> {
    let shown = members.iter().flat_map(|object| &object.chars).filter(|c| c.has_text());
    let mut glyphs: Vec<(f64, BBox)> = shown.filter_map(|c| Some((c.origin?[1], c.tight?))).collect();
    glyphs.sort_by(|a, b| geom::order(a.0, b.0));
    let mut rows: Vec<(f64, Vec<BBox>)> = Vec::new();
    for (y, bbox) in glyphs {
        match rows.last_mut() {
            Some((start, row)) if y - *start <= 0.35 * geom::height(&bbox) => row.push(bbox),
            _ => rows.push((y, vec![bbox])),
        }
    }
    if rows.len() < 3 {
        return None;
    }
    geom::hull(rows[1..].iter().flat_map(|(_, row)| row))
}

/// The table with its frame, if black lines close around the body and divide
/// it both ways without holding other text.
fn framed(bounds: BBox, body: BBox, others: &[BBox], rules: &[Rule], paths: &[PathInfo]) -> BBox {
    let across = |rule: &&Rule| rule.orientation == Orientation::Horizontal;
    let down = |rule: &&Rule| rule.orientation == Orientation::Vertical;
    let wide: Vec<BBox> =
        rules.iter().filter(across).map(|r| r.bbox).filter(|b| b[0] <= body[0] && b[2] >= body[2]).collect();
    let tall: Vec<BBox> =
        rules.iter().filter(down).map(|r| r.bbox).filter(|b| b[1] <= body[1] && b[3] >= body[3]).collect();
    let top = geom::first_max(wide.iter().filter(|b| b[3] <= body[1] + 1.0), |b| b[3]);
    let bottom = geom::first_min(wide.iter().filter(|b| b[1] >= body[3] - 1.0), |b| b[1]);
    let left = geom::first_max(tall.iter().filter(|b| b[2] <= body[0] + 1.0), |b| b[2]);
    let right = geom::first_min(tall.iter().filter(|b| b[0] >= body[2] - 1.0), |b| b[0]);
    let (Some(top), Some(bottom), Some(left), Some(right)) = (top, bottom, left, right) else { return bounds };
    let near = |a: f64, b: f64| (a - b).abs() <= 1.0;
    let closes = [top, bottom].iter().all(|h| near(h[0], left[2]) && near(h[2], right[0]))
        && [left, right].iter().all(|v| near(v[1], top[3]) && near(v[3], bottom[1]));
    let divides_columns = |v: &BBox| left[2] < v[0] && v[0] < right[0] && near(v[1], left[1]) && near(v[3], left[3]);
    let divides_rows = |h: &BBox| top[3] < h[1] && h[1] < bottom[1] && near(h[0], top[0]) && near(h[2], top[2]);
    if !closes || !tall.iter().any(divides_columns) || !wide.iter().any(divides_rows) {
        return bounds;
    }
    let black: Vec<BBox> = paths
        .iter()
        .filter(|p| p.filled && p.fill == Some([0, 0, 0, 255]))
        .flat_map(|p| &p.rectangles)
        .copied()
        .collect();
    let is_black = |edge: &BBox, axis: usize| {
        let cross = 1 - axis;
        let covers = |b: &&BBox| edge[cross + 2].min(b[cross + 2]) > edge[cross].max(b[cross]);
        let mut parts: Vec<(f64, f64)> = black.iter().filter(covers).map(|b| (b[axis], b[axis + 2])).collect();
        parts.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
        let mut covered = edge[axis];
        for (start, end) in parts {
            if start > covered + 0.15 {
                break;
            }
            covered = covered.max(end);
        }
        covered >= edge[axis + 2] - 0.15
    };
    if !(is_black(top, 0) && is_black(bottom, 0) && is_black(left, 1) && is_black(right, 1)) {
        return bounds;
    }
    let frame = geom::hull([&bounds, top, bottom, left, right]).unwrap_or(bounds);
    if others.iter().any(|b| geom::share_in(b, &frame) > 0.0) { bounds } else { frame }
}

struct Cell {
    row: usize,
    column: usize,
    rows: usize,
    columns: usize,
    node: NodeId,
}

impl Assembler<'_> {
    fn rows(&self, id: NodeId) -> Vec<NodeId> {
        let is_row = |id: &NodeId| self.node(*id).role == "TR";
        let mut rows = Vec::new();
        for child in self.node(id).child_nodes() {
            if is_row(&child) {
                rows.push(child);
            } else if matches!(&*self.node(child).role, "THead" | "TBody" | "TFoot") {
                rows.extend(self.node(child).child_nodes().filter(is_row));
            }
        }
        rows
    }

    /// The cells with their places, if they fill the table without a gap.
    fn cells(&self, rows: &[NodeId]) -> Kept<Vec<Cell>> {
        let mut taken: HashSet<(usize, usize)> = HashSet::new();
        let mut cells = Vec::new();
        for (row, id) in rows.iter().enumerate() {
            let mut column = 0;
            for node in self.node(*id).child_nodes() {
                let cell = self.node(node);
                if !matches!(&*cell.role, "TD" | "TH") {
                    continue;
                }
                while taken.contains(&(row, column)) {
                    column += 1;
                }
                let span = |value: Option<i64>, most: usize| {
                    usize::try_from(value.unwrap_or(1)).ok().filter(|n| (1..=most).contains(n)).ok_or(Rejected)
                };
                let rows = span(cell.attributes.row_span, rows.len() - row)?;
                let columns = span(cell.attributes.column_span, 1024)?;
                if taken.len() + rows * columns > MOST_SLOTS {
                    return Err(Rejected);
                }
                for slot in (row..row + rows).flat_map(|r| (column..column + columns).map(move |c| (r, c))) {
                    if !taken.insert(slot) {
                        return Err(Rejected);
                    }
                }
                cells.push(Cell { row, column, rows, columns, node });
                column += columns;
            }
        }
        let width = taken.iter().map(|(_, column)| column + 1).max().unwrap_or(0);
        if width == 0 || taken.len() != rows.len() * width { Err(Rejected) } else { Ok(cells) }
    }

    pub(super) fn table(&mut self, id: NodeId) -> Kept<Tagged> {
        let rows = self.rows(id);
        let cells = self.cells(&rows)?;
        // The rows on this page, of a table that may go on across several.
        let mut shown: Vec<usize> = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            if !self.objects(*row)?.is_empty() {
                shown.push(i);
            }
        }
        let mut written: BTreeMap<usize, Vec<(usize, String)>> = shown.iter().map(|i| (*i, Vec::new())).collect();
        let mut owned = Vec::new();
        for cell in cells {
            let covered: Vec<usize> =
                shown.iter().copied().filter(|i| (cell.row..cell.row + cell.rows).contains(i)).collect();
            let Some(first) = covered.first() else { continue };
            let node = self.node(cell.node);
            let content = spans::html(&spans::fold(&self.spans(cell.node)?)?);
            let scope = node.attributes.scope.filter(|_| node.role == "TH");
            let scope = scope.map(|scope| format!(r#" scope="{scope}""#)).unwrap_or_default();
            let tag = node.role.to_ascii_lowercase();
            let (rows, columns) = (covered.len(), cell.columns);
            let markup = format!(r#"<{tag} rowspan="{rows}" colspan="{columns}"{scope}>{content}</{tag}>"#);
            written.entry(*first).or_default().push((cell.column, markup));
            owned.push(cell.node);
        }
        if written.is_empty() {
            return Err(Rejected);
        }
        let mut markup = String::from("<table>");
        for row in written.values_mut() {
            row.sort();
            markup += "<tr>";
            row.iter().for_each(|(_, cell)| markup += cell);
            markup += "</tr>";
        }
        markup += "</table>";
        let mut table = self.block(id, Kind::Table, Content::Plain(markup))?;

        // The first row may be a title above the frame.
        let members = self.objects(id)?;
        let body = if shown.len() >= 3 {
            let mut inside = Vec::new();
            for row in &shown[1..] {
                inside.extend(self.objects(rows[*row])?.iter().filter(|o| !o.chars.is_empty()).cloned());
            }
            page::hull(&inside)
        } else {
            body_of(&members)
        };
        if let (Some(body), Some(bbox)) = (body, table.block.bbox) {
            let own: HashSet<usize> = members.iter().map(|object| object.index).collect();
            let others = self.page.objects.iter().filter(|o| !own.contains(&o.index) && o.has_text());
            let others: Vec<BBox> = others.filter_map(|object| object.bbox).collect();
            let [width, height] = self.page.size;
            let bounds = [bbox[0] * width, bbox[1] * height, bbox[2] * width, bbox[3] * height];
            let (rules, paths) = self.drawings();
            let frame = framed(bounds, body, &others, rules, paths);
            if frame != bounds {
                table.block.bbox = page::normalized(&frame, self.page.size);
            }
        }
        let mut objects = Vec::new();
        for cell in owned {
            objects.extend(self.objects(cell)?.iter().cloned());
        }
        table.block.hints.glyphs = all_glyphs(&objects);
        Ok(table)
    }
}
