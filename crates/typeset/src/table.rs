//! Tables: rows as high as what is in them, split over pages, and drawn.

use crate::canvas::{Canvas, Paint};
use crate::flow::{Flow, Parts};
use crate::lines::TOLERANCE;
use crate::{Color, Failed, Font};

/// What is in a cell.
#[derive(Clone, Debug)]
pub enum Cell {
    /// Text without a letter, at places no cell covers.
    Blank,
    Flows(Vec<Flow>),
}

/// Rows and columns from the first to the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

/// How the lines and cells of a table look.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub line_width: f64,
    pub line_color: Color,
    pub background: Color,
    /// The room left and right, and above and below what is in a cell.
    pub padding: (f64, f64),
    /// Whether there are lines between cells too.
    pub is_grid: bool,
}

/// What becomes of a row that does not fit on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Breaking {
    /// It stays in one piece.
    Never,
    Inside,
    /// Merged cells are split first, at the top of a page.
    Long,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lines {
    Grid,
    Box,
    Inner,
    Above,
    Below,
    Before,
    After,
}

#[derive(Clone, Debug)]
pub struct Table {
    frame: Frame,
    columns: Vec<f64>,
    /// The left edges of columns, and the right edge of the last.
    lefts: Vec<f64>,
    rows: Vec<Vec<Cell>>,
    breaking: Breaking,
    /// Rows that every page starts with.
    repeated: usize,
    spans: Vec<Area>,
    shades: Vec<Area>,
    lines: Vec<(Lines, Area)>,
    given: Vec<Option<f64>>,
    heights: Vec<Option<f64>>,
    /// The upper edges of rows, and the lower edge of the last.
    tops: Vec<f64>,
    height: f64,
    middle: bool,
    pub space: f64,
}

/// Where cells are and which places they cover.
struct Places {
    columns: usize,
    /// The area of the cell that starts at a place; none if another covers it.
    areas: Vec<Option<Area>>,
    is_wide: Vec<bool>,
    is_high: Vec<bool>,
}

impl Places {
    fn area(&self, column: usize, row: usize) -> Option<Area> {
        self.areas[row * self.columns + column]
    }

    /// Whether the places of the first cell of a line of `count` rows cannot
    /// be split before row `row`.
    fn holds(&self, row: usize) -> bool {
        self.areas
            .iter()
            .zip(&self.is_high)
            .any(|(area, is_high)| *is_high && area.is_some_and(|area| area.top < row && row <= area.bottom))
    }
}

/// Lines that do not go through merged cells: a position and the parts that
/// are covered there.
type Blocks = Vec<(f64, Vec<(f64, f64)>)>;

fn block(blocks: &mut Blocks, at: f64, part: (f64, f64)) {
    match blocks.iter_mut().find(|block| block.0 == at) {
        Some(block) => block.1.push(part),
        None => blocks.push((at, vec![part])),
    }
}

impl Table {
    pub fn new(
        columns: Vec<f64>,
        rows: Vec<Vec<Cell>>,
        repeated: usize,
        spans: Vec<Area>,
        shades: Vec<Area>,
        frame: Frame,
    ) -> Table {
        let mut table = Table::of(columns, rows, frame, Breaking::Inside);
        let all = Area { left: 0, top: 0, right: table.columns.len() - 1, bottom: table.rows.len() - 1 };
        table.lines = vec![(if frame.is_grid { Lines::Grid } else { Lines::Box }, all)];
        (table.repeated, table.spans, table.shades) = (repeated, spans, shades);
        table
    }

    fn of(columns: Vec<f64>, rows: Vec<Vec<Cell>>, frame: Frame, breaking: Breaking) -> Table {
        let mut lefts = vec![0.0];
        let mut width = 0.0;
        for column in &columns {
            width += column;
            lefts.push(width);
        }
        let count = rows.len();
        Table {
            frame,
            columns,
            lefts,
            rows,
            breaking,
            repeated: 0,
            spans: Vec::new(),
            shades: Vec::new(),
            lines: Vec::new(),
            given: vec![None; count],
            heights: vec![None; count],
            tops: Vec::new(),
            height: 0.0,
            middle: false,
            space: 0.0,
        }
    }

    /// Splits merged cells at the top of a page.
    pub fn long(mut self) -> Table {
        self.breaking = Breaking::Long;
        self
    }

