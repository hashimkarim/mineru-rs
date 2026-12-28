//! Paragraphs: broken into lines, split over pages, and drawn.

use std::rc::Rc;

use crate::canvas::{Canvas, Paint, Text};
use crate::fragment::{Fragment, Kind, Link, Mark, Picture};
use crate::lines::{self, Line, PlainLine, PlainWord, TOLERANCE};
use crate::pdf::Target;
use crate::words::{self, Class, Word};
use crate::{Color, Failed, Font};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

/// How a paragraph is set.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub font: Font,
    pub size: f64,
    /// The distance of lines.
    pub leading: f64,
    pub color: Color,
    pub align: Align,
    pub space_before: f64,
    pub space_after: f64,
    pub left: f64,
    /// More room on the left of the first line; may be less than nothing.
    pub first_left: f64,
    pub keep_with_next: bool,
    pub background: Option<Color>,
    /// The colour, width and radius of the line around it.
    pub border: Option<(Color, f64, f64)>,
    pub padding: f64,
    /// Whether lines may end between any two characters.
    pub is_cjk: bool,
    /// Whether lines are as high as what is in them needs.
    pub has_high_lines: bool,
    /// Whether a page may end after the first line, and start with the last.
    pub allows_single_lines: bool,
}

#[derive(Clone, Debug)]
enum Content {
    Fragments(Vec<Rc<Fragment>>),
    /// Words of a paragraph with one look that was split.
    Plain(Rc<Fragment>, Vec<PlainWord>),
    /// Words of several looks that were broken into lines.
    Words(Vec<Word>),
}

#[derive(Clone, Debug)]
enum Lines {
    Plain {
        look: Rc<Fragment>,
        lines: Vec<PlainLine>,
        reach: (f64, f64),
    },
    Mixed(Vec<Line>),
    /// Lines of several looks in a paragraph that has one. Python takes their
    /// height and fails when it draws them.
    Broken(usize),
}

#[derive(Clone, Debug)]
pub struct Paragraph {
    pub style: Rc<Style>,
    content: Content,
    lines: Option<Lines>,
    width: f64,
    height: f64,
    /// Whether it is the first part of a paragraph and keeps its lines.
    is_part: bool,
    has_objects: bool,
}

/// What becomes of a paragraph that does not fit.
pub enum Split {
    /// No part of it fits.
    Nothing,
    /// All of it fits.
    Whole,
    Parts(Box<[Paragraph; 2]>),
}

/// The height that says that something does not fit at all.
pub(crate) const TOO_HIGH: f64 = 2_147_483_647.0;

impl Lines {
    fn len(&self) -> usize {
        match self {
            Lines::Plain { lines, .. } => lines.len(),
            Lines::Mixed(lines) => lines.len(),
            Lines::Broken(count) => *count,
        }
    }
}

impl Paragraph {
    pub fn new(style: Rc<Style>, fragments: Vec<Fragment>) -> Paragraph {
        Paragraph::of(style, Content::Fragments(fragments.into_iter().map(Rc::new).collect()))
    }

    fn of(style: Rc<Style>, content: Content) -> Paragraph {
        Paragraph { style, content, lines: None, width: 0.0, height: 0.0, is_part: false, has_objects: false }
    }

    /// Breaks it into lines for a width and gives its size.
    pub fn wrap(&mut self, width: f64) -> Result<(f64, f64), Failed> {
        if width < TOLERANCE {
            return Ok((0.0, TOO_HIGH));
        }
        self.width = width;
        let style = self.style.clone();
        let widths = [width - (style.left + style.first_left), width - style.left];
        let lines = if style.is_cjk { self.break_cjk(widths) } else { self.break_words(widths)? };
        let count = lines.len() as f64;
        self.height = match &lines {
            Lines::Mixed(lines) if style.has_high_lines => {
                lines.iter().fold(0.0, |height, line| height + (line.ascent - line.descent).max(style.leading))
            }
            Lines::Plain { reach, .. } if style.has_high_lines => count * style.leading.max(reach.0 - reach.1),
            _ => count * style.leading,
        };
        self.lines = Some(lines);
        Ok((width, self.height))
    }

