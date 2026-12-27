//! Paragraphs, with what interrupts them and what was lost between them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use blocks::block::{BBox, Content, Kind, Structure};
use blocks::span::{self, Span, Styles, plain};
use native::geom;
use native::glyphs;
use native::model::Char;
use pyext::re;

use super::{Assembler, Kept, Members, Part, Tagged, bbox};
use crate::lines::{self, Line, ink};
use crate::page::{self, Object};
use crate::tree::{Child, NodeId};

fn breaks(text: &str) -> bool {
    text.contains(['\r', '\n'])
}

/// The length of the text without spaces.
fn weight(text: &str) -> usize {
    text.chars().filter(|c| !pyext::is_space(*c)).count()
}

fn shown<'a>(objects: &'a [Arc<Object>]) -> impl DoubleEndedIterator<Item = &'a Arc<Char>> {
    objects.iter().flat_map(|object| &object.chars).filter(|c| c.has_text())
}

/// Whether two characters are neighbours on a line.
fn are_neighbours(left: &Char, right: &Char) -> bool {
    let (a, b) = (ink(left), ink(right));
    let height = geom::height(&a).max(geom::height(&b));
    let gap = b[0] - a[2];
    let drop = match (left.origin, right.origin) {
        (Some(from), Some(to)) => (from[1] - to[1]).abs(),
        _ => ((a[1] + a[3]) - (b[1] + b[3])).abs() / 2.0,
    };
    -0.15 * height <= gap && gap <= 1.5 * height && drop <= 0.4 * height
}

/// Splits a paragraph where a wide gap follows a sentence: the text, the
/// objects and the lines of each part. Empty if there is nothing to split.
fn split_at_gaps(lines: &[Line], content: &[Span], members: &[Arc<Object>]) -> Option<Vec<Split>> {
    if lines.len() < 4 {
        return None;
    }
    let steps: Vec<f64> = lines.windows(2).map(|p| p[1].baseline - p[0].baseline).collect();
    let pitch = geom::median(steps.iter().copied());
    if pitch <= 0.0
        || steps.iter().any(|step| *step <= 0.0)
        || steps.iter().filter(|step| (**step - pitch).abs() <= 0.1 * pitch).count() < 2
    {
        return None;
    }
    let left = geom::smallest(lines.iter().map(|line| line.bbox[0]))?;
    let is_cut = |i: &usize| {
        let (before, after) = (&lines[i - 1], &lines[*i]);
        steps[i - 1] >= 1.75 * pitch
            && before.text.ends_with(['.', '!', '?'])
            && after.text.chars().next().is_some_and(pyext::is_upper)
            && (before.bbox[0] - left).abs().max((after.bbox[0] - left).abs()) <= 0.35 * after.em
    };
    let mut cuts: Vec<usize> = (1..lines.len()).filter(is_cut).collect();
    if cuts.is_empty() {
        return None;
    }
    let text = plain(content);
    let offsets: Vec<usize> =
        text.chars().enumerate().filter(|(_, c)| !pyext::is_space(*c)).map(|(i, _)| i).collect();
    let compact = |text: &str| text.chars().filter(|c| !pyext::is_space(*c)).collect::<String>();
    let whole: String = lines.iter().map(|line| compact(&line.text)).collect();
    let glyphs: Vec<&Arc<Char>> = shown(members).collect();
    if whole != compact(&text)
        || glyphs.iter().any(|c| c.single().is_none())
        || glyphs.windows(2).any(|pair| pair[0].index >= pair[1].index)
        || glyphs.iter().map(|c| c.text.as_str()).collect::<String>() != whole
    {
        return None;
    }
    let mut parts = Vec::new();
    cuts.push(lines.len());
    let (mut start, mut first) = (0, 0);
    for end in cuts {
        let last = first + lines[start..end].iter().map(|line| weight(&line.text)).sum::<usize>();
        let part = span::slice(content, offsets[first], offsets[last - 1] + 1);
        let range = glyphs[first].index..=glyphs[last - 1].index;
        let cut = |object: &Arc<Object>| {
            let chars: Vec<Arc<Char>> = object.chars.iter().filter(|c| range.contains(&c.index)).cloned().collect();
            let boxes: Vec<BBox> = chars.iter().filter(|c| c.has_text()).map(|c| ink(c)).collect();
            let bbox = geom::hull(&boxes)?;
            if chars.len() == object.chars.len() {
                return Some(object.clone());
            }
            Some(Arc::new(Object { chars, bbox: Some(bbox), ..Object::clone(object) }))
        };
        let owned: Vec<Arc<Object>> = members.iter().filter_map(cut).collect();
        if owned.is_empty() {
            return None;
        }
        parts.push(Split { spans: part, members: owned, lines: start..end });
        (start, first) = (end, last);
    }
    Some(parts)
}