    /// A box of a fixed height with something in its middle.
    pub fn boxed(content: Flow, width: f64, height: f64, space: f64, frame: Frame) -> Table {
        let area = Area { left: 0, top: 0, right: 0, bottom: 0 };
        let mut table = Table::of(vec![width], vec![vec![Cell::Flows(vec![content])]], frame, Breaking::Never);
        table.lines = vec![(Lines::Box, area)];
        table.shades = vec![area];
        (table.given, table.heights) = (vec![Some(height)], vec![Some(height)]);
        (table.middle, table.space) = (true, space);
        table
    }

    pub fn rows(&self) -> &[Vec<Cell>] {
        &self.rows
    }

    pub fn width(&self) -> f64 {
        *self.lefts.last().unwrap_or(&0.0)
    }

    pub fn wrap(&mut self, height: f64) -> Result<(f64, f64), Failed> {
        let places = self.places();
        let mut count = self.rows.len();
        self.heights.clone_from(&self.given);
        if self.given.contains(&None) {
            count = self.measure(height, places.as_ref())?;
        }
        let (mut total, mut lost) = (0.0f64, 0.0f64);
        self.tops.clear();
        for row in self.heights[..count].iter().rev() {
            self.tops.push(total);
            let part = row.ok_or(Failed)? - lost;
            let next = total + part;
            lost = next - total - part;
            total = next;
        }
        self.tops.push(total);
        self.tops.reverse();
        self.height = total;
        Ok((self.width(), total))
    }

    /// The heights of rows until they are higher than what there is, and
    /// their number.
    fn measure(&mut self, most: f64, places: Option<&Places>) -> Result<usize, Failed> {
        let (across, along) = self.frame.padding;
        // What cells of several rows need, by their first and last row.
        let mut needs: Vec<((usize, usize), f64)> = Vec::new();
        let mut count = self.rows.len();
        for row in 0..self.rows.len() {
            if self.heights[row].is_some() {
                continue;
            }
            let mut height = 0.0f64;
            for column in 0..self.columns.len() {
                let place = row * self.columns.len() + column;
                let area = places.and_then(|places| places.area(column, row));
                let (is_wide, is_high) =
                    places.map_or((false, false), |places| (places.is_wide[place], places.is_high[place]));
                if is_high && area.is_none() {
                    continue;
                }
                let mut need = match &mut self.rows[row][column] {
                    Cell::Blank => LEADING,
                    Cell::Flows(flows) => {
                        let mut width = self.columns[column];
                        if is_wide {
                            let Some(area) = area else { continue };
                            width = width.max(self.lefts[area.right + 1] - self.lefts[area.left]);
                        }
                        stacked(flows, width - across - across, None)?
                    }
                };
                need += along + along;
                if let Some(area) = area
                    && area.top != area.bottom
                {
                    let rows = (area.top, area.bottom);
                    match needs.iter_mut().find(|need| need.0 == rows) {
                        Some(known) => known.1 = known.1.max(need),
                        None => needs.push((rows, need)),
                    }
                    need = 0.0;
                }
                height = height.max(need);
            }
            self.heights[row] = Some(height);
            count = row + 1;
            let last = needs.iter().map(|need| need.0.1).max();
            if last.is_some_and(|last| count > last)
                && pyext::pysum(self.heights[..count].iter().flatten().copied()) > most
            {
                break;
            }
        }
        if !self.heights.contains(&None) {
            count = self.rows.len();
        }
        self.stretch(needs);
        Ok(count)
    }