    fn break_words(&mut self, widths: [f64; 2]) -> Result<Lines, Failed> {
        let (look, words) = match &self.content {
            Content::Fragments(fragments) if fragments.len() == 1 && !fragments[0].is_object() => {
                let look = &fragments[0];
                let text = look.text.trim_matches(words::is_blank);
                let words = if text.is_empty() { Vec::new() } else { words::split(text) };
                (look.clone(), words.into_iter().map(|word| PlainWord::new(word, Class::Plain)).collect())
            }
            Content::Plain(look, words) => {
                let is_empty = words.iter().all(|word| word.piece.text.trim_matches(words::is_blank).is_empty());
                (look.clone(), if is_empty { Vec::new() } else { words.clone() })
            }
            Content::Fragments(_) | Content::Words(_) => {
                let words = self.words();
                let (lines, words) = lines::mixed(words, widths, self.style.has_high_lines)?;
                self.content = Content::Words(words);
                return Ok(Lines::Mixed(lines));
            }
        };
        let reach = look.look.font.reach(look.look.size);
        Ok(Lines::Plain { lines: lines::plain(&look, words, widths), look, reach })
    }

    fn words(&self) -> Vec<Word> {
        match &self.content {
            Content::Fragments(fragments) => words::read(fragments),
            Content::Words(words) => words::rejoined(words),
            Content::Plain(..) => Vec::new(),
        }
    }

    fn break_cjk(&mut self, widths: [f64; 2]) -> Lines {
        let kept = self.lines.take().filter(|_| self.is_part);
        self.has_objects = match &self.content {
            Content::Fragments(fragments) => fragments.iter().any(|fragment| fragment.text.is_empty()),
            _ => false,
        };
        if self.has_objects
            && let Some(lines) = kept
        {
            return lines;
        }
        let has_pictures = self.style.has_high_lines;
        let (look, text) = match &self.content {
            Content::Fragments(fragments) if self.has_objects || fragments.len() != 1 => {
                return kept.unwrap_or_else(|| {
                    Lines::Mixed(lines::cjk_mixed(fragments, widths, self.has_objects, has_pictures))
                });
            }
            Content::Fragments(fragments) => (fragments[0].clone(), fragments[0].text.clone()),
            Content::Plain(look, words) => {
                (look.clone(), words.iter().map(|word| word.piece.text.as_str()).collect::<String>())
            }
            Content::Words(_) => return Lines::Mixed(Vec::new()),
        };
        match kept {
            Some(Lines::Plain { lines, reach, .. }) => Lines::Plain { look, lines, reach },
            Some(other) => Lines::Broken(other.len()),
            None => {
                let reach = (look.look.size, -0.2 * look.look.size);
                Lines::Plain { lines: lines::cjk_plain(&look, &text, widths), look, reach }
            }
        }
    }

    pub(crate) fn with_high_lines(mut self) -> Paragraph {
        self.style = Rc::new(Style { has_high_lines: true, ..(*self.style).clone() });
        self
    }

    /// Its height when its lines are as high as their raised and lowered
    /// letters need, and how far these reach above and below the top.
    pub(crate) fn letter_reach(&mut self) -> Result<(f64, f64, f64), Failed> {
        let leading = self.style.leading;
        match &mut self.lines {
            Some(Lines::Mixed(lines)) if !lines.is_empty() => {
                for line in lines.iter_mut() {
                    for fragment in line.fragments.iter().filter(|fragment| !fragment.text.is_empty()) {
                        let (ascent, descent) = fragment.look.font.reach(fragment.look.size);
                        line.ascent = line.ascent.max(ascent + fragment.look.rise);
                        line.descent = line.descent.min(descent + fragment.look.rise);
                    }
                }
                self.height = pyext::pysum(lines.iter().map(|line| leading.max(line.ascent - line.descent)));
                let mut baseline = lines[0].size;
                let (mut top, mut bottom, mut before) = (0.0f64, 0.0f64, 0.0);
                for (i, line) in lines.iter().enumerate() {
                    if i > 0 {
                        baseline += before + (leading * 5.0 / 6.0).max(line.ascent);
                    }
                    top = top.min(baseline - line.ascent);
                    bottom = bottom.max(baseline - line.descent);
                    before = (leading / 6.0).max(-line.descent);
                }
                Ok((self.height, top, bottom))
            }
            Some(Lines::Plain { look, lines, reach: (ascent, descent) }) => {
                let baseline = look.look.size;
                let below = lines.len().saturating_sub(1) as f64 * leading.max(*ascent - *descent);
                Ok((self.height, baseline - *ascent, baseline + below - *descent))
            }
            _ => Err(Failed),
        }
    }

