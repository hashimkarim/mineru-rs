//! Bold, italic, raised and lowered text in the cells of a table: the port of
//! `table_text_styles.py`.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use smol_str::SmolStr;

use crate::evidence::font_style;
use crate::geom::{self, BBox};
use crate::lines;
use crate::merging;
use crate::model::{Char, Line, Lines, Rule};
use crate::recover::Input;
use crate::recover::candidate::{Cell, escape};
use crate::recover::engine::Table;
use crate::recover::text::{Glyph, cell_parts, cell_rows, direction, has_ideograph};
use crate::scripts::{self, Role};

/// Bold and italic.
type Style = (bool, bool);

/// How cells are written.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub keeps_font_styles: bool,
    /// Keeps the spaces and signs as the file has them.
    pub keeps_spacing: bool,
}

/// The characters of the page by their number.
struct Chars<'a>(HashMap<usize, &'a Arc<Char>>);

impl<'a> Chars<'a> {
    fn get(&self, source: usize) -> Option<&'a Arc<Char>> {
        self.0.get(&source).copied()
    }

    fn style(&self, source: usize) -> Option<Style> {
        self.get(source).map(|c| font_style(&c.font))
    }

    /// Whether the file lacks a space between two characters.
    fn lacks_space(&self, left: usize, right: usize) -> bool {
        self.get(left).is_some() && self.get(right).is_some_and(|c| c.needs_space && right == left + 1)
    }
}

fn alnum_count(glyph: &Glyph) -> usize {
    glyph.text.chars().filter(|c| pyext::is_alnum(*c)).count()
}

fn refs(glyphs: &[Glyph]) -> Vec<&Glyph> {
    glyphs.iter().collect()
}

/// The one style of all letters in a row, and their number.
fn common_style(row: &[Glyph], chars: &Chars) -> Option<(Style, usize)> {
    let mut styles = row.iter().filter(|g| alnum_count(g) > 0).map(|g| chars.style(g.source));
    let first = styles.next()??;
    let count = row.iter().map(alnum_count).sum();
    styles.all(|s| s == Some(first)).then_some((first, count))
}

/// Whether parts of a cell differ in style, so that this means something.
fn has_contrast(glyphs: &[Glyph], em: f64, chars: &Chars) -> bool {
    if glyphs.is_empty() || direction(&refs(glyphs)).is_none() {
        return false;
    }
    let (rows, _) = cell_rows(&refs(glyphs), em, None);
    let mut styles: BTreeSet<Style> = BTreeSet::new();
    let mut ideographs: BTreeSet<Style> = BTreeSet::new();
    let mut has_bold_line = false;
    for row in &rows {
        has_bold_line |= common_style(row, chars).is_some_and(|(style, count)| style == (true, false) && count >= 2);
        let marked: Vec<(Option<Style>, &Glyph)> = row.iter().map(|g| (chars.style(g.source), g)).collect();
        for run in marked.chunk_by(|a, b| a.0 == b.0) {
            let Some(style) = run[0].0 else { continue };
            if run.iter().any(|(_, g)| has_ideograph(&g.text)) {
                ideographs.insert(style);
            }
            if run.iter().map(|(_, g)| alnum_count(g)).sum::<usize>() >= 2 {
                styles.insert(style);
            }
        }
    }
    let is_font_fallback = !ideographs.is_empty()
        && ideographs.iter().all(|(is_bold, _)| !is_bold)
        && styles.iter().copied().eq([(false, false), (true, false)])
        && !has_bold_line;
    styles.len() >= 2 && !is_font_fallback
}

/// For the characters of a row whose style differs from the row before: the
/// characters of that row.
fn style_breaks(glyphs: &[Glyph], em: f64, chars: &Chars) -> HashMap<usize, BTreeSet<usize>> {
    let mut breaks = HashMap::new();
    if glyphs.is_empty() || direction(&refs(glyphs)).is_none() {
        return breaks;
    }
    let (rows, _) = cell_rows(&refs(glyphs), em, None);
    let style = |row: &Vec<Glyph>| common_style(row, chars).filter(|(_, count)| *count >= 2).map(|(style, _)| style);
    for pair in rows.windows(2) {
        if let (Some(a), Some(b)) = (style(&pair[0]), style(&pair[1]))
            && a != b
        {
            let before: BTreeSet<usize> = pair[0].iter().map(|g| g.source).collect();
            breaks.extend(pair[1].iter().map(|g| (g.source, before.clone())));
        }
    }
    breaks
}