    /// Makes rows higher for cells of several rows.
    fn stretch(&mut self, mut needs: Vec<((usize, usize), f64)>) {
        needs.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.cmp(&a.0)));
        let mut more = vec![0.0; self.rows.len()];
        for ((first, last), need) in needs {
            let has = pyext::pysum((first..=last).map(|row| self.heights[row].unwrap_or(0.0) + more[row]));
            if has >= need - TOLERANCE {
                continue;
            }
            let open: Vec<usize> = (first..=last).filter(|&row| self.given[row].is_none()).collect();
            if open.is_empty() {
                continue;
            }
            let part = (need - has) / open.len() as f64;
            for row in open {
                more[row] += part;
            }
        }
        for (height, more) in self.heights.iter_mut().zip(more) {
            if let Some(height) = height {
                *height += more;
            }
        }
    }

    fn places(&self) -> Option<Places> {
        if self.spans.is_empty() {
            return None;
        }
        let (rows, columns) = (self.rows.len(), self.columns.len());
        let mut areas: Vec<Option<Area>> = (0..rows * columns)
            .map(|i| Some(Area { left: i % columns, top: i / columns, right: i % columns, bottom: i / columns }))
            .collect();
        let (mut is_wide, mut is_high) = (vec![false; rows * columns], vec![false; rows * columns]);
        for &span in &self.spans {
            if span.left == span.right && span.top == span.bottom {
                continue;
            }
            for row in span.top..=span.bottom {
                for i in row * columns + span.left..=row * columns + span.right {
                    is_wide[i] |= span.left != span.right;
                    is_high[i] |= span.top != span.bottom;
                    areas[i] = None;
                }
            }
            areas[span.top * columns + span.left] = Some(span);
        }
        Some(Places { columns, areas, is_wide, is_high })
    }

    /// How many rows fit, not counting those that a merged cell holds.
    fn fitting(&self, height: f64, places: Option<&Places>) -> Result<usize, Failed> {
        let (mut used, mut fitting) = (0.0, 0);
        for (i, row) in self.heights.iter().enumerate() {
            if row.is_some_and(|row| used + row > height) {
                break;
            }
            if !places.is_some_and(|places| places.holds(i + 1)) {
                fitting = i + 1;
            }
            used += row.ok_or(Failed)?;
        }
        Ok(fitting)
    }

    /// The parts of it on two pages.
    pub(crate) fn split(mut self, height: f64, at_top: bool) -> Result<Parts, Failed> {
        self.wrap(height)?;
        let table = match self.breaking {
            Breaking::Never => return self.split_rows(height),
            Breaking::Inside => match self.split_rows(height)? {
                Parts::Nothing(flow) => flow.into_table().ok_or(Failed)?,
                parts => return Ok(parts),
            },
            Breaking::Long => {
                let mut table = match self.split_rows(height)? {
                    Parts::Nothing(flow) => flow.into_table().ok_or(Failed)?,
                    parts => return Ok(parts),
                };
                if !at_top {
                    return Ok(Parts::Nothing(table.into()));
                }
                if let Some(trial) = table.with_split_cells(height)? {
                    match trial.split_rows(height)? {
                        Parts::Nothing(_) => {}
                        parts => return Ok(parts),
                    }
                }
                table.wrap(height)?;
                match table.split_rows(height)? {
                    Parts::Nothing(flow) => flow.into_table().ok_or(Failed)?,
                    parts => return Ok(parts),
                }
            }
        };
        match table.split_row(height)? {
            Parts::Nothing(flow) if at_top => {
                let mut table = flow.into_table().ok_or(Failed)?;
                let is_header = table.breaking == Breaking::Long && table.repeated > 0;
                if is_header && table.fitting(height, None)? <= table.repeated {
                    table.repeated = 0;
                    return table.split(height, at_top);
                }
                Ok(Parts::Nothing(table.into()))
            }
            parts => Ok(parts),
        }
    }

    /// The table with cells of several rows split where the page ends.
    fn with_split_cells(&self, height: f64) -> Result<Option<Table>, Failed> {
        if self.spans.is_empty() {
            return Ok(None);
        }
        let cut = self.fitting(height, None)?;
        if cut <= self.repeated || !self.spans.iter().any(|span| span.top < cut && cut <= span.bottom) {
            return Ok(None);
        }
        let mut table = self.clone();
        table.spans = (self.spans.iter())
            .flat_map(|&span| {
                let is_cut = span.top < cut && cut <= span.bottom;
                let first = if is_cut { Area { bottom: cut - 1, ..span } } else { span };
                [Some(first), is_cut.then_some(Area { top: cut, ..span })]
            })
            .flatten()
            .collect();
        table.given = vec![None; self.rows.len()];
        table.wrap(height)?;
        Ok(Some(table))
    }

    fn split_rows(self, height: f64) -> Result<Parts, Failed> {
        let count = self.fitting(height, self.places().as_ref())?;
        if count <= self.repeated {
            return Ok(Parts::Nothing(self.into()));
        }
        if count == self.rows.len() {
            return Ok(Parts::Whole(self.into()));
        }
        Ok(self.cut(count, false))
    }

    /// The rows before and after `count`.
    fn cut(mut self, count: usize, is_inside: bool) -> Parts {
        let lines = self.cut_lines(count, is_inside);
        let repeated = self.repeated;
        let head: Vec<Vec<Cell>> = self.rows[..repeated].to_vec();
        let rest = self.rows.split_off(count);
        let make = |rows: Vec<Vec<Cell>>, heights: Vec<Option<f64>>| {
            let mut table = Table::of(self.columns.clone(), rows, self.frame, self.breaking);
            (table.repeated, table.heights, table.given) = (repeated, heights.clone(), heights);
            table
        };
        let mut first = make(std::mem::take(&mut self.rows), self.heights[..count].to_vec());
        let heights = [&self.heights[..repeated], &self.heights[count..]].concat();
        let mut second = make(head.into_iter().chain(rest).collect(), heights);

        let before = |area: &Area| (area.top < count).then(|| Area { bottom: area.bottom.min(count - 1), ..*area });
        let after = |area: &Area| {
            let mut areas = [None, None];
            if repeated > 0 && area.top < repeated {
                areas[0] = Some(Area { bottom: area.bottom.min(repeated - 1), ..*area });
            }
            if area.bottom >= count {
                let place = |row: usize| row.saturating_sub(count) + repeated;
                areas[1] = Some(Area { top: place(area.top), bottom: place(area.bottom), ..*area });
            }
            areas.into_iter().flatten()
        };
        first.lines = lines.iter().filter_map(|(kind, area)| Some((*kind, before(area)?))).collect();
        first.shades = self.shades.iter().filter_map(before).collect();
        first.spans = self.spans.iter().filter_map(before).collect();
        second.lines = lines.iter().flat_map(|(kind, area)| after(area).map(|area| (*kind, area))).collect();
        second.shades = self.shades.iter().flat_map(after).collect();
        second.spans = self.spans.iter().flat_map(after).collect();
        Parts::Some(vec![first.into(), second.into()])
    }

    /// The lines of a table that is cut before row `row`.
    fn cut_lines(&self, row: usize, is_inside: bool) -> Vec<(Lines, Area)> {
        let mut lines = Vec::new();
        for &(kind, area) in &self.lines {
            let at = |row| Area { top: row, bottom: row, ..area };
            let is_cut = area.top < row && area.bottom >= row;
            match kind {
                Lines::Box | Lines::Grid if is_cut || (is_inside && area.top == row) => {
                    lines.extend([
                        (Lines::Above, at(area.top)),
                        (Lines::Before, Area { right: area.left, ..area }),
                        (Lines::After, Area { left: area.right, ..area }),
                        (Lines::Below, at(area.bottom)),
                    ]);
                    if kind == Lines::Grid && is_inside {
                        lines.push((Lines::Inner, Area { bottom: row - 1, ..area }));
                        lines.push((Lines::Inner, Area { top: row, ..area }));
                    } else if kind == Lines::Grid {
                        lines.extend([(Lines::Below, at(row - 1)), (Lines::Above, at(row)), (Lines::Inner, area)]);
                    }
                }
                Lines::Inner => {
                    if is_cut && !is_inside {
                        lines.extend([(Lines::Below, at(row - 1)), (Lines::Above, at(row))]);
                    }
                    lines.push((kind, area));
                }
                Lines::Below => {
                    if area.top < row && area.bottom + 1 >= row {
                        lines.push((Lines::Above, at(row)));
                    }
                    lines.push((kind, area));
                }
                Lines::Above => {
                    if area.top <= row && area.bottom >= row {
                        lines.push((Lines::Below, at(row - 1)));
                    }
                    lines.push((kind, area));
                }
                _ => lines.push((kind, area)),
            }
        }
        lines
    }

    /// Splits the first row that does not fit.
    fn split_row(mut self, height: f64) -> Result<Parts, Failed> {
        let row = self.fitting(height, None)?;
        if row < self.repeated {
            return Ok(Parts::Nothing(self.into()));
        }
        if row == self.rows.len() {
            return Ok(Parts::Whole(self.into()));
        }
        let (across, along) = self.frame.padding;
        let row_height = self.heights[row].ok_or(Failed)?;
        let used = pyext::pysum(self.heights[..row].iter().flatten().copied());
        let places = self.places();
        let mut most = 0.0f64;
        let mut has_blank = false;
        let mut cells = self.rows[row].clone();
        for (column, cell) in cells.iter_mut().enumerate() {
            if places.as_ref().is_some_and(|places| places.area(column, row).is_none()) {
                continue;
            }
            match cell {
                Cell::Flows(flows) => {
                    let need = stacked(flows, self.columns[column] - across - across, None)?;
                    most = most.max(need + (along + along));
                }
                Cell::Blank => {
                    has_blank = true;
                    most = most.max(BLANK_HEIGHT + along + along);
                }
            }
        }
        let (least_above, least_below) =
            if has_blank { (BLANK_HEIGHT + along, BLANK_HEIGHT + along) } else { (0.0, 0.0) };
        if least_above + least_below > row_height || least_above > height - used {
            return self.split_covering(row, height);
        }
        let point = (height - used).min(most - least_below);
        if point + 1.0 < 1.0 || self.height - point < 1.0 {
            return Ok(Parts::Nothing(self.into()));
        }
        let (mut above, mut below) = (Vec::new(), Vec::new());
        let (mut above_height, mut below_height) = (0.0f64, 0.0f64);
        for (cell, &width) in cells.into_iter().zip(&self.columns) {
            let Some(mut parts) = split_cell(cell, along, point, width, across)? else {
                return Ok(Parts::Nothing(self.into()));
            };
            for (part, height) in parts.iter_mut().zip([&mut above_height, &mut below_height]) {
                let need = match part {
                    Cell::Flows(flows) => stacked(flows, width - across - across, None)?,
                    Cell::Blank => 0.0,
                };
                *height = height.max(need + along + along);
            }
            let [first, second] = parts;
            above.push(first);
            below.push(second);
        }
        let first_height = point.min(above_height);
        self.heights.insert(row + 1, Some(below_height.max(row_height - first_height)));
        self.heights[row] = Some(first_height);
        self.rows[row] = above;
        self.rows.insert(row + 1, below);
        for (kind, area) in &mut self.lines {
            *area = stretched(*area, row, *kind == Lines::Above, *kind == Lines::Below);
        }
        for area in self.shades.iter_mut().chain(&mut self.spans) {
            *area = stretched(*area, row, false, false);
        }
        Ok(self.cut(row + 1, true))
    }

    /// Splits cells of several rows before row `row`, in tables with places
    /// that no cell covers.
    fn split_covering(self, row: usize, height: f64) -> Result<Parts, Failed> {
        let Some(places) = self.places() else { return Ok(Parts::Nothing(self.into())) };
        let mut covering: Vec<Area> = Vec::new();
        for column in 0..self.columns.len() {
            if !places.is_high[row * places.columns + column] || places.area(column, row).is_some() {
                continue;
            }
            // Python looks at places column by column.
            let mut spans: Vec<Area> = places.areas.iter().flatten().copied().collect();
            spans.sort_by_key(|span| (span.left, span.top));
            let found = spans
                .into_iter()
                .find(|span| span.left <= column && column <= span.right && span.top < row && row <= span.bottom);
            covering.extend(found.filter(|span| !covering.contains(span)));
        }
        if covering.is_empty() {
            return Ok(Parts::Nothing(self.into()));
        }
        let (across, along) = self.frame.padding;
        let width = self.columns[self.columns.len() - 1];
        let mut table = self.clone();
        for &span in &covering {
            let upper = pyext::pysum(self.heights[span.top..row].iter().flatten().copied());
            let cell = table.rows[span.top][span.left].clone();
            let Some([first, second]) = split_cell(cell, along, upper, width, across)? else {
                return Ok(Parts::Nothing(self.into()));
            };
            table.rows[span.top][span.left] = first;
            table.rows[row][span.left] = second;
            table.spans = (table.spans.iter())
                .flat_map(|&other| {
                    if other != span {
                        return [Some(other), None];
                    }
                    let is_wide = span.left != span.right;
                    let first = (row - 1 > span.top || is_wide).then_some(Area { bottom: row - 1, ..span });
                    [first, (row < span.bottom || is_wide).then_some(Area { top: row, ..span })]
                })
                .flatten()
                .collect();
            table.shades = (table.shades.iter())
                .flat_map(|&shade| {
                    if (shade.left, shade.top) != (span.left, span.top) {
                        return [Some(shade), None];
                    }
                    [Some(Area { bottom: row - 1, ..shade }), Some(Area { top: row, bottom: row, ..shade })]
                })
                .flatten()
                .collect();
        }
        let mut lines = Vec::new();
        for &(kind, area) in &self.lines {
            let is_split = match kind {
                Lines::Box => true,
                Lines::Grid => area.top <= row || area.bottom >= row,
                Lines::Inner => area.top < row || area.bottom > row,
                _ => false,
            };
            if !is_split {
                lines.push((kind, area));
                continue;
            }
            let at = |row| Area { top: row, bottom: row, ..area };
            if kind != Lines::Box {
                lines.push((Lines::Inner, Area { bottom: row - 1, ..area }));
                lines.push((Lines::Inner, Area { top: row, ..area }));
                lines.push((Lines::Below, at(row - 1)));
            }
            if kind != Lines::Inner {
                lines.push((Lines::Above, at(area.top)));
                lines.push((Lines::Below, at(area.bottom)));
                lines.push((Lines::Before, Area { right: area.left, ..area }));
                lines.push((Lines::After, Area { left: area.right, ..area }));
            }
        }
        for span in &covering {
            lines = lines.into_iter().flat_map(|line| without_span(line, *span)).collect();
        }
        table.lines = lines;
        (table.given, table.heights) = (self.heights.clone(), self.heights.clone());
        match table.split_rows(height)? {
            Parts::Nothing(_) => Ok(Parts::Nothing(self.into())),
            parts => Ok(parts),
        }
    }

    pub(crate) fn draw(&mut self, canvas: &mut Canvas) -> Result<(), Failed> {
        canvas.save();
        let places = self.places();
        let is_ready = self.tops.len() == self.rows.len() + 1;
        if !is_ready {
            return Err(Failed);
        }
        let rect = |area: Area| {
            let (x, y) = (self.lefts[area.left], self.tops[area.bottom + 1]);
            (x, y, self.lefts[area.right + 1] - x, self.tops[area.top] - y)
        };
        for &area in &self.shades {
            let merged = places.as_ref().filter(|_| area.left == area.right && area.top == area.bottom);
            canvas.fill_color(self.frame.background);
            match merged.and_then(|places| places.area(area.left, area.top)) {
                Some(area) => {
                    let (x, y, width, height) = rect(area);
                    canvas.rect(x, y, width, height, Paint::Fill);
                }
                None => {
                    // From above to below, so that its height is negative.
                    let (x, y) = (self.lefts[area.left], self.tops[area.top]);
                    let (right, bottom) = (self.lefts[area.right + 1], self.tops[area.bottom + 1]);
                    canvas.rect(x, y, right - x, bottom - y, Paint::Fill);
                }
            }
        }
        let mut is_first = true;
        for row in 0..self.rows.len() {
            for column in 0..self.columns.len() {
                let (x, y, width, height) = match &places {
                    Some(places) => match places.area(column, row) {
                        Some(area) => rect(area),
                        None => continue,
                    },
                    None => {
                        let height = self.heights[row].ok_or(Failed)?;
                        (self.lefts[column], self.tops[row + 1], self.columns[column], height)
                    }
                };
                if std::mem::take(&mut is_first) {
                    canvas.fill_color(Color::hex(0));
                    canvas.set_font(Font::HELVETICA, 10.0, LEADING);
                }
                let (across, along) = self.frame.padding;
                match &mut self.rows[row][column] {
                    Cell::Blank => {
                        let mut text = canvas.text(x + across, y + height - along - 10.0);
                        text.show_line(canvas, "");
                        canvas.draw(text);
                    }
                    Cell::Flows(flows) => {
                        let mut heights = Vec::new();
                        let all =
                            stacked(flows, width - across - across, Some((height - along - along, &mut heights)))?;
                        let mut y =
                            if self.middle { y + (height + along - along + all) / 2.0 } else { y + height - along };
                        y += flows.first().map_or(0.0, Flow::space_before);
                        for (flow, height) in flows.iter_mut().zip(heights) {
                            y -= flow.space_before();
                            y -= height;
                            flow.draw(canvas, x + across, y)?;
                            y -= flow.space_after();
                        }
                    }
                }
            }
        }
        self.draw_lines(canvas, places.as_ref());
        canvas.restore();
        Ok(())
    }

    fn draw_lines(&self, canvas: &mut Canvas, places: Option<&Places>) {
        let (mut across, mut along) = (Blocks::new(), Blocks::new());
        // Column by column, as Python has them.
        if let Some(places) = places {
            for column in 0..self.columns.len() {
                for row in 0..self.rows.len() {
                    let Some(area) = places.area(column, row) else { continue };
                    for edge in area.left + 1..=area.right {
                        block(&mut along, self.lefts[edge], (self.tops[area.bottom + 1], self.tops[area.top]));
                    }
                    for edge in area.top + 1..=area.bottom {
                        block(&mut across, self.tops[edge], (self.lefts[area.left], self.lefts[area.right + 1]));
                    }
                }
            }
        }
        for (_, parts) in across.iter_mut().chain(&mut along) {
            parts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        }
        canvas.save();
        let mut pen = Pen { canvas, frame: &self.frame, is_ready: false };
        if !self.lines.is_empty() {
            pen.canvas.line_cap(1);
            pen.canvas.line_join(1);
        }
        let level = |pen: &mut Pen, area: Area, edges: std::ops::Range<usize>| {
            if !edges.is_empty() {
                pen.prepare();
            }
            let (start, end) = (self.lefts[area.left], self.lefts[area.right + 1]);
            for edge in edges {
                let y = self.tops[edge];
                uncovered(start, end, y, &across, |from, to| pen.canvas.line((from, y), (to, y)));
            }
        };
        let upright = |pen: &mut Pen, area: Area, edges: std::ops::Range<usize>| {
            if !edges.is_empty() {
                pen.prepare();
            }
            let (start, end) = (self.tops[area.bottom + 1], self.tops[area.top]);
            for edge in edges {
                let x = self.lefts[edge];
                uncovered(start, end, x, &along, |from, to| pen.canvas.line((x, from), (x, to)));
            }
        };
        for &(kind, area) in &self.lines {
            let Area { left, top, right, bottom } = area;
            if matches!(kind, Lines::Box | Lines::Grid) {
                level(&mut pen, area, top..top + 1);
                level(&mut pen, area, bottom + 1..bottom + 2);
                upright(&mut pen, area, left..left + 1);
                upright(&mut pen, area, right + 1..right + 2);
            }
            match kind {
                Lines::Box => {}
                Lines::Grid | Lines::Inner => {
                    level(&mut pen, area, top + 1..bottom + 1);
                    upright(&mut pen, area, left + 1..right + 1);
                }
                Lines::Above => level(&mut pen, area, top..bottom + 1),
                Lines::Below => level(&mut pen, area, top + 1..bottom + 2),
                Lines::Before => upright(&mut pen, area, left..right + 1),
                Lines::After => upright(&mut pen, area, left + 1..right + 2),
            }
        }
        pen.canvas.restore();
    }
}

