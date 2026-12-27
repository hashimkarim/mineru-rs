//! The titles in one column.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use super::page::Setting;
use super::profile::{LaneBody, is_bolder};
use super::{Gaps, is_beside, is_inside, is_open, latin_words};
use crate::evidence;
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::model::{Char, Kind, Line, Lines, Row};

pub(super) struct LaneTitles<'a> {
    pub lines: &'a mut Lines,
    pub lane: &'a Lane,
    pub body: &'a LaneBody,
    pub setting: &'a Setting<'a>,
    /// The size of the page as the lines stand.
    pub size: Size,
    pub containers: &'a [BBox],
    /// Where the document's title ends.
    pub title_bottom: Option<f64>,
    /// Authors and the like below a small title are looked at as well.
    pub keeps_front: bool,
    pub gaps: &'a Gaps,
    pub suppressed: &'a BTreeSet<i64>,
}

impl LaneTitles<'_> {
    fn row(&self, i: usize) -> Row<'_> {
        self.lines.row(&self.lane.items[i])
    }

    fn count(&self) -> usize {
        self.lane.items.len()
    }

    fn scale(&self, i: usize) -> f64 {
        lanes::row_scale(self.row(i))
    }

    /// The height of a row in heights of the text.
    fn ratio(&self, i: usize) -> f64 {
        self.scale(i) / self.body.height
    }

    fn share(&self, b: &BBox) -> f64 {
        geom::width(b) / self.lane.width()
    }

    fn center(&self) -> f64 {
        (self.lane.left + self.lane.right) / 2.0
    }

    pub fn classify(mut self) {
        let front = self.front_matter();
        let widths = self.lane.items.iter().map(|item| self.lines.row(item));
        let sizes: Vec<f64> = widths
            .filter(|(_, b)| geom::width(b) >= 0.8 * self.lane.width())
            .filter_map(|(line, _)| line.typographic_scale.filter(|s| *s != 0.0))
            .collect();
        let size = (sizes.len() >= 3).then(|| geom::median(sizes));
        let mut titles = BTreeSet::new();
        for i in 0..self.count() {
            if self.is_title(i, front, size) {
                self.lines[self.lane.items[i].0].kind = Some(Kind::ParagraphTitle);
                titles.insert(i);
            }
        }
        self.unify_rows(&mut titles);
        self.widen(titles);
        if let Some(front) = front.filter(|_| self.keeps_front) {
            self.protect_front(front);
        }
    }

    fn is_title(&mut self, i: usize, front: Option<f64>, size: Option<f64>) -> bool {
        let (line, b) = self.row(i);
        let [page_width, page_height] = self.size;
        let y = geom::center_y(&b);
        if line.kind.is_some()
            || self.suppressed.contains(&line.source)
            || !(0.07 * page_height..=0.93 * page_height).contains(&y)
        {
            return false;
        }
        let is_front = front.is_some_and(|front| y <= front);
        if is_front && !self.keeps_front
            || self.title_bottom.is_some_and(|bottom| bottom <= 0.6 * page_height) && y >= 0.84 * page_height
        {
            return false;
        }
        let (lane, body, setting) = (self.lane, self.body, self.setting);
        let (em, width) = (body.height, lane.width());
        let height = lanes::scale(line, &b);
        let known = setting.body.zip(setting.styles);
        let has_style = known.is_some_and(|(body, styles)| styles.matches(line, &b, lane, body));
        let has_other_size = !has_style && known.is_some_and(|(body, styles)| styles.conflicts(line, &b, lane, body));
        let is_near = is_beside(&b, self.containers, em);
        let from_center = (geom::center_x(&b) - self.center()).abs();
        let is_above_figure = |c: &BBox| {
            (0.5 * em..=3.0 * em).contains(&(c[1] - b[3]))
                && geom::overlap_x(&b, c) >= 0.65
                && (geom::center_x(&b) - geom::center_x(c)).abs() <= 0.08 * geom::width(c)
        };
        let is_display = || {
            !line.starts_caption
                && height >= 1.3 * em
                && body.has_other_font(line)
                && from_center <= 0.08 * width
                && geom::width(&b) <= 0.9 * width
                && self.containers.iter().any(is_above_figure)
        };
        if is_inside(&b, self.containers) || is_near && !has_style && !is_display() {
            return false;
        }
        let is_regular = setting.body.is_some_and(|body| body.has_font(line));
        let regular_height = setting.body.map(|body| body.height).filter(|h| is_regular && height >= 0.9 * h);
        let mut usual = em;
        if let Some(document) = setting.body.filter(|_| body.rows < 3) {
            usual = document.height;
        }
        if let Some(document) = regular_height {
            usual = usual.max(document);
        }
        let ratio = height / usual;
        let share = self.share(&b);
        let is_centered = from_center <= 0.12 * width;
        let is_left = (b[0] - lane.left).abs() <= 0.65 * em;
        if line.glyph_width.is_some_and(|own| geom::width(&b) <= 1.25 * own) && ratio < 1.18 {
            return false;
        }
        let is_other = !is_regular && body.has_other_font(line);
        let differs = is_other && line.font_coverage >= 0.75;
        let may_differ = is_other && (0.5..0.75).contains(&line.font_coverage);
        let is_bold = is_bolder(line.weight, body.weight);
        let (above, below) = (self.gap(i, true), self.gap(i, false));
        let usual_gap = body.gap / em.max(0.1);
        let (extra_above, extra_below) = ((above - usual_gap).max(0.0), (below - usual_gap).max(0.0));
        if self.has_other_sibling(i) || self.is_mixed_row(i) {
            return false;
        }
        if i > 0 {
            let previous = self.row(i - 1).0;
            if previous.is(Kind::ParagraphTitle) && share >= 0.85 && above < 1.0 && !lanes::fonts_agree(previous, line)
            {
                return false;
            }
        }
        if self.continues_text(i) {
            return false;
        }
        let has_text = self.text_follows(i);
        let is_compact = may_differ && is_left && share <= 0.65 && above >= 0.1 && below >= 0.2 && has_text;
        let is_small = ratio < 0.9
            && is_centered
            && share <= 0.7
            && above >= 0.35
            && below >= 0.2
            && (setting.index != 0 || differs || is_bold || has_style)
            && self.small_text_follows(i);
        let to_body = setting.body.map(|body| height / body.height);
        let is_body_height = to_body.is_some_and(|ratio| (0.9..=1.1).contains(&ratio));
        if is_body_height
            && !has_style
            && (!is_centered || share >= 0.75)
            && !is_bold
            && extra_above < 0.1
            && extra_below < 0.1
        {
            return false;
        }
        if has_other_size && !is_bold && setting.body.is_some_and(|body| height <= 1.18 * body.height) {
            return false;
        }
        if !is_bold && self.is_run_of_text(i) {
            return false;
        }
        let mut is_prose = false;
        if share >= 0.88 && !(is_bold || differs || is_compact) {
            let is_same_size = || {
                let own = line.typographic_scale.filter(|s| *s != 0.0);
                size.filter(|s| *s != 0.0).zip(own).is_some_and(|(body, own)| (own / body - 1.0).abs() < 0.03)
            };
            let follows = || {
                i + 1 < self.count() && {
                    let (next, c) = self.row(i + 1);
                    next.starts_lowercase && (c[0] - lane.left).abs() <= 0.75 * em
                }
            };
            is_prose = ratio < 1.3 && (is_same_size() || line.starts_lowercase || follows() && !line.ends_paragraph);
        }
        let is_styled = has_style
            && (share <= 0.9 || geom::width(&b) / page_width.max(0.1) <= 0.8)
            && (is_centered || is_left)
            && (setting.body.is_some_and(|body| height >= 1.18 * body.height)
                || is_near
                || has_text && extra_above >= 0.1
                || extra_above >= 0.35);
        if regular_height.is_some() && share >= 0.8 && !is_bold && ratio < 1.18 {
            return false;
        }
        let may_run_in = setting.body.is_some_and(|body| height <= 1.15 * body.height);
        // Whether a line is the head of a paragraph is noted with the line.
        let mut runs_in = None;
        if may_run_in {
            runs_in = Some(self.runs_in(i));
        }
        if is_styled && !runs_in.unwrap_or(false) && !is_prose {
            return true;
        }
        if is_body_height && !has_style && is_centered && !has_text && !is_small
            || ratio < 0.9 && !is_front && !has_text && !is_small
            || share >= 0.9 && ratio < 1.15 && !(differs && above >= 0.65)
        {
            return false;
        }
        let mut score = 0.0;
        if differs || is_compact {
            score += 2.0;
            if is_compact || body.share(self.row(i).0.font.as_ref()) <= 0.2 {
                score += 0.75;
            }
        }
        if is_bold {
            score += 1.0;
        }
        if ratio >= 1.18 {
            score += 2.0;
        } else if ratio <= 0.9 && is_centered {
            score += 0.75;
        }
        if share <= 0.78 {
            score += 0.75;
        }
        if is_centered && share <= 0.85 {
            score += 1.25;
        }
        if above >= 0.65 {
            score += 1.25;
        } else if above >= 0.35 {
            score += 0.5;
        }
        if below >= 0.35 {
            score += 0.75;
        }
        if is_left {
            score += 0.25;
        }
        let is_section = || {
            (0.75..=1.15).contains(&ratio)
                && from_center <= 0.05 * width
                && share <= 0.7
                && !is_front
                && !(setting.index == 0 && y <= 0.2 * page_height)
                && (0.35..=1.5).contains(&above)
                && (0.2..=1.5).contains(&below)
                && has_text
                && !self.is_field(i)
        };
        score >= 4.0
            && (above >= 0.35 || is_compact)
            && (ratio >= 1.18 || differs || is_compact || is_bold || is_small || is_section())
            && !runs_in.unwrap_or_else(|| self.runs_in(i))
            && !is_prose
    }

    /// Titles among the authors: those in several rows are text.
    fn protect_front(&mut self, front: f64) {
        let is_front = |i: &usize| {
            let (line, b) = self.row(*i);
            line.is(Kind::ParagraphTitle) && geom::center_y(&b) <= front
        };
        let titles: Vec<usize> = (0..self.count()).filter(is_front).collect();
        let mut joined = BTreeSet::new();
        for (n, first) in titles.iter().enumerate() {
            for second in &titles[n + 1..] {
                if lanes::connects_semantic(self.row(*first), self.row(*second), self.lane, self.body.gap, &[], &[]) {
                    joined.extend([*first, *second]);
                }
            }
        }
        for i in titles {
            self.lines[self.lane.items[i].0].kind = joined.contains(&i).then_some(Kind::Text);
        }
    }

    /// Whether another part of the same row has another font.
    fn has_other_sibling(&self, i: usize) -> bool {
        let line = self.row(i).0;
        let is_other = |j: usize| {
            let other = self.row(j).0;
            j != i && other.row == line.row && !lanes::fonts_agree(line, other)
        };
        line.row.is_some() && (0..self.count()).any(is_other)
    }

    /// Whether the row is nearly full, has several fonts and is followed by
    /// text.
    fn is_mixed_row(&self, i: usize) -> bool {
        let (line, b) = self.row(i);
        if line.font_coverage >= 0.95
            || self.share(&b) < 0.85
            || !(0.85..=1.15).contains(&self.ratio(i))
            || i + 1 >= self.count()
        {
            return false;
        }
        self.row(i + 1).0.kind.is_none()
            && (0.8..=1.2).contains(&self.ratio(i + 1))
            && lanes::row_gap(self.row(i), self.row(i + 1)) <= self.body.gap + 0.25 * self.body.height
    }

    /// Whether the row goes on with the text of the row above.
    fn continues_text(&self, i: usize) -> bool {
        if i == 0 || self.row(i - 1).0.kind.is_some() {
            return false;
        }
        let (previous, current) = (self.row(i - 1).0, self.row(i));
        let rows: Vec<Row> = match previous.row {
            Some(row) => (0..i).map(|j| self.row(j)).filter(|(l, _)| l.row == Some(row)).collect(),
            None => vec![self.row(i - 1)],
        };
        let mut styled = rows.iter().filter(|(l, _)| l.font.is_some() && l.font_coverage >= 0.5).peekable();
        let has_ideographs = share_ideographs(previous, current.0);
        let is_same = |(l, _): &Row| {
            lanes::share_family(l.font.as_ref(), current.0.font.as_ref()) && !lanes::weights_conflict(l, current.0)
        };
        if current.0.font.is_some() && styled.peek().is_some() && !has_ideographs && !styled.any(is_same) {
            return false;
        }
        let Some(whole) = geom::hull(rows.iter().map(|(_, b)| b)) else { return false };
        let above = geom::median(rows.iter().map(|row| lanes::row_scale(*row)));
        let height = self.scale(i);
        let em = above.max(height);
        let gap = lanes::row_gap((previous, whole), current);
        ((0.8..=1.25).contains(&(height / above)) || has_ideographs)
            && geom::width(&whole) >= 0.75 * self.lane.width()
            && (current.1[0] - whole[0]).abs() <= 2.0 * em
            && -0.25 * em <= gap
            && gap <= self.body.gap + em
    }

    /// Whether the row is one of several fields below each other.
    fn is_field(&self, i: usize) -> bool {
        let em = self.body.height;
        let b = self.row(i).1;
        let is_peer = |j: usize| {
            let (line, c) = self.row(j);
            let gap = lanes::row_gap(self.row(j), self.row(i)).max(lanes::row_gap(self.row(i), self.row(j)));
            line.kind.is_none()
                && (0.85..=1.15).contains(&self.ratio(j))
                && self.share(&c) >= 0.35
                && (c[0] - b[0]).abs() <= 0.75 * em
                && gap <= 1.5 * em
        };
        (0.85..=1.15).contains(&self.ratio(i)) && (i > 0 && is_peer(i - 1) || i + 1 < self.count() && is_peer(i + 1))
    }

    /// Whether three full rows from here are one sentence.
    fn is_run_of_text(&self, i: usize) -> bool {
        if i + 3 > self.count() {
            return false;
        }
        let (body, rows) = (self.body, [self.row(i), self.row(i + 1), self.row(i + 2)]);
        let first = rows[0];
        let is_text = |(line, b): &Row| {
            line.kind.is_none()
                && (0.85..=1.15).contains(&(lanes::scale(line, b) / body.height))
                && self.share(b) >= 0.8
                && (b[0] - first.1[0]).abs() <= 0.3 * body.height
                && lanes::fonts_agree(first.0, line)
                && latin_words(&line.text) >= 6
                && !evidence::is_bold_line(line)
        };
        let has_marks = |(line, _): &Row| line.text.contains([',', ';', '(', ')']);
        let is_close = |pair: &[Row]| {
            let gap = lanes::row_gap(pair[0], pair[1]);
            -0.1 * body.height <= gap && gap <= body.gap + 0.3 * body.height
        };
        !first.0.is_section_title
            && !first.0.is_structural_title
            && rows.iter().all(is_text)
            && rows[..2].iter().any(has_marks)
            && re!(r#"[.!?：:][\])’"']*$"#).is_match(pyext::rstrip(&rows[2].0.text))
            && rows.windows(2).all(is_close)
    }

    /// Whether this row and the next are a numbered statement alone.
    fn is_statement(&self, i: usize) -> bool {
        if i + 1 >= self.count() {
            return false;
        }
        let ((lead, b), (tail, c)) = (self.row(i), self.row(i + 1));
        let (em, width) = (self.body.height, self.lane.width());
        let is_free = |l: &Line| l.kind.is_none() && !l.is_structural_title && !l.is_section_title;
        let size = lead.typographic_scale.filter(|s| *s != 0.0);
        let (Some(from), Some(to), Some(row)) = (lead.baseline, tail.baseline, lead.row) else { return false };
        if !lead.may_lead_two_lines
            || !is_free(lead)
            || !is_free(tail)
            || size.is_none()
            || size != tail.typographic_scale
            || tail.source != lead.source + 1
            || tail.row != Some(row + 1)
            || (c[0] - b[0]).abs() > 0.3 * em
            || geom::width(&b) < 0.9 * width
        {
            return false;
        }
        let step = to - from;
        if i + 2 < self.count() {
            let (third, d) = self.row(i + 2);
            if third.source == tail.source + 1
                && third.baseline.is_some_and(|y| (y - to - step).abs() <= 0.1 * step)
                && third.typographic_scale == size
                && (d[0] - b[0]).abs() <= 0.3 * em
            {
                return false;
            }
        }
        let steps: Vec<f64> = (0..self.count() - 1)
            .filter(|j| *j != i && *j != i + 1 && *j + 1 != i)
            .filter_map(|j| {
                let ((x, p), (y, q)) = (self.row(j), self.row(j + 1));
                let step = y.baseline? - x.baseline?;
                (y.row == Some(x.row? + 1)
                    && x.kind.is_none()
                    && y.kind.is_none()
                    && (p[0] - q[0]).abs() <= 1.5 * em
                    && x.typographic_scale == size
                    && y.typographic_scale == size
                    && geom::width(&p).min(geom::width(&q)) > 0.4 * width
                    && 1.1 * em < step
                    && step < 2.4 * em)
                    .then_some(step)
            })
            .collect();
        let count = steps.len();
        let usual = geom::median(steps);
        count >= 3 && (step - usual).abs() <= 0.1 * usual
    }

    /// Whether the row is the full first row of a paragraph. Rows with a number
    /// at the start are marked.
    fn runs_in(&mut self, i: usize) -> bool {
        let (em, width) = (self.body.height, self.lane.width());
        if self.is_statement(i) {
            self.lines[self.lane.items[i].0].starts_run_in = true;
            self.lines[self.lane.items[i + 1].0].cannot_be_title = true;
            return true;
        }
        for start in i.saturating_sub(1)..=i {
            if start + 3 > self.count() {
                continue;
            }
            let rows = [self.row(start), self.row(start + 1), self.row(start + 2)];
            let (first, b) = rows[0];
            let size = first.typographic_scale.filter(|s| *s != 0.0);
            let is_text = |(line, c): &Row| {
                line.kind.is_none()
                    && !line.is_section_title
                    && !line.is_structural_title
                    && line.typographic_scale == size
                    && (0.85..=1.25).contains(&(lanes::scale(line, c) / em))
                    && geom::width(c) >= 0.9 * width
                    && (c[0] - b[0]).abs() <= 0.3 * em
            };
            if !first.leads_run_in || size.is_none() || self.scale(start + 2) > 1.15 * em || !rows.iter().all(is_text) {
                continue;
            }
            let pitches = (rows[1].1[1] - b[1], rows[2].1[1] - rows[1].1[1]);
            let (low, high) = (pitches.0.min(pitches.1), pitches.0.max(pitches.1));
            if 0.0 < low && high <= (1.06 * low).min(2.1 * em) {
                self.lines[self.lane.items[start].0].starts_run_in = true;
                return true;
            }
        }
        if !(0.85..=1.15).contains(&self.ratio(i)) || geom::width(&self.row(i).1) < 0.9 * width || i + 1 >= self.count()
        {
            return false;
        }
        let (next, c) = self.row(i + 1);
        let has_font = self.body.font.is_none()
            || next.font.is_none()
            || next.font_coverage < 0.75
            || lanes::share_family(next.font.as_ref(), self.body.font.as_ref());
        next.kind.is_none()
            && has_font
            && (0.75..=1.15).contains(&self.ratio(i + 1))
            && geom::width(&c) >= 0.75 * width
            && lanes::row_gap(self.row(i), self.row(i + 1)) <= self.body.gap + 0.25 * em
    }

    /// Whether the next row is text that belongs to this one.
    fn text_follows(&self, i: usize) -> bool {
        if i + 1 >= self.count() {
            return false;
        }
        let (em, left) = (self.body.height, self.lane.left);
        let ((_, a), (line, b)) = (self.row(i), self.row(i + 1));
        let gap = lanes::row_gap(self.row(i), self.row(i + 1));
        let is_centered = (geom::center_x(&a) - (left + self.lane.width() / 2.0)).abs() <= 0.12 * self.lane.width();
        let is_short = geom::width(&a) <= 0.35 * self.lane.width() && (a[0] - left).abs() <= 0.65 * em;
        let most = if is_centered {
            1.5
        } else if is_short {
            1.25
        } else {
            0.75
        };
        line.kind.is_none()
            && (geom::overlap_x(&a, &b) >= 0.35 || (a[0] - b[0]).abs() <= 0.75 * em)
            && -0.25 * em <= gap
            && gap <= most * em
            && (0.9..=1.2).contains(&self.ratio(i + 1))
            && self.share(&b) >= 0.45
    }

    /// Whether three rows of the same small height follow.
    fn small_text_follows(&self, i: usize) -> bool {
        let em = self.scale(i);
        let is_next = |j: usize| {
            let (line, b) = self.row(j);
            let gap = lanes::row_gap(self.row(j - 1), self.row(j));
            line.kind.is_none()
                && (0.75..=1.25).contains(&(self.scale(j) / em))
                && self.share(&b) >= 0.45
                && (-0.25 * em..=0.75 * em).contains(&gap)
        };
        i + 3 < self.count() && (i + 1..i + 4).all(is_next)
    }

    /// The parts of a row are all titles, or none is.
    fn unify_rows(&mut self, titles: &mut BTreeSet<usize>) {
        let mut rows: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
        for i in 0..self.count() {
            if let Some(row) = self.row(i).0.row {
                rows.entry(row).or_default().push(i);
            }
        }
        for members in rows.values() {
            let is_title = |i: &usize| self.row(*i).0.is(Kind::ParagraphTitle);
            let own: Vec<usize> = members.iter().copied().filter(is_title).collect();
            let Some(first) = own.first() else { continue };
            let fits = |i: &usize| {
                (0.75..=1.25).contains(&(self.scale(*i) / self.scale(*first)))
                    && lanes::fonts_agree(self.row(*first).0, self.row(*i).0)
            };
            if members.iter().all(fits) {
                for i in members {
                    self.lines[self.lane.items[*i].0].kind = Some(Kind::ParagraphTitle);
                    titles.insert(*i);
                }
            } else {
                for i in own {
                    self.lines[self.lane.items[i].0].kind = None;
                    titles.remove(&i);
                }
            }
        }
    }

    /// Where the authors and the like below the document's title end.
    fn front_matter(&self) -> Option<f64> {
        let bottom = self.title_bottom?;
        let em = self.body.height;
        let usual = (bottom + 2.5 * em).max(0.39 * self.size[1]);
        for i in 0..self.count().saturating_sub(1) {
            let (b, c) = (self.row(i).1, self.row(i + 1).1);
            let is_aligned = (b[0] - self.lane.left).abs() <= 0.65 * em
                || (geom::center_x(&b) - self.center()).abs() <= 0.12 * self.lane.width();
            if b[1] > bottom
                && self.share(&b) <= 0.35
                && self.share(&c) >= 0.75
                && is_aligned
                && (0.75..=1.35).contains(&self.ratio(i + 1))
                && lanes::row_gap(self.row(i), self.row(i + 1)).max(0.0) <= 1.5 * em
            {
                return Some(usual.min(b[1] - 0.1));
            }
        }
        Some(usual)
    }

    /// The gap above or below a row in heights of the text.
    fn gap(&self, i: usize, is_above: bool) -> f64 {
        let em = self.body.height;
        let in_lane = if is_above {
            i.checked_sub(1).map(|j| lanes::row_gap(self.row(j), self.row(i)))
        } else {
            (i + 1 < self.count()).then(|| lanes::row_gap(self.row(i), self.row(i + 1)))
        };
        let in_lane = in_lane.unwrap_or(0.5 * em);
        let physical = self.gaps.get(&self.row(i).0.source).and_then(|(a, b)| if is_above { *a } else { *b });
        physical.map_or(in_lane, |gap| in_lane.min(gap)).max(0.0) / em.max(0.1)
    }

    /// Adds the other rows of titles in several rows.
    fn widen(&mut self, mut titles: BTreeSet<usize>) {
        let (em, width) = (self.body.height, self.lane.width());
        let mut pending: Vec<usize> = titles.iter().copied().collect();
        while let Some(i) = pending.pop() {
            for j in [i.wrapping_sub(1), i + 1] {
                if j >= self.count() || titles.contains(&j) {
                    continue;
                }
                let ((title, a), (line, b)) = (self.row(i), self.row(j));
                let left = (b[0] - a[0]).abs();
                if !is_open(line)
                    || line.paragraph.is_some()
                    || !(0.75..=1.25).contains(&(self.scale(j) / self.scale(i)))
                    || geom::width(&b) > 0.8 * width
                    || title.font.is_some() && line.font.is_some() && title.font != line.font
                    || !lanes::fonts_agree(title, line)
                    || (b[1] - a[3]).max(a[1] - b[3]).max(0.0) > 0.65 * em
                    || !((geom::center_x(&b) - geom::center_x(&a)).abs() <= 0.15 * width || left <= 2.0 * em)
                {
                    continue;
                }
                self.lines[self.lane.items[j].0].kind = Some(Kind::ParagraphTitle);
                titles.insert(j);
                pending.push(j);
            }
        }
    }
}