    /// The width of its longest word.
    pub fn min_width(&self) -> f64 {
        let most = |widths: &mut dyn Iterator<Item = f64>| widths.fold(0.0, f64::max);
        match &self.content {
            // Lines of East Asian text may end after each character.
            Content::Fragments(fragments) if self.style.is_cjk => most(&mut fragments.iter().flat_map(|fragment| {
                let picture = fragment.as_picture().map(|picture| picture.width);
                let letters = fragment.text.chars().filter(|c| !pyext::is_space(*c));
                picture.into_iter().chain(letters.map(|c| fragment.width(c.encode_utf8(&mut [0; 4]))))
            })),
            Content::Fragments(fragments) if fragments.len() == 1 => {
                most(&mut fragments[0].text.split(' ').map(|word| fragments[0].width(word)))
            }
            Content::Plain(look, words) => most(&mut words.iter().map(|word| look.width(&word.piece.text))),
            _ => most(&mut self.words().iter().map(|word| word.width)),
        }
    }

    /// The parts of it on two pages, of which the first is no higher than
    /// `height`.
    pub fn split(&mut self, width: f64, height: f64) -> Result<Split, Failed> {
        if width < TOLERANCE || height < TOLERANCE {
            return Ok(Split::Nothing);
        }
        if self.lines.is_none() {
            self.wrap(width)?;
        }
        let Some(lines) = &self.lines else { return Ok(Split::Nothing) };
        let style = &self.style;
        let (mut count, mut used) = (0, 0.0);
        match lines {
            Lines::Mixed(lines) if style.has_high_lines => {
                for line in lines {
                    let next = used + (line.ascent - line.descent).max(style.leading);
                    if next > height + 1e-8 {
                        break;
                    }
                    used = next;
                    count += 1;
                }
            }
            _ => {
                let leading = if style.has_high_lines { style.leading.max(1.2 * style.size) } else { style.leading };
                count = (height / leading) as usize;
                used = count as f64 * leading;
            }
        }
        if count == 0 || (!style.allows_single_lines && count <= 1) {
            self.lines = None;
            return Ok(Split::Nothing);
        }
        if lines.len() <= count {
            return Ok(Split::Whole);
        }
        if !style.allows_single_lines && lines.len() == count + 1 {
            if lines.len() <= 3 {
                self.lines = None;
                return Ok(Split::Nothing);
            }
            count -= 1;
        }
        let (contents, first_lines) = self.halves(lines, count)?;
        let [first, second] = contents;
        let mut first = Paragraph::of(style.clone(), first);
        first.lines = Some(first_lines);
        first.is_part = true;
        (first.width, first.height) = (width, used);
        let rest = if style.first_left == 0.0 {
            style.clone()
        } else {
            Rc::new(Style { first_left: 0.0, ..(**style).clone() })
        };
        Ok(Split::Parts(Box::new([first, Paragraph::of(rest, second)])))
    }

    /// What is in the first lines and in the others, and the first lines.
    fn halves(&self, lines: &Lines, count: usize) -> Result<([Content; 2], Lines), Failed> {
        Ok(match (lines, &self.content) {
            (Lines::Broken(_), _) => return Err(Failed),
            (Lines::Plain { look, lines, reach }, _) => {
                let (first, second) = lines.split_at(count);
                let content = |lines| Content::Plain(look.clone(), plain_words(lines));
                let kept = Lines::Plain { look: look.clone(), lines: first.to_vec(), reach: *reach };
                ([content(first), content(second)], kept)
            }
            (Lines::Mixed(lines), Content::Words(words)) => {
                let start = lines[count].first;
                let first = words[..start].to_vec();
                let content = |words| Ok(Content::Words(without_break(words)?));
                ([content(first)?, content(words[start..].to_vec())?], Lines::Mixed(lines[..count].to_vec()))
            }
            (Lines::Mixed(lines), _) => {
                let (first, second) = lines.split_at(count);
                let (mut first, mut second) = (first.to_vec(), second.to_vec());
                if !self.has_objects {
                    // Lines are joined with blanks.
                    for part in [&mut first, &mut second] {
                        let last = part.len() - 1;
                        for fragment in part[..last].iter_mut().filter_map(|line| line.fragments.last_mut()) {
                            if !fragment.text.ends_with(' ') {
                                fragment.text.push(' ');
                            }
                        }
                    }
                }
                let content = |lines: &[Line]| {
                    Content::Fragments(
                        lines.iter().flat_map(|line| line.fragments.iter().cloned().map(Rc::new)).collect(),
                    )
                };
                ([content(&first), content(&second)], Lines::Mixed(first))
            }
        })
    }