/// The distance of lines in a cell with text, and ReportLab's guess of it
/// from the size.
const LEADING: f64 = 12.0;
const BLANK_HEIGHT: f64 = 1.2 * 10.0;

struct Pen<'a> {
    canvas: &'a mut Canvas,
    frame: &'a Frame,
    is_ready: bool,
}

impl Pen<'_> {
    fn prepare(&mut self) {
        if !std::mem::replace(&mut self.is_ready, true) {
            self.canvas.stroke_color(self.frame.line_color);
            self.canvas.line_width(self.frame.line_width);
        }
    }
}

/// Draws the parts of a line that no merged cell covers.
fn uncovered(mut start: f64, end: f64, at: f64, blocks: &Blocks, mut draw: impl FnMut(f64, f64)) {
    let parts = blocks.iter().find(|block| block.0 == at).map_or(&[][..], |block| &block.1);
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else { return draw(start, end) };
    if start >= last.1 - TOLERANCE || end <= first.0 + TOLERANCE {
        return draw(start, end);
    }
    for &(from, to) in parts {
        if start >= end - TOLERANCE {
            break;
        }
        if to <= start + TOLERANCE || from >= end - TOLERANCE {
            continue;
        }
        if from.max(start) > start {
            draw(start, from);
        }
        start = to.min(end);
    }
    if start < end - TOLERANCE {
        draw(start, end);
    }
}