/// The glyphs of a cell in the order they are read.
fn glyphs_of(table: &Table, cell: &Cell, by_source: &HashMap<usize, &Glyph>) -> Vec<Glyph> {
    let mut glyphs: Vec<&Glyph> = cell.sources.iter().filter_map(|s| by_source.get(s).copied()).collect();
    glyphs.sort_by(|a, b| {
        a.row.cmp(&b.row).then_with(|| {
            let order = geom::order(a.bbox[0], b.bbox[0]).then(geom::order(a.bbox[1], b.bbox[1]));
            order.then(a.id.cmp(&b.id))
        })
    });
    if glyphs.len() >= 2 && direction(&glyphs) == Some(0) {
        let (rows, _) = cell_rows(&glyphs, table.text.em, Some(&cell.spec.bbox));
        if rows.windows(2).any(|w| w[0][0].row == w[1][0].row) {
            let numbered = |(row, glyphs): (usize, Vec<Glyph>)| glyphs.into_iter().map(move |g| Glyph { row, ..g });
            return rows.into_iter().enumerate().flat_map(numbered).collect();
        }
    }
    glyphs.into_iter().cloned().collect()
}

/// The rows of a cell as lines of the page.
fn lines_of(glyphs: &[Glyph], chars: &Chars, input: &Input) -> Vec<Line> {
    let Some(turn) = direction(&refs(glyphs)) else { return Vec::new() };
    let mut rows: Vec<(usize, Vec<Glyph>)> = Vec::new();
    if turn != 0 {
        rows = cell_rows(&refs(glyphs), 1.0, None).0.into_iter().enumerate().collect();
    } else {
        for glyph in glyphs {
            match rows.iter_mut().find(|(row, _)| *row == glyph.row) {
                Some((_, own)) => own.push(glyph.clone()),
                None => rows.push((glyph.row, vec![glyph.clone()])),
            }
        }
        rows.sort_by_key(|(row, _)| *row);
    }
    let line = |(row, glyphs): (usize, Vec<Glyph>)| {
        let own: Vec<Arc<Char>> = glyphs.iter().filter_map(|g| chars.get(g.source).cloned()).collect();
        let boxes: Vec<BBox> = own.iter().filter_map(|c| geom::coerce(c.bbox)).collect();
        let text = glyphs.iter().map(|g| g.text.as_str()).collect();
        let mut line = Line::new(text, geom::hull(&boxes)?, (input.angle + turn) % 360);
        line.source = row as i64;
        line.row = Some(row as i64);
        line.chars = own;
        Some(line)
    };
    let mut lines: Vec<Line> = rows.into_iter().filter_map(line).collect();
    if lines.len() > 1 {
        lines.iter_mut().for_each(|line| lines::measure(line, input.page));
    }
    lines
}

/// The rules in a table that are not between its cells.
fn fraction_bars(input: &Input, table: &Table) -> Vec<Rule> {
    let limit = (0.12 * table.text.em).max(0.75);
    let is_free = |rule: &&Rule| {
        let Some(b) = geom::coerce(rule.bbox).and_then(|b| input.local(&b)).filter(|_| rule.is_horizontal) else {
            return false;
        };
        let y = geom::center_y(&b);
        !table.grid.cells.iter().map(|c| &c.spec.bbox).any(|cell| {
            let common = b[2].min(cell[2]) - b[0].max(cell[0]);
            [cell[1], cell[3]].iter().any(|edge| (y - edge).abs() <= limit.max(rule.width))
                && common > 0.0
                && common / geom::width(&b).min(geom::width(cell)).max(1e-6) >= 0.5
        })
    };
    input.rules.iter().filter(is_free).copied().collect()
}