/// Whether the ideographs of two rows are of one font and size, though other
/// characters prevail.
fn share_ideographs(previous: &Line, current: &Line) -> bool {
    let is_long = pyext::len(&current.text) >= 25;
    let is_close = |after: f64, before: f64| before > 0.0 && (0.9..=1.1).contains(&(after / before));
    if let (Some(before), Some(after), true) = (&previous.cjk, &current.cjk, is_long) {
        return before.font == after.font && is_close(after.height, before.height);
    }
    let ideographs = |line: &Line| -> Vec<std::sync::Arc<Char>> {
        line.chars.iter().filter(|c| re!(r"^[\u4e00-\u9fff]\Z").is_match(&c.text)).cloned().collect()
    };
    let (before, after) = (ideographs(previous), ideographs(current));
    if before.len() < 3 || !is_long {
        return false;
    }
    let is_same = |a: &Char, b: &Char| a.font.signature == b.font.signature && a.font.weight == b.font.weight;
    let height = |chars: &[&Char]| geom::median(chars.iter().map(|c| c.bbox[3] - c.bbox[1]));
    let shared: Vec<&Char> = after.iter().filter(|c| before.iter().any(|b| is_same(b, c))).map(|c| &**c).collect();
    !shared.is_empty() && is_close(height(&shared), height(&before.iter().map(|c| &**c).collect::<Vec<_>>()))
}