/// Wraps what is in a cell and gives the height of all. `room` is the height
/// there is, and gets the height of each.
fn stacked(flows: &mut [Flow], width: f64, room: Option<(f64, &mut Vec<f64>)>) -> Result<f64, Failed> {
    if flows.is_empty() {
        return Ok(0.0);
    }
    if width < 0.0 {
        return Err(Failed);
    }
    let (most, mut heights) = match room {
        Some((most, heights)) => (most, Some(heights)),
        None => (72_000.0, None),
    };
    let (mut total, mut after) = (0.0, 0.0);
    for flow in flows.iter_mut() {
        let (_, height) = flow.wrap(width, most)?;
        if let Some(heights) = &mut heights {
            heights.push(height);
        }
        after = flow.space_after();
        total += height + after + flow.space_before();
    }
    Ok(total - flows[0].space_before() - after)
}

/// What is in a cell above and below a height. Nothing if no part of it fits.
fn split_cell(cell: Cell, along: f64, height: f64, width: f64, across: f64) -> Result<Option<[Cell; 2]>, Failed> {
    let room = height - along;
    let mut flows = match cell {
        Cell::Flows(flows) => flows,
        Cell::Blank => return Ok((LEADING <= room).then_some([Cell::Blank, Cell::Blank])),
    };
    let mut heights = Vec::new();
    stacked(&mut flows, width - across - across, Some((72_000.0 - along - along, &mut heights)))?;
    let (mut above, mut below) = (Vec::new(), Vec::new());
    let (mut used, mut is_split) = (0.0, false);
    for (flow, height) in flows.into_iter().zip(heights) {
        let (before, after) = (flow.space_before(), flow.space_after());
        if is_split {
            below.push(flow);
        } else if used + height + before <= room {
            above.push(flow);
            used += height + before + after;
        } else {
            is_split = true;
            match flow.split(width, room - used - before, true)? {
                Parts::Some(mut parts) if parts.len() > 1 => {
                    below.push(parts.swap_remove(1));
                    above.push(parts.swap_remove(0));
                }
                Parts::Nothing(flow) => {
                    if above.is_empty() {
                        return Ok(None);
                    }
                    below.push(flow);
                }
                _ => return Err(Failed),
            }
        }
    }
    Ok(Some([Cell::Flows(above), Cell::Flows(below)]))
}