/// The raised and lowered characters of a cell.
fn roles_of(cell: Vec<Line>, input: &Input, fractions: &BTreeSet<usize>) -> HashMap<usize, Role> {
    let mut lines = Lines::new(cell);
    let ids: Vec<usize> = lines.ids().collect();
    let ids = merging::join_clusters(&mut lines, &ids, input.page, &[]);
    let mut found: HashMap<usize, Role> = HashMap::new();
    for line in lines.view(&ids) {
        let mut roles = scripts::roles(line, input.page, fractions);
        // A word whose first letter alone is shifted.
        for word in roles.chunk_by_mut(|a, b| {
            let is_letter = |c: &Char| pyext::all(&c.text, pyext::is_alpha);
            is_letter(a.0) && is_letter(b.0)
        }) {
            if let [first, rest @ ..] = word
                && !rest.is_empty()
                && rest.iter().all(|(_, role)| *role == Role::Body)
            {
                first.1 = Role::Body;
            }
        }
        for (c, role) in roles.into_iter().filter(|(_, role)| *role != Role::Body) {
            let known = found.entry(c.index).or_insert(role);
            if *known != role {
                *known = Role::Body;
            }
        }
    }
    found.retain(|_, role| *role != Role::Body);
    found
}

/// Where the file has a space that is wide or hides under the next letter:
/// whether it is to be seen.
fn printed_spaces(glyphs: &[Glyph], chars: &Chars) -> HashMap<usize, bool> {
    let read = |pair: &[Glyph]| {
        let (a, b) = (pair[0].source, pair[1].source);
        if pair[0].row != pair[1].row || b != a + 2 {
            return None;
        }
        let (previous, space, next) = (chars.get(a)?, chars.get(a + 1)?, chars.get(b)?);
        let extent = |c: &Char| geom::coerce(c.loose.unwrap_or(c.bbox));
        let (first, second) = (extent(previous)?, extent(next)?);
        let em = geom::height(&first).min(geom::height(&second));
        if space.text != " "
            || previous.font.id != next.font.id
            || em <= 0.0
            || (previous.origin?[1] - next.origin?[1]).abs() > 0.1 * em
        {
            return None;
        }
        let gap = second[0] - first[2];
        if 0.14 * em <= gap {
            return Some((b, true));
        }
        let blank = extent(space).filter(|_| !space.is_generated)?;
        let is_hidden = geom::width(&blank) >= 0.12 * em
            && (blank[0] - first[2]).abs() <= 0.1 * em
            && (-0.15 * em..=0.055 * em).contains(&gap)
            && second[0] < blank[0] + 0.25 * geom::width(&blank);
        is_hidden.then_some((b, false))
    };
    glyphs.windows(2).filter_map(read).collect()
}

/// What a run of text has in common.
type Look = (Role, Style);
const PLAIN: Look = (Role::Body, (false, false));

/// Writes runs of text with their tags.
struct Writer {
    out: String,
    run: String,
    look: Look,
}

impl Writer {
    fn flush(&mut self) {
        if self.run.is_empty() {
            return;
        }
        let mut text = escape(&std::mem::take(&mut self.run));
        let (role, (is_bold, is_italic)) = self.look;
        if is_italic {
            text = format!("<i>{text}</i>");
        }
        if is_bold {
            text = format!("<b>{text}</b>");
        }
        self.out.push_str(&match role {
            Role::Raised => format!("<sup>{text}</sup>"),
            Role::Lowered => format!("<sub>{text}</sub>"),
            Role::Body => text,
        });
    }
}