    /// The sizes of all letters in it, before it was broken into lines.
    pub fn sizes(&self) -> Vec<f64> {
        match &self.content {
            Content::Fragments(fragments) => fragments.iter().map(|fragment| fragment.look.size).collect(),
            Content::Plain(look, _) => vec![look.look.size],
            Content::Words(_) => Vec::new(),
        }
    }

    /// Whether it shows letters or formulas.
    pub fn is_visible(&self) -> bool {
        let is_text = |text: &str| !text.trim_matches([' ', '\n', '\t', '\r', '\u{200b}']).is_empty();
        match &self.content {
            Content::Fragments(fragments) => {
                fragments.iter().any(|fragment| is_text(&fragment.text) || fragment.as_picture().is_some())
            }
            _ => true,
        }
    }

    /// The widths of its lines as they are now.
    pub fn line_widths(&self) -> Vec<f64> {
        match &self.lines {
            Some(Lines::Plain { lines, .. }) => lines.iter().map(|line| self.width - line.0).collect(),
            Some(Lines::Mixed(lines)) => lines.iter().map(|line| self.width - line.extra).collect(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn draw(&self, canvas: &mut Canvas) -> Result<(), Failed> {
        let Some(lines) = &self.lines else { return Err(Failed) };
        let style = &*self.style;
        let border = style.border.filter(|border| border.1 != 0.0);
        if style.background.is_some() || border.is_some() {
            canvas.save();
            if let Some((color, width, _)) = border {
                canvas.stroke_color(color);
                canvas.line_width(width);
            }
            if let Some(color) = style.background {
                canvas.fill_color(color);
            }
            let paint = match (border, style.background) {
                (Some(_), Some(_)) => Paint::Both,
                (Some(_), None) => Paint::Stroke,
                _ => Paint::Fill,
            };
            let padding = style.padding;
            let (x, y) = (style.left - padding, -padding);
            let (width, height) = (self.width - style.left + padding + padding, self.height + padding + padding);
            match border {
                Some((_, _, radius)) if radius != 0.0 => canvas.round_rect(x, y, width, height, radius, paint),
                _ => canvas.rect(x, y, width, height, paint),
            }
            canvas.restore();
        }
        if lines.len() == 0 {
            return Ok(());
        }
        canvas.save();
        let text = match lines {
            Lines::Plain { look, lines, reach } => self.plain_text(canvas, look, lines, *reach),
            Lines::Mixed(lines) => self.mixed_text(canvas, lines),
            Lines::Broken(_) => return Err(Failed),
        };
        canvas.draw(text);
        canvas.restore();
        Ok(())
    }

    fn plain_text(&self, canvas: &mut Canvas, fragment: &Fragment, lines: &[PlainLine], reach: (f64, f64)) -> Text {
        let style = &*self.style;
        let look = &*fragment.look;
        let top = self.height - look.size;
        canvas.fill_color(look.color);
        let mut text = canvas.text(style.left, top);
        let leading = if style.has_high_lines { style.leading.max(reach.0 - reach.1) } else { style.leading };
        text.set_font(canvas, look.font, look.size, Some(leading));
        for (i, (extra, words)) in lines.iter().enumerate() {
            let start = if i == 0 { style.first_left } else { 0.0 };
            let shown: Vec<&str> = words.iter().map(|word| word.piece.text.as_str()).collect();
            let shown = shown.join(" ");
            let blanks = words.len() + shown.matches('\u{a0}').count() - 1;
            let is_simple = *extra > -1e-8 || blanks == 0;
            let left = match style.align {
                Align::Center if is_simple => start + 0.5 * extra,
                _ => start,
            };
            if is_simple {
                text.move_by(left);
                text.show_line(canvas, &shown);
            } else {
                // Centred text changes the width of blanks first.
                if style.align == Align::Left {
                    text.move_by(left);
                }
                text.set_word_space(extra / blanks as f64);
                if style.align == Align::Center {
                    text.move_by(left);
                }
                text.show_line(canvas, &shown);
                text.set_word_space(0.0);
            }
            text.move_by(-left);
            let width = look.font.width(&shown, look.size);
            let line_top = top - i as f64 * style.leading;
            // ReportLab forgets the left edge under all lines but the first.
            let x = if i == 0 { left + style.left } else { left };
            for mark in &look.marks {
                let y = line_top + mark.rise + offset(mark) * look.size;
                draw_mark(canvas, (x, x + width), y, look.color);
            }
            let (x, y) = (left + style.left, line_top - look.size / 8.0);
            for link in &look.links {
                draw_link(canvas, link, [x, y, x + width, y + style.leading]);
            }
        }
        text
    }

    fn mixed_text(&self, canvas: &mut Canvas, lines: &[Line]) -> Text {
        let style = &*self.style;
        let size = lines[0].size;
        let top = self.height - size;
        let mut text = canvas.text(style.left, top);
        (text.font, text.leading) = (None, None);
        let mut state = Drawn { y: top, color: None, rise: 0.0, below: None };
        for (i, line) in lines.iter().enumerate() {
            let start = if i == 0 { style.first_left } else { 0.0 };
            let no_breaks = |fragment: &Fragment| match fragment.is_object() {
                true => 0,
                false => fragment.text.matches('\u{a0}').count(),
            };
            let blanks = (line.word_count + line.fragments.iter().map(no_breaks).sum::<usize>()) as i64 - 1;
            let is_simple = line.extra > -1e-8 || blanks <= 0;
            let left = match style.align {
                Align::Center if is_simple => start + 0.5 * line.extra,
                _ => start,
            };
            if style.align == Align::Left || is_simple {
                text.move_by(left);
            }
            if !is_simple {
                text.set_word_space(line.extra / blanks as f64);
            }
            self.line_text(canvas, &mut text, &mut state, line, left);
            if !is_simple {
                text.set_word_space(0.0);
            }
            text.move_by(-left);
            state.y -= if style.has_high_lines { style.leading.max(1.2 * size) } else { style.leading };
        }
        text
    }

    fn line_text(&self, canvas: &mut Canvas, text: &mut Text, state: &mut Drawn, line: &Line, left: f64) {
        let style = &*self.style;
        let line_start = text.start.0;
        let mut leading = style.leading;
        let mut above = None;
        if style.has_high_lines {
            let ascent = (5.0 / 6.0 * leading).max(line.ascent);
            let descent = (1.0 / 6.0 * leading).max(-line.descent);
            leading = ascent + descent;
            above = Some((ascent, descent));
        }
        if text.leading != Some(leading) {
            text.set_leading(leading);
        }
        // Lines under text and links follow it only if the text was moved.
        let mut y = state.y;
        if let Some((ascent, descent)) = above {
            if let Some((below, last)) = state.below {
                if last != leading {
                    y += leading - last;
                }
                if (below - ascent - y).abs() > 1e-8 {
                    y = below - ascent;
                    state.y = y;
                    text.move_to(line_start, y);
                }
            }
            state.below = Some((y - descent, leading));
        }
        let mut x = left + style.left;
        let mut blanks = 0;
        let (mut marks, mut links): (Vec<DrawnMark>, Vec<DrawnLink>) = Default::default();
        for (i, fragment) in line.fragments.iter().enumerate() {
            let is_last = i + 1 == line.fragments.len();
            let start = x + blanks as f64 * text.word_space;
            if fragment.is_object() {
                match &fragment.kind {
                    Kind::Picture(Picture { formula, width, height, shift, .. }) => {
                        let scale = (width / formula.width.max(1.0)).min(height / formula.height.max(1.0));
                        canvas.formula(formula, start, y + shift, scale);
                        x += width;
                        text.move_by(start + width - text.start.0);
                    }
                    Kind::Anchor(name) => canvas.mark(name, x, y + leading),
                    _ => {}
                }
                if is_last {
                    if text.font.is_none() {
                        text.set_font(canvas, style.font, style.size, Some(style.size * 1.2));
                    }
                    text.show_line(canvas, "");
                }
                continue;
            }
            let look = &*fragment.look;
            let before = if i > 0 { line.fragments[i - 1].text.as_str() } else { "" };
            let trailing = &before[before.trim_end_matches(words::is_blank).len()..];
            let end = start - text.font.map_or(0.0, |(font, size)| font.width(trailing, size));
            if text.font != Some((look.font, look.size)) {
                text.set_font(canvas, look.font, look.size, None);
            }
            if state.color != Some(look.color) {
                state.color = Some(look.color);
                text.fill_color(canvas, look.color);
            }
            if state.rise != look.rise {
                state.rise = look.rise;
                text.set_rise(look.rise);
            }
            for mark in marks.iter_mut().filter(|mark| !look.marks.contains(&mark.mark)) {
                mark.end.get_or_insert(end);
            }
            for link in links.iter_mut().filter(|link| !look.links.contains(&link.link)) {
                link.end.get_or_insert(end);
            }
            if is_last {
                text.show_line(canvas, &fragment.text);
            } else {
                text.show(canvas, &fragment.text);
            }
            for &mark in &look.marks {
                match marks.iter_mut().find(|drawn| drawn.mark == mark && drawn.end.is_none()) {
                    Some(drawn) => drawn.size = drawn.size.max(look.size),
                    None => marks.push(DrawnMark { mark, color: look.color, start, size: look.size, end: None }),
                }
            }
            let (low, high) = (look.rise - 0.2 * look.size, look.rise + look.size);
            for link in &look.links {
                match links.iter_mut().find(|drawn| drawn.link == *link && drawn.end.is_none()) {
                    Some(drawn) => (drawn.low, drawn.high) = (drawn.low.min(low), drawn.high.max(high)),
                    None => links.push(DrawnLink { link: link.clone(), start: x, low, high, end: None }),
                }
            }
            x += look.font.width(&fragment.text, look.size);
            blanks += fragment.text.matches([' ', '\u{a0}']).count();
        }
        let end = x + (blanks as f64 - 1.0) * text.word_space;
        text.move_by(line_start - text.start.0);
        let y = state.y;
        links.sort_by_key(|drawn| drawn.link.number);
        for drawn in &links {
            draw_link(canvas, &drawn.link, [drawn.start, y + drawn.low, drawn.end.unwrap_or(end), y + drawn.high]);
        }
        marks.sort_by_key(|drawn| drawn.mark.number);
        for drawn in &marks {
            let y = y + drawn.mark.rise + offset(&drawn.mark) * drawn.size;
            draw_mark(canvas, (drawn.start, drawn.end.unwrap_or(end)), y, drawn.color);
        }
    }
}

/// What was said for the lines before.
struct Drawn {
    y: f64,
    color: Option<Color>,
    rise: f64,
    /// Where the last line ends below, and its height.
    below: Option<(f64, f64)>,
}

struct DrawnMark {
    mark: Mark,
    color: Color,
    start: f64,
    /// The largest size of text it belongs to.
    size: f64,
    end: Option<f64>,
}

struct DrawnLink {
    link: Link,
    start: f64,
    low: f64,
    high: f64,
    end: Option<f64>,
}

/// How far the line of a mark is above the text, for size 1.
fn offset(mark: &Mark) -> f64 {
    if mark.is_strike { 0.25 } else { -0.125 }
}

fn draw_mark(canvas: &mut Canvas, (start, end): (f64, f64), y: f64, color: Color) {
    if canvas.stroke() != Some(color) {
        canvas.stroke_color(color);
    }
    canvas.line((start, y), (end, y));
}

fn draw_link(canvas: &mut Canvas, link: &Link, corners: [f64; 4]) {
    let target = match link.to.strip_prefix('#') {
        _ if link.to.is_empty() => return,
        Some(name) => Target::Place(name.into()),
        None => Target::Url(link.to.clone()),
    };
    canvas.link(corners, target);
}

/// The words of some lines, with the parts of long ones put together.
fn plain_words(lines: &[PlainLine]) -> Vec<PlainWord> {
    let mut words = Vec::new();
    let mut open: Option<String> = None;
    for word in lines.iter().flat_map(|line| &line.1) {
        if word.class.is_part() {
            *open.get_or_insert_default() += &word.piece.text;
            if word.class == Class::Last {
                words.extend(open.take().map(|text| PlainWord::new(text, Class::Plain)));
            }
        } else {
            words.extend(open.take().map(|text| PlainWord::new(text, Class::Plain)));
            words.push(word.clone());
        }
    }
    words.extend(open.map(|text| PlainWord::new(text, Class::Plain)));
    words
}

/// Words without the ends of lines that a long word needed at the end. A
/// hyphen at the end stays.
fn without_break(mut words: Vec<Word>) -> Result<Vec<Word>, Failed> {
    while words.last().is_some_and(|word| word.class == Class::Injected) {
        words.pop();
    }
    let last = words.last_mut().ok_or(Failed)?;
    if last.class == Class::SoftPart {
        last.class = Class::SoftSpaced;
    }
    Ok(words)
}