/// An area after row `row` became two.
fn stretched(area: Area, row: usize, is_above: bool, is_below: bool) -> Area {
    let ends_in = area.bottom == row && (area.top < row || !is_above);
    let starts_after = area.top > row || (area.top == row && is_below);
    Area {
        top: area.top + usize::from(starts_after),
        bottom: area.bottom + usize::from(area.bottom > row || ends_in),
        ..area
    }
}

/// The parts of a line between rows that do not go through a merged cell.
fn without_span((kind, area): (Lines, Area), span: Area) -> Vec<(Lines, Area)> {
    let is_through = match kind {
        Lines::Above => area.bottom > span.top && area.top <= span.bottom,
        Lines::Below => area.bottom >= span.top && area.top < span.bottom,
        _ => false,
    };
    if !is_through || area.left > span.right || area.right < span.left {
        return vec![(kind, area)];
    }
    // The row above the first cannot be named; nothing starts before it.
    let start = if kind == Lines::Above { Some(span.top) } else { span.top.checked_sub(1) };
    let end = if kind == Lines::Above { span.bottom + 1 } else { span.bottom };
    let mut parts = Vec::new();
    if let Some(start) = start
        && area.top <= start
    {
        parts.push(Area { bottom: start, ..area });
    }
    let (top, bottom) = (start.unwrap_or(0).max(area.top), area.bottom.min(end));
    if span.left > area.left {
        parts.push(Area { top, bottom, right: span.left - 1, ..area });
    }
    if span.right < area.right {
        parts.push(Area { top, bottom, left: span.right + 1, ..area });
    }
    if area.bottom >= end {
        parts.push(Area { top: end, ..area });
    }
    parts.into_iter().map(|area| (kind, area)).collect()
}