fn write(
    cell: &Cell,
    glyphs: &[Glyph],
    em: f64,
    roles: &HashMap<usize, Role>,
    chars: &Chars,
    options: Options,
) -> String {
    let parts = cell_parts(&refs(glyphs), em, Some(&cell.spec.bbox));
    if parts.iter().map(|(text, _)| text.as_str()).collect::<String>() != cell.content {
        return escape(&cell.content);
    }
    let spaces = if options.keeps_spacing { printed_spaces(glyphs, chars) } else { HashMap::new() };
    let styles: HashMap<usize, Style> = if options.keeps_font_styles {
        glyphs.iter().filter_map(|g| Some((g.source, chars.style(g.source)?))).collect()
    } else {
        HashMap::new()
    };
    let is_gap = |(text, source): &(SmolStr, Option<usize>)| source.is_none() && pyext::all(text, pyext::is_space);
    let breaks =
        if !styles.is_empty() && parts.iter().any(is_gap) { style_breaks(glyphs, em, chars) } else { HashMap::new() };
    let role_of = |source: usize| roles.get(&source).copied().unwrap_or(Role::Body);
    let style_of = |source: usize| styles.get(&source).copied().unwrap_or_default();
    let mut writer = Writer { out: String::new(), run: String::new(), look: PLAIN };
    let mut previous: Option<usize> = None;
    for (i, part) in parts.iter().enumerate() {
        let (text, source) = (part.0.as_str(), part.1);
        if text.is_empty() {
            continue;
        }
        if is_gap(part) && (options.keeps_font_styles || !spaces.is_empty()) {
            let next = parts[i + 1..].iter().find_map(|(text, source)| source.filter(|_| !text.is_empty()));
            let is_break = next.and_then(|n| breaks.get(&n)).is_some_and(|b| previous.is_some_and(|p| b.contains(&p)));
            if !is_break && parts.get(i + 1).and_then(|p| p.1).is_some_and(|s| spaces.contains_key(&s)) {
                continue;
            }
            if options.keeps_font_styles {
                if !is_break && next.is_some_and(|n| (role_of(n), style_of(n)) == writer.look) {
                    writer.run.push_str(text);
                } else {
                    writer.flush();
                    writer.look = PLAIN;
                    writer.out.push_str(if is_break { "<br>" } else { text });
                }
                previous = None;
                continue;
            }
        }
        let original = source.filter(|_| options.keeps_spacing).and_then(|s| chars.get(s)).map(|c| c.text.as_str());
        let text = original.filter(|t| matches!(*t, "−" | "–" | "—" | "’" | "‘" | "“" | "”")).unwrap_or(text);
        let look = source.map_or((Role::Body, writer.look.1), |s| (role_of(s), style_of(s)));
        let needs_space = source.zip(previous).is_some_and(|(source, previous)| match spaces.get(&source) {
            Some(is_shown) => *is_shown,
            None => look.0 == Role::Body && writer.look.0 == Role::Body && chars.lacks_space(previous, source),
        });
        if needs_space {
            if options.keeps_font_styles && writer.look != look {
                writer.flush();
                writer.out.push(' ');
            } else {
                writer.run.push(' ');
            }
        }
        if look != writer.look {
            writer.flush();
            writer.look = look;
        }
        writer.run.push_str(text);
        previous = source;
    }
    writer.flush();
    writer.out
}

/// The table as HTML with the styles of its text.
pub fn html(table: &Table, input: &Input, options: Options) -> String {
    let mut chars = Chars(HashMap::new());
    for c in input.chars {
        chars.0.entry(c.index).or_insert(c);
    }
    let bars = fraction_bars(input, table);
    let by_source: HashMap<usize, &Glyph> = table.text.glyphs.iter().map(|g| (g.source, g)).collect();
    let em = table.text.em;
    table.grid.html(|cell| {
        let glyphs = glyphs_of(table, cell, &by_source);
        let own: Vec<&Char> = glyphs.iter().filter_map(|g| chars.get(g.source)).map(|c| &**c).collect();
        let fractions = scripts::fraction_members(&own, &bars, input.page, input.angle);
        let roles = roles_of(lines_of(&glyphs, &chars, input), input, &fractions);
        let keeps_font_styles = options.keeps_font_styles || has_contrast(&glyphs, em, &chars);
        write(cell, &glyphs, em, &roles, &chars, Options { keeps_font_styles, ..options })
    })
}