struct Split {
    spans: Vec<Span>,
    members: Vec<Arc<Object>>,
    lines: std::ops::Range<usize>,
}

impl Assembler<'_> {
    /// Whether a short number of its own stands in a line of the paragraph.
    fn is_inline_number(&mut self, paragraph: NodeId, child: NodeId) -> Kept<bool> {
        let node = self.node(child);
        if node.role != "P" || node.actual_text.is_some() {
            return Ok(false);
        }
        let members = self.objects(child)?;
        let chars: Vec<&Arc<Char>> = shown(&members).take(6).collect();
        let text: String = chars.iter().map(|c| c.text.as_str()).collect();
        if !re!(r"^\d{1,4}[.)]?\z").is_match(&text) {
            return Ok(false);
        }
        let own: HashSet<usize> = members.iter().map(|object| object.index).collect();
        let around = self.objects(paragraph)?;
        let (first, last) = (chars[0], chars[chars.len() - 1]);
        let mut previous: Option<&Arc<Char>> = None;
        let mut is_after = false;
        for object in around.iter() {
            if own.contains(&object.index) {
                is_after = true;
            } else if !is_after {
                previous = object.chars.iter().rev().find(|c| c.has_text()).or(previous);
            } else if let Some(next) = object.chars.iter().find(|c| c.has_text()) {
                return Ok(are_neighbours(last, next)
                    && match previous {
                        Some(previous) => are_neighbours(previous, first),
                        None => next.text.chars().all(pyext::is_alpha),
                    });
            }
        }
        Ok(false)
    }

    /// The parts of an element in their order. With `paragraph`, elements
    /// inside it that are paragraphs stay apart.
    fn parts(&mut self, id: NodeId, paragraph: Option<NodeId>, out: &mut Vec<Part>) -> Kept<()> {
        let node = self.node(id);
        let role = &*node.role;
        let is_whole = node.actual_text.is_some()
            || role == "Formula" && self.formula(id)?.is_some_and(|latex| !latex.is_empty());
        let looks = &node.attributes;
        if role == "Artifact" {
            return Ok(());
        }
        if !is_whole && matches!(role, "Figure" | "Table") {
            out.extend(self.emit(id)?.into_iter().map(|b| Part::Block(Box::new(b))));
            return Ok(());
        }
        if !is_whole && role == "Formula" {
            let spans = self.spans(id)?;
            if spans.is_empty() {
                out.extend(self.emit(id)?.into_iter().map(|b| Part::Block(Box::new(b))));
            } else {
                out.push(Part::Text(spans, self.objects(id)?.to_vec()));
            }
            return Ok(());
        }
        if is_whole
            || matches!(role, "Link" | "Strong" | "Em" | "Code")
            || looks.decoration.is_some()
            || looks.baseline_shift.is_some()
        {
            out.push(Part::Text(self.spans(id)?, self.objects(id)?.to_vec()));
            return Ok(());
        }
        for child in &node.children {
            if let Child::Node(child) = child {
                let inner = self.node(*child);
                let is_block = matches!(&*inner.role, "P" | "L" | "H" | "Title") || inner.heading().is_some();
                match paragraph {
                    Some(paragraph) if is_block && !self.is_inline_number(paragraph, *child)? => {
                        out.extend(self.emit(*child)?.into_iter().map(|b| Part::Block(Box::new(b))));
                    }
                    _ => self.parts(*child, paragraph, out)?,
                }
                continue;
            }
            let Some(mut objects) = self.content(child) else { continue };
            if paragraph.is_some() {
                let with_mark = |o: Arc<Object>| {
                    let mark = self.punctuation.get(&o.index).cloned();
                    std::iter::once(o).chain(mark)
                };
                objects = objects.into_iter().flat_map(with_mark).collect();
            }
            out.push(Part::Text(self.spans_of(&objects, None), objects));
        }
        Ok(())
    }

    /// Whether the author broke the lines, and not PDFium.
    fn has_own_breaks(&mut self, id: NodeId, spans: &[Span], members: &[Arc<Object>]) -> Kept<bool> {
        if !breaks(&plain(spans)) {
            return Ok(false);
        }
        let is_broken = |object: &Arc<Object>| {
            object.chars.iter().any(|c| !c.is_generated && breaks(&c.text))
                || object.marks.iter().any(|mark| mark.actual_text.as_deref().is_some_and(breaks))
        };
        if members.iter().any(is_broken) {
            return Ok(true);
        }
        let own: HashSet<usize> = members.iter().map(|object| object.index).collect();
        let mut pending = vec![id];
        while let Some(id) = pending.pop() {
            let node = self.node(id);
            if node.actual_text.as_deref().is_some_and(breaks)
                && self.objects(id)?.iter().any(|object| own.contains(&object.index))
            {
                return Ok(true);
            }
            pending.extend(node.child_nodes());
        }
        Ok(false)
    }

    fn row(&self, line: &Line) -> Option<BBox> {
        page::normalized(&line.bbox, self.page.size)
    }

    /// One block of text, or none if its paragraphs were lost.
    fn piece(
        &mut self,
        id: NodeId,
        kind: Kind,
        spans: Vec<Span>,
        members: Vec<Arc<Object>>,
    ) -> Kept<Option<Tagged>> {
        let node = self.node(id);
        let is_replaced = node.actual_text.is_some();
        let content = if is_replaced { spans.clone() } else { super::spans::fold(&spans) };
        let bbox = page::hull(&members).and_then(|b| page::normalized(&b, self.page.size));
        let bbox = bbox.filter(|_| node.role == "P");
        let rows = if bbox.is_some() { lines::lines(&members) } else { Vec::new() };
        if !is_replaced
            && bbox.is_some_and(|b| geom::height(&b) >= 0.22)
            && weight(&plain(&content)) >= 250
            && !self.has_own_breaks(id, &spans, &members)?
            && lines::is_collapsed(&rows, self.page.size[1])
        {
            self.pending.flattened.extend(members.iter().map(|object| object.index));
            return Ok(None);
        }
        let mut block = self.block_of(id, kind, Content::Spans(content.clone()), &members)?;
        if rows.len() >= 4
            && !is_replaced
            && kind == Kind::Text
            && !self.has_own_breaks(id, &spans, &members)?
            && let Some(parts) = split_at_gaps(&rows, &content, &members)
        {
            for part in parts {
                let mut split = self.block_of(id, kind, Content::Spans(part.spans), &part.members)?;
                split.block.hints.tagged_lines = rows[part.lines].iter().filter_map(|row| self.row(row)).collect();
                block.parts.push(split);
            }
        }
        if rows.len() > 1 {
            block.block.hints.tagged_lines = rows.iter().filter_map(|row| self.row(row)).collect();
        }
        let marks = members.iter().filter(|object| object.mcid == -1).map(|object| object.index);
        self.pending.punctuation.extend(marks);
        Ok(Some(block))
    }

    pub(super) fn paragraph(&mut self, id: NodeId, kind: Kind) -> Kept<Vec<Tagged>> {
        let is_paragraph = self.node(id).role == "P";
        let mut parts = Vec::new();
        self.parts(id, is_paragraph.then_some(id), &mut parts)?;
        let mut blocks = Vec::new();
        let (mut spans, mut members) = (Vec::new(), Vec::new());
        for part in parts {
            match part {
                Part::Text(text, objects) => {
                    span::extend(&mut spans, text);
                    members.extend(objects);
                }
                Part::Block(block) => {
                    let (spans, members) = (std::mem::take(&mut spans), std::mem::take(&mut members));
                    if !spans.is_empty() {
                        blocks.extend(self.piece(id, kind, spans, members)?);
                    }
                    blocks.push(*block);
                }
            }
        }
        if !spans.is_empty() {
            blocks.extend(self.piece(id, kind, spans, members)?);
        }
        if !is_paragraph || blocks.len() < 2 {
            return Ok(blocks);
        }
        self.restore_heading(id, &mut blocks);
        Ok(self.group_bullets(id, blocks))
    }

    /// Makes the text before a paragraph a heading if the file calls it one.
    fn restore_heading(&self, id: NodeId, blocks: &mut [Tagged]) {
        let [first, next, ..] = blocks else { return };
        let Some(level) = self.tree.mapped_heading(id) else { return };
        let (a, b) = (bbox(first), bbox(next));
        let length = pyext::len(&first.block.plain());
        if first.node == Some(id)
            && next.node != Some(id)
            && next.block.kind == Kind::Text
            && (1..=160).contains(&length)
            && a[3] < b[1]
            && a[0] <= b[0] + 0.012
            && geom::height(&a) <= 0.06
        {
            first.block.kind = Kind::ParagraphTitle;
            first.block.level = Some((level + 1).min(6));
        }
    }

    /// Makes lists of paragraphs in this one that begin with the same bullet
    /// and hang by the same indent.
    fn group_bullets(&self, id: NodeId, blocks: Vec<Tagged>) -> Vec<Tagged> {
        let mut indents: HashMap<NodeId, (f64, f64)> = HashMap::new();
        for child in self.node(id).child_nodes().filter(|child| self.node(*child).role == "P") {
            let looks = &self.node(child).attributes;
            if let (Some(start), Some(first)) = (looks.start_indent, looks.text_indent)
                && start > first
            {
                indents.insert(child, (start, first));
            }
        }
        if indents.len() < 2 {
            return blocks;
        }
        let key = |tagged: &Tagged| {
            let indent = *indents.get(&tagged.node?).filter(|_| tagged.block.kind == Kind::Text)?;
            let text = tagged.block.plain();
            let found = re!(r"^([•▪◦‣])\s*\S").captures(pyext::lstrip(&text))?;
            Some((found[1].to_string(), indent))
        };
        let mut out: Vec<Tagged> = Vec::new();
        let mut group: Vec<Tagged> = Vec::new();
        let mut group_key = None;
        let close = |group: &mut Vec<Tagged>, out: &mut Vec<Tagged>| {
            if group.len() < 2 {
                return out.append(group);
            }
            let hull = geom::hull(&group.iter().map(bbox).collect::<Vec<_>>());
            let logical = group[0].block.hints.structure.as_ref().and_then(|s| s.logical.clone());
            let items = std::mem::take(group).into_iter().map(|item| item.block).collect();
            let mut list = Tagged::untagged(blocks::block::Block::new(Kind::List, hull, Content::Blocks(items)));
            list.block.hints.starts_paragraph = true;
            let node = self.node(id).name.clone();
            list.block.hints.structure = Some(Box::new(Structure { node, logical, ..Structure::default() }));
            list.node = Some(id);
            out.push(list);
        };
        for tagged in blocks {
            let own = key(&tagged);
            if own.is_none() || own != group_key {
                close(&mut group, &mut out);
            }
            if own.is_some() { group.push(tagged) } else { out.push(tagged) }
            group_key = own;
        }
        close(&mut group, &mut out);
        out
    }

    /// Joins a paragraph that fills the rest of the last line of the one
    /// before it.
    pub(super) fn join_tail(&mut self, before: NodeId, left: &mut Tagged, id: NodeId, right: &Tagged) -> bool {
        let (Ok(owned), Ok(others)) = (self.objects(before), self.objects(id)) else { return false };
        let Some((rows, last)) = self.goes_on(left, right, &owned, &others) else { return false };
        let previous = left.block.plain();
        let following = right.block.plain();
        let mut spans = left.block.spans().to_vec();
        restore_subscript(&mut spans, &owned, &last);
        span::push_text(&mut spans, blocks::text::boundary(&previous, &following).1, Styles::NONE);
        span::extend(&mut spans, right.block.spans().to_vec());
        let (a, b) = (bbox(left), bbox(right));
        let all = geom::union(&a, &b);
        let hints = &mut left.block.hints;
        hints.lines = Some(vec![all]);
        hints.glyphs = glyphs::merge([std::mem::take(&mut hints.glyphs), right.block.hints.glyphs.clone()]);
        if hints.tagged_lines.is_empty() {
            hints.tagged_lines = rows.iter().filter_map(|row| page::normalized(&row.bbox, self.page.size)).collect();
        }
        if let Some(end) = hints.tagged_lines.last_mut() {
            *end = geom::union(end, &b);
        }
        left.block.bbox = Some(all);
        left.block.content = Content::Spans(spans);
        true
    }

    /// The lines of the paragraph `left` and its last one, if `right` ends it.
    fn goes_on(&self, left: &Tagged, right: &Tagged, owned: &Members, others: &Members) -> Option<(Vec<Line>, Line)> {
        let (a, b) = (bbox(left), bbox(right));
        if b[0] <= a[0] || b[1] >= a[3] || b[3] <= a[1] {
            return None;
        }
        let (previous, following) = (left.block.plain(), right.block.plain());
        let start = following.chars().next()?;
        if !pyext::is_alpha(start)
            || previous.ends_with(['.', '!', '?', '。', '！', '？', ':', '：'])
            || re!(r"^[A-Za-z][.)]\s").is_match(&following)
        {
            return None;
        }
        let (rows, tail) = (lines::lines(owned), lines::lines(others));
        let (2.., [next]) = (rows.len(), &tail[..]) else { return None };
        let last = rows.last()?.clone();
        let em = last.em.min(next.em);
        let gap = next.bbox[0] - last.bbox[2];
        let [width, _] = self.page.size;
        let is_turned = |object: &Arc<Object>| object.chars.iter().any(|c| c.rotation != 0.0);
        if !(em > 0.0
            && (last.baseline - next.baseline).abs() <= 0.25 * em
            && -0.15 * em <= gap
            && gap <= 1.5 * em
            && b[2] * width <= a[2] * width + 0.5 * em)
            || owned.iter().chain(others.iter()).any(is_turned)
            || !next.text.starts_with(start)
        {
            return None;
        }
        let end = owned.last()?.chars.last()?;
        if !end.is_space() && gap < 0.3 * em {
            return None;
        }
        // Text to the right on the same line would belong to it as well.
        let (from, edge) = (b[2] * width, a[2] * width);
        let is_after = |c: &Arc<Char>| {
            let Some(origin) = c.origin.filter(|_| c.has_text()) else { return false };
            let x = ink(c)[0];
            from <= x
                && x <= (from + 1.5 * em).min(edge + 0.5 * em)
                && (origin[1] - last.baseline).abs() <= 0.25 * em
        };
        let index = others.last()?.index;
        let later = self.page.objects.iter().filter(|object| object.index > index);
        if later.flat_map(|object| &object.chars).any(is_after) {
            return None;
        }
        Some((rows, last))
    }
}

/// Lowers a small digit at the end of the text that is only drawn lower.
fn restore_subscript(spans: &mut Vec<Span>, members: &[Arc<Object>], line: &Line) {
    let Some(last) = shown(members).next_back() else { return };
    let Some(Span::Text { content, styles }) = spans.last() else { return };
    let bbox = last.loose.unwrap_or(last.bbox);
    let is_low = last.origin.is_some_and(|origin| {
        let drop = origin[1] - line.baseline;
        0.12 * line.em <= drop && drop <= 0.65 * line.em
    });
    if !last.text.chars().all(pyext::is_decimal)
        || !content.ends_with(&*last.text)
        || geom::height(&bbox) >= 0.85 * line.em
        || !is_low
        || styles.has(Styles::SUBSCRIPT)
        || styles.has(Styles::SUPERSCRIPT)
    {
        return;
    }
    let (content, styles) = (pyext::slice(content, 0, pyext::len(content) - 1).to_string(), *styles);
    spans.pop();
    span::push_text(spans, &content, styles);
    span::push_text(spans, &last.text, styles.with(Styles::SUBSCRIPT));
}
