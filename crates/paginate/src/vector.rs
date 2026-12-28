//! Divides what a page draws among several pages, without drawing it: the
//! second half of DocVortex's `document/_vector_pdf.py`. Text goes to one of
//! the pages; drawings and pictures to all that show a part of them.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write;
use std::ops::Range;
use std::rc::Rc;

use pdfdoc::Document;
use pdfdoc::geom::{Matrix, multiply};
use pdfobj::build::{Builder, Copier, dict, name, numbers as array};
use pdfobj::{Dict, File, Object, Page, Stream};

use crate::content::{
    Content, Forms, IDENTITY, MOST_OPERATIONS, Node, Operation, Scope, form_box, is_show, layers, named, normalized,
    resolved, rotation,
};
use crate::image::deflate;
use crate::plan::Options;
use crate::stop::{Step, Stop, limit, unsupported};
use crate::streams::{dict_of, is_name, numbers};

const MOST_BYTES: usize = 256 << 20;
const MOST_SAVED: usize = 256;
/// Changes of the state that only matter for what is drawn after them.
const STATE: [&[u8]; 25] = [
    b"Tf", b"TL", b"Tc", b"Tw", b"Tz", b"Tr", b"Ts", b"rg", b"RG", b"g", b"G", b"k", b"K", b"sc", b"SC", b"scn",
    b"SCN", b"cs", b"CS", b"gs", b"w", b"J", b"j", b"M", b"d",
];
/// What a graphics state may set.
const SETTINGS: [&str; 18] = [
    "Type", "ca", "CA", "BM", "AIS", "SA", "OP", "op", "OPM", "RI", "LW", "ML", "LJ", "LC", "BG2", "UCR2", "SM",
    "SMask",
];

/// The new pages that show something, which may be before the first one.
type Pages = Range<i64>;

/// A part of a text object. Those without pages only move to where text is
/// shown.
type TextPart<'a> = (Option<Pages>, Cow<'a, [u8]>);

enum Segment<'a> {
    Part(Pages, Cow<'a, [u8]>),
    Text(Vec<TextPart<'a>>),
    /// Saves the state. Pages that need nothing of what follows go on after
    /// the segment `after`.
    Scope {
        pages: Pages,
        after: usize,
        token: &'a [u8],
    },
}

/// A form in another one that is now drawn by the page itself.
struct Lifted {
    name: String,
    form: Node,
    /// The resources that it takes from around it.
    around: Option<Scope>,
}

/// The matrix that turns a page upright with its corner at 0, and its size.
fn geometry(file: &File, page: &Dict) -> Step<(Matrix, [f64; 2])> {
    let media: [f64; 4] = numbers(&resolved(file, page, "MediaBox")?)?;
    let crop = if page.has("CropBox") { numbers(&resolved(file, page, "CropBox")?)? } else { media };
    if !media.iter().chain(&crop).all(|v| v.is_finite()) {
        return unsupported("page_geometry");
    }
    let (media, crop) = (normalized(media), normalized(crop));
    let (x0, y0) = (media[0].max(crop[0]), media[1].max(crop[1]));
    let (x1, y1) = (media[2].min(crop[2]), media[3].min(crop[3]));
    let (w, h) = (x1 - x0, y1 - y0);
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return unsupported("page_geometry");
    }
    match rotation(file, page)? {
        0 => Ok(([1.0, 0.0, 0.0, 1.0, -x0, -y0], [w, h])),
        90 => Ok(([0.0, -1.0, 1.0, 0.0, -y0, x1], [h, w])),
        180 => Ok(([-1.0, 0.0, 0.0, -1.0, x1, y1], [w, h])),
        270 => Ok(([0.0, 1.0, -1.0, 0.0, y1, -x0], [h, w])),
        _ => unsupported("page_geometry"),
    }
}

fn corners([x0, y0, x1, y1]: [f64; 4]) -> [f64; 8] {
    [x0, y0, x1, y0, x1, y1, x0, y1]
}

/// The lowest and the highest of some points on the page.
fn span(matrix: &Matrix, points: &[f64]) -> (f64, f64) {
    let heights = points.as_chunks::<2>().0.iter().map(|p| p[0] * matrix[1] + p[1] * matrix[3] + matrix[5]);
    heights.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), y| (low.min(y), high.max(y)))
}

#[derive(Clone)]
struct State {
    matrix: Matrix,
    size: f64,
    leading: f64,
    rise: f64,
    width: f64,
    miter: f64,
}

impl State {
    fn new(matrix: Matrix) -> Self {
        Self { matrix, size: 0.0, leading: 0.0, rise: 0.0, width: 1.0, miter: 10.0 }
    }

    fn update(&mut self, file: &File, op: &Operation, resources: &Dict) -> Step<()> {
        let number = |at: usize| op.operands.get(at).and_then(Object::number).ok_or(Stop::Broken);
        match &op.operator[..] {
            b"Tf" => self.size = number(1)?,
            b"TL" => self.leading = number(0)?,
            b"Ts" => self.rise = number(0)?,
            b"Tr" if number(0)? >= 4.0 => return unsupported("text_clipping"),
            b"w" => self.width = number(0)?,
            b"M" => self.miter = number(0)?,
            b"gs" => {
                let state = named(file, &dict_of(file, resources, "ExtGState"), op.operands.first())?;
                let state = state.dict()?;
                let set = |key: &str, now: f64| match file.get(state, key) {
                    Some(value) => value.number().ok_or(Stop::Broken),
                    None => Ok(now),
                };
                self.width = set("LW", self.width)?;
                self.miter = set("ML", self.miter)?;
                if state.0.iter().any(|(key, _)| !SETTINGS.iter().any(|known| known.as_bytes() == key)) {
                    return unsupported("complex_graphics_state");
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// How far a line reaches from its middle, in heights of the page.
    fn margin(&self) -> f64 {
        self.matrix[1].hypot(self.matrix[3])
    }
}

/// Where the forms of a page are, and everything else on it.
struct Survey {
    /// Top, bottom, left and right.
    forms: Vec<[f64; 4]>,
    low: f64,
    high: f64,
}

impl Survey {
    fn add(&mut self, (low, high): (f64, f64)) {
        self.low = self.low.min(low);
        self.high = self.high.max(high);
    }
}

/// The path that is being made.
struct Path {
    at: Range<usize>,
    span: (f64, f64),
    is_clip: bool,
}

struct Splitter<'a> {
    file: &'a File,
    content: &'a Content,
    scope: Scope,
    height: f64,
    cuts: &'a [f64],
    forms: Forms<'a>,
    segments: Vec<Segment<'a>>,
    /// The parts of the text object that is being read.
    text: Option<Vec<TextPart<'a>>>,
    path: Option<Path>,
    state: State,
    saved: Vec<(State, usize, Pages)>,
    /// The matrices of the text and of its line.
    line: Matrix,
    lifted: Vec<Lifted>,
    names: HashMap<(Option<u32>, Option<u32>), String>,
    next_name: usize,
    survey: Option<Survey>,
}

/// How a form in others is reached: by its matrix, and written out.
struct Way {
    matrix: Matrix,
    text: String,
    depth: usize,
}

fn write_matrix(out: &mut String, matrix: &Matrix) {
    for v in matrix {
        let _ = write!(out, "{v:.10} ");
    }
    out.push_str("cm\n");
}

impl<'a> Splitter<'a> {
    fn new(file: &'a File, page: &Dict, content: &'a Content, matrix: Matrix, height: f64, cuts: &'a [f64]) -> Self {
        Self {
            file,
            content,
            scope: Scope { owner: 0, resources: Rc::new(dict_of(file, page, "Resources")) },
            height,
            cuts,
            forms: Forms::new(file, MOST_OPERATIONS - content.operations.len()),
            segments: Vec::new(),
            text: None,
            path: None,
            state: State::new(matrix),
            saved: Vec::new(),
            line: IDENTITY,
            lifted: Vec::new(),
            names: HashMap::new(),
            next_name: 0,
            survey: None,
        }
    }

    fn all(&self) -> Pages {
        0..self.cuts.len() as i64 - 1
    }

    /// How many cuts are above a place.
    fn above(&self, y: f64) -> i64 {
        self.cuts.partition_point(|cut| *cut < y) as i64
    }

    /// The same with those at the place.
    fn up_to(&self, y: f64) -> i64 {
        self.cuts.partition_point(|cut| *cut <= y) as i64
    }

    fn extent(&self, (low, high): (f64, f64)) -> Pages {
        (self.above(self.height - high) - 1).max(0)..self.up_to(self.height - low).min(self.all().end)
    }

    fn add(&mut self, raw: impl Into<Cow<'a, [u8]>>, pages: Pages) {
        match &mut self.text {
            Some(parts) => parts.push((Some(pages), raw.into())),
            None => self.segments.push(Segment::Part(pages, raw.into())),
        }
    }

    /// Notes that the current scope draws on some pages.
    fn painted(&mut self, pages: &Pages) {
        if let Some((_, _, all)) = self.saved.last_mut() {
            *all = all.start.min(pages.start)..all.end.max(pages.end);
        }
    }

    fn form(&mut self, form: &Node, raw: Option<&'a [u8]>, around: &Scope, way: &Way) -> Step<()> {
        let file = self.file;
        let dict = form.dict()?;
        let own = if dict.has("Matrix") { numbers(&resolved(file, dict, "Matrix")?)? } else { IDENTITY };
        let matrix = multiply(&own, &way.matrix);
        let bbox = form_box(file, dict)?;
        let points = corners(bbox);
        let (low, high) = span(&matrix, &points);
        let (top, bottom) = (self.height - high, self.height - low);
        if bottom <= 0.0 || top >= self.height {
            return Ok(());
        }
        let last = self.all().end;
        let slack = ((bottom - top) * 0.01).clamp(0.0, 0.05);
        let start = (self.up_to(top.max(0.0) + slack) - 1).max(0);
        let mut end = self.above(self.height.min(bottom) - slack).min(last);
        if end <= start {
            end = (start + 1).min(last);
        }
        if self.survey.is_some() || end - start > 1 {
            if way.depth < 8
                && let Some(children) = self.forms.unwrapped(form)?
            {
                let own_scope =
                    Scope { owner: form.id.unwrap_or_default(), resources: Rc::new(dict_of(file, dict, "Resources")) };
                let [x0, y0, x1, y1] = bbox;
                let mut start = way.text.clone();
                write_matrix(&mut start, &own);
                let _ = writeln!(start, "{x0:.10} {y0:.10} {:.10} {:.10} re W n", x1 - x0, y1 - y0);
                for (child, place) in children.iter() {
                    self.forms.spend()?;
                    let mut text = start.clone();
                    write_matrix(&mut text, place);
                    let way = Way { matrix: multiply(place, &matrix), text, depth: way.depth + 1 };
                    self.form(child, None, &own_scope, &way)?;
                }
                return Ok(());
            }
            if let Some(survey) = &mut self.survey {
                let (left, right) = span(&[0.0, matrix[0], 0.0, matrix[2], 0.0, matrix[4]], &points);
                survey.forms.push([top, bottom, left, right]);
                return Ok(());
            }
            if self.forms.has_text(form, around)? {
                return unsupported("text_in_form");
            }
        }
        let pages = start..end;
        self.painted(&pages);
        match raw {
            Some(raw) => self.add(raw, pages),
            None => {
                let name = self.lift(form, around);
                self.add(format!("q\n{}/{name} Do Q\n", way.text).into_bytes(), pages);
            }
        }
        Ok(())
    }

    /// The name by which the page can draw a form of another one.
    fn lift(&mut self, form: &Node, around: &Scope) -> String {
        let has_own = form.object.dict().is_some_and(|dict| self.file.get_dict(dict, "Resources").is_some());
        let around = (!has_own).then(|| around.clone());
        let key = (form.id, around.as_ref().map(|scope| scope.owner));
        if let Some(name) = self.names.get(&key) {
            return name.clone();
        }
        let taken = dict_of(self.file, &self.scope.resources, "XObject");
        let name = loop {
            let name = format!("_DVF{}", self.next_name);
            self.next_name += 1;
            if !taken.has(&name) {
                break name;
            }
        };
        self.names.insert(key, name.clone());
        self.lifted.push(Lifted { name: name.clone(), form: form.clone(), around });
        name
    }

    /// Whether the operation is part of making or painting a path.
    fn path(&mut self, op: &'a Operation) -> Step<bool> {
        let operator = &op.operator[..];
        let is_paint = matches!(operator, b"S" | b"s" | b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*");
        let is_step = matches!(operator, b"m" | b"l" | b"c" | b"v" | b"y" | b"h" | b"re");
        let is_clip = matches!(operator, b"W" | b"W*");
        if !(is_paint || is_step || is_clip || operator == b"n") {
            return if self.path.is_some() { unsupported("interleaved_path") } else { Ok(false) };
        }
        let nothing = (f64::INFINITY, f64::NEG_INFINITY);
        let mut path = self.path.take().unwrap_or(Path { at: op.at.start..op.at.start, span: nothing, is_clip: false });
        path.at.end = op.at.end;
        path.is_clip |= is_clip;
        if is_step {
            let points: Option<Vec<f64>> = op.operands.iter().map(Object::number).collect();
            let mut points = points.filter(|points| points.len() % 2 == 0).ok_or(Stop::Broken)?;
            if operator == b"re" {
                let [x, y, w, h] = points.try_into().map_err(|_| Stop::Broken)?;
                points = corners([x, y, x + w, y + h]).to_vec();
            }
            let (low, high) = span(&self.state.matrix, &points);
            path.span = (path.span.0.min(low), path.span.1.max(high));
        }
        if is_step || is_clip {
            self.path = Some(path);
            return Ok(true);
        }
        let is_stroke = !matches!(operator, b"f" | b"F" | b"f*" | b"n");
        let (low, high) = path.span;
        let mut pages = self.all();
        if !path.is_clip && low <= high {
            let State { width, miter, .. } = self.state;
            let more = if is_stroke { width.abs() * miter.max(1.0) * self.state.margin() } else { 0.0 };
            pages = self.extent((low - (2.0 + more), high + (2.0 + more)));
        }
        if operator != b"n" {
            let State { width, miter, .. } = self.state;
            let margin = if is_stroke { (width * miter).abs() * self.state.margin() } else { 0.0 };
            if let Some(survey) = &mut self.survey {
                survey.add((low - margin, high + margin));
            }
            self.painted(&pages);
        }
        self.add(&self.content.data[path.at], pages);
        Ok(true)
    }

    fn visit(&mut self, op: &'a Operation) -> Step<()> {
        if self.path(op)? {
            return Ok(());
        }
        let raw = &self.content.data[op.at.clone()];
        let operands = &op.operands[..];
        let is_text = self.text.is_some();
        let mut is_move = false;
        match &op.operator[..] {
            b"q" | b"Q" if is_text => return unsupported("graphics_scope_inside_BT"),
            b"q" => {
                if self.saved.len() >= MOST_SAVED {
                    return unsupported("graphics_stack_depth");
                }
                let nowhere = self.all().end..0;
                self.saved.push((self.state.clone(), self.segments.len(), nowhere.clone()));
                self.segments.push(Segment::Scope { pages: nowhere, after: 0, token: raw });
                return Ok(());
            }
            b"Q" => {
                let (state, start, drawn) = self.saved.pop().ok_or(Stop::Broken)?;
                self.state = state;
                self.painted(&drawn);
                let end = self.segments.len() + 1;
                if let Some(Segment::Scope { pages, after, .. }) = self.segments.get_mut(start) {
                    *pages = drawn;
                    *after = end;
                }
            }
            b"cm" => self.state.matrix = multiply(&numbers(operands)?, &self.state.matrix),
            b"BT" => {
                if is_text {
                    return unsupported("nested_BT");
                }
                self.line = IDENTITY;
                self.text = Some(Vec::new());
                return Ok(());
            }
            b"ET" => {
                let Some(parts) = self.text.take() else { return unsupported("unmatched_ET") };
                self.segments.push(Segment::Text(parts));
                return Ok(());
            }
            b"Tm" => {
                self.line = numbers(operands)?;
                is_move = true;
            }
            operator @ (b"Td" | b"TD" | b"T*" | b"'" | b"\"") => {
                let by = if matches!(operator, b"Td" | b"TD") {
                    let by: [f64; 2] = numbers(operands)?;
                    if operator == b"TD" {
                        self.state.leading = -by[1];
                    }
                    by
                } else {
                    [0.0, -self.state.leading]
                };
                self.line = multiply(&[1.0, 0.0, 0.0, 1.0, by[0], by[1]], &self.line);
                is_move = matches!(operator, b"Td" | b"T*");
            }
            b"Do" => return self.object(operands, raw),
            b"i" | b"ri" | b"BDC" | b"BMC" | b"EMC" | b"Tj" | b"TJ" => {}
            operator @ (b"sh" | b"BI") => {
                let matrix = self.state.matrix;
                let height = self.height;
                if let Some(survey) = &mut self.survey {
                    let is_shading = operator == b"sh";
                    survey.add(if is_shading { (0.0, height) } else { span(&matrix, &corners([0.0, 0.0, 1.0, 1.0])) });
                }
                self.painted(&self.all());
            }
            operator if STATE.contains(&operator) => {
                let resources = self.scope.resources.clone();
                self.state.update(self.file, op, &resources)?;
            }
            _ => return unsupported("unsupported_operator"),
        }
        if is_show(&op.operator) {
            return self.show(op, raw);
        }
        match &mut self.text {
            Some(parts) if is_move => parts.push((None, raw.into())),
            _ => self.add(raw, self.all()),
        }
        Ok(())
    }

    fn object(&mut self, operands: &[Object], raw: &'a [u8]) -> Step<()> {
        let file = self.file;
        let scope = self.scope.clone();
        let object = named(file, &dict_of(file, &scope.resources, "XObject"), operands.first())?;
        if object.has_kind(file, "Form")? {
            let way = Way { matrix: self.state.matrix, text: String::new(), depth: 0 };
            return self.form(&object, Some(raw), &scope, &way);
        }
        if !object.has_kind(file, "Image")? {
            return unsupported("unknown_xobject");
        }
        let span = span(&self.state.matrix, &corners([0.0, 0.0, 1.0, 1.0]));
        if let Some(survey) = &mut self.survey {
            survey.add(span);
        }
        let pages = self.extent(span);
        self.painted(&pages);
        self.add(raw, pages);
        Ok(())
    }

    fn show(&mut self, op: &'a Operation, raw: &'a [u8]) -> Step<()> {
        if self.text.is_none() {
            return unsupported("text_outside_BT");
        }
        let matrix = multiply(&self.line, &self.state.matrix);
        let State { rise, size, .. } = self.state;
        if let Some(survey) = &mut self.survey {
            if matrix[1] != 0.0 {
                return unsupported("rotated_inline_text");
            }
            let base = matrix[5] + matrix[3] * rise;
            let margin = (size * matrix[3]).abs();
            survey.add((base - margin, base + margin));
        }
        let y = matrix[5] + matrix[3] * (rise + 0.4 * size);
        let page = if y == 0.0 { self.all().end - 1 } else { self.up_to(self.height - y) - 1 };
        let pages = page..page + 1;
        let raw = match &op.operator[..] {
            // Written out, so that all pages move to the next line.
            operator @ (b"'" | b"\"") => {
                if operator == b"\"" {
                    let number = |at: usize| op.operands.get(at).and_then(Object::number).ok_or(Stop::Broken);
                    let spacing = format!("\n{:.12} Tw {:.12} Tc", number(0)?, number(1)?);
                    self.add(spacing.into_bytes(), self.all());
                }
                if let Some(parts) = &mut self.text {
                    parts.push((None, b"\nT*"[..].into()));
                }
                let mut shown = vec![b'\n'];
                pdfobj::serialize(op.operands.last().ok_or(Stop::Broken)?, &mut shown);
                shown.extend(b" Tj");
                Cow::Owned(shown)
            }
            _ => Cow::Borrowed(raw),
        };
        self.painted(&pages);
        self.add(raw, pages);
        Ok(())
    }

    fn run(&mut self) -> Step<()> {
        for op in &self.content.operations {
            self.visit(op)?;
        }
        if self.text.is_some() || !self.saved.is_empty() || self.path.is_some() {
            return unsupported("unbalanced_content");
        }
        Ok(())
    }

    /// What one of the pages draws.
    fn page(&self, index: i64) -> Vec<u8> {
        let mut out = Vec::new();
        let mut put = |raw: &[u8]| {
            out.extend(raw);
            out.push(b'\n');
        };
        let mut at = 0;
        while let Some(segment) = self.segments.get(at) {
            at += 1;
            match segment {
                Segment::Part(pages, raw) if pages.contains(&index) => put(raw),
                Segment::Part(..) => {}
                Segment::Scope { pages, token, .. } if pages.contains(&index) => put(token),
                Segment::Scope { after, .. } => at = *after,
                Segment::Text(parts) => {
                    let is_here = |pages: &Option<Pages>| pages.as_ref().is_none_or(|pages| pages.contains(&index));
                    if parts.iter().any(|(pages, _)| pages.is_some() && is_here(pages)) {
                        put(b"\nBT");
                        parts.iter().filter(|(pages, _)| is_here(pages)).for_each(|(_, raw)| put(raw));
                        put(b"ET");
                    }
                }
            }
        }
        out
    }
}

/// Where pages end that were put on one long page as forms, one below the
/// other. The first or the last may be drawn by the page itself.
pub fn seams(file: &File, page: &Page, content: &Content, options: &Options) -> Step<Option<Vec<f64>>> {
    let page = &page.dict;
    let objects = dict_of(file, &dict_of(file, page, "Resources"), "XObject");
    let mut has_forms = false;
    for (_, object) in &objects.0 {
        has_forms |= is_name(&file.get(Node::new(file, object).dict()?, "Subtype"), "Form");
    }
    if !has_forms {
        return Ok(None);
    }
    let (matrix, [width, height]) = geometry(file, page)?;
    let cuts = [0.0, height];
    let mut splitter = Splitter::new(file, page, content, matrix, height, &cuts);
    splitter.survey = Some(Survey { forms: Vec::new(), low: f64::INFINITY, high: f64::NEG_INFINITY });
    splitter.run()?;
    let Some(Survey { mut forms, low, high }) = splitter.survey else { return Ok(None) };
    forms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let is_page = |height: f64| (0.4..=2.5).contains(&(height / width));
    let is_whole = |[top, bottom, left, right]: &[f64; 4]| {
        width.min(*right) - left.max(0.0) >= width * 0.95 && is_page(bottom - top)
    };
    if forms.is_empty() || forms.len() > options.max_pages || !forms.iter().all(is_whole) {
        return Ok(None);
    }
    if forms.windows(2).any(|pair| (pair[0][1] - pair[1][0]).abs() > 1.0) {
        return Ok(None);
    }
    let mut out = vec![0.0];
    out.extend(forms.windows(2).map(|pair| (pair[0][1] + pair[1][0]) / 2.0));
    let (first, last) = (forms[0][0], forms[forms.len() - 1][1]);
    if low <= high {
        if forms.len() + 1 > options.max_pages {
            return Ok(None);
        }
        let (top, bottom) = ((height - high).max(0.0), height.min(height - low));
        if (last - height).abs() <= 1.0 && is_page(first) && bottom <= first + 1.0 {
            out.insert(1, first);
        } else if first.abs() <= 1.0 && is_page(height - last) && top >= last - 1.0 && bottom <= height + 1.0 {
            out.push(last);
        } else {
            return Ok(None);
        }
    } else if forms.len() < 2 || first.abs() > 1.0 || (last - height).abs() > 1.0 {
        return Ok(None);
    }
    out.push(height);
    Ok(Some(out))
}

/// The parts of a page as pages.
pub struct Slices {
    /// The box of each, and what it draws, compressed.
    pages: Vec<([f64; 4], Vec<u8>)>,
    resources: Object,
    lifted: Vec<Lifted>,
}

/// Divides a page at the places `cuts`, which go from 0 to its height.
pub fn divide(file: &File, page: &Page, cuts: &[f64], content: &Content) -> Step<Slices> {
    let page = &page.dict;
    let (matrix, [width, height]) = geometry(file, page)?;
    let end = cuts.last().copied().unwrap_or_default();
    if (height - end).abs() > (1e-9 * height.abs().max(end.abs())).max(0.01) {
        return unsupported("page_box_mismatch");
    }
    let mut cuts = cuts.to_vec();
    if let Some(end) = cuts.last_mut() {
        *end = height;
    }
    let mut splitter = Splitter::new(file, page, content, matrix, height, &cuts);
    splitter.run()?;
    if !splitter.lifted.is_empty() && layers(file).is_some() && file.pages.len() > 1 {
        return unsupported("oc_wrapped_form");
    }
    // Patterns do not move with the content, so that the page's box has to.
    let has_patterns = !dict_of(file, &splitter.scope.resources, "Pattern").0.is_empty();
    let mut pages = Vec::new();
    let mut total = 0;
    for (index, cut) in cuts.windows(2).enumerate() {
        let (top, bottom) = (cut[0], cut[1]);
        let h = bottom - top;
        let mut place = matrix;
        place[5] = matrix[5] - (height - bottom);
        let (bbox, start) = if has_patterns {
            let (x, y) = (-matrix[4], -matrix[5] + height - bottom);
            let start = format!("q\n{x:.10} {y:.10} {width:.10} {h:.10} re W n\n");
            ([x, y, x + width, -matrix[5] + height - top], start)
        } else {
            let mut start = format!("q\n0 0 {width:.10} {h:.10} re W n\n");
            write_matrix(&mut start, &place);
            ([0.0, 0.0, width, h], start)
        };
        let content = splitter.page(index as i64);
        total += content.len();
        if total > MOST_BYTES {
            return limit("slice_content_byte_budget");
        }
        pages.push((bbox, deflate(&[start.as_bytes(), &content, b"\nQ\n"].concat())));
    }
    let resources = page.raw("Resources").cloned().unwrap_or_else(|| Object::Dict(Dict::default()));
    Ok(Slices { pages, resources, lifted: splitter.lifted })
}

impl Slices {
    /// Adds the pages to a new file. They share what the old page had.
    pub fn write(&self, from: &mut Copier, to: &mut Builder) {
        let file = from.file;
        let resources = if self.lifted.is_empty() {
            match from.copy(&self.resources, to) {
                shared @ Object::Ref(_) => shared,
                own => Object::Ref(to.add(own)),
            }
        } else {
            let mut resources = file.resolve(&self.resources).dict().cloned().unwrap_or_default();
            let objects = Object::Dict(dict_of(file, &resources, "XObject"));
            resources.remove("XObject");
            let resources = from.copy(&Object::Dict(resources), to);
            let objects = from.copy(&objects, to);
            let (Object::Dict(mut resources), Object::Dict(mut objects)) = (resources, objects) else { return };
            for Lifted { name, form, around } in &self.lifted {
                let object = match (around, form.id) {
                    (None, Some(id)) => from.copy(&Object::Ref((id, 0)), to),
                    _ => {
                        let mut object = (*form.object).clone();
                        if let (Object::Stream(Stream { dict, .. }), Some(around)) = (&mut object, around) {
                            dict.set(b"Resources", Object::Dict((*around.resources).clone()));
                        }
                        let object = from.copy(&object, to);
                        Object::Ref(to.add(object))
                    }
                };
                objects.set(name.as_bytes(), object);
            }
            resources.set(b"XObject", Object::Dict(objects));
            Object::Ref(to.add(Object::Dict(resources)))
        };
        for (bbox, content) in &self.pages {
            let entries = dict(vec![("Filter", name("FlateDecode"))]);
            let content = to.add(Object::Stream(Stream { dict: entries, raw: content.clone() }));
            to.add_page(dict(vec![
                ("MediaBox", array(bbox)),
                ("CropBox", array(bbox)),
                ("Rotate", Object::Int(0)),
                ("Resources", resources.clone()),
                ("Contents", Object::Ref(content)),
            ]));
        }
    }
}

struct Glyph {
    text: String,
    origin: [f64; 2],
    /// Its left, top, right and bottom.
    bbox: [f64; 4],
}

fn unread(_: pdfium::Error) -> Stop {
    Stop::Unmeasured("vector_processing_error")
}

/// The characters that can be seen. With `is_stitched`, hyphens at the ends
/// of lines are written as such.
fn glyphs(document: &Document, index: usize, is_stitched: bool) -> Step<Vec<Glyph>> {
    let page = document.pdf.page(index).map_err(unread)?;
    let text = page.text_page().map_err(unread)?;
    if text.count_chars().map_err(unread)? > MOST_OPERATIONS {
        return unsupported("slice_character_budget");
    }
    let found =
        crate::read_text(document, index).map_err(unread)?.ok_or(Stop::Unmeasured("vector_processing_error"))?;
    let shown = found.snapshot.chars.into_iter().filter(|c| !pyext::strip(&c.text).is_empty());
    let glyph = |c: docvortex_core::text_snapshot::Character| {
        let is_hyphen = is_stitched && c.text == "\u{2}" && text.is_hyphen(c.index);
        let origin = c.origin.ok_or(Stop::Unmeasured("vector_processing_error"))?;
        Ok(Glyph { text: if is_hyphen { "-".into() } else { c.text }, origin, bbox: c.bbox })
    };
    shown.map(glyph).collect()
}

type Places = HashMap<String, Vec<[f64; 2]>>;

fn is_same(mut new: Vec<[f64; 2]>, mut old: Vec<[f64; 2]>) -> bool {
    for places in [&mut new, &mut old] {
        let key = |p: &[f64; 2]| (pyext::round_n(p[1], 1), p[0]);
        places.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal));
    }
    new.len() == old.len() && new.iter().zip(&old).all(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) <= 0.15)
}

/// Checks that the new pages have all characters of the old one where they
/// were.
pub fn verify(
    document: &Document,
    index: usize,
    slices: &Slices,
    file: &File,
    cuts: &[f64],
    width: f64,
    is_stitched: bool,
) -> Step<()> {
    let end = cuts.last().copied().unwrap_or_default();
    let mut expected: Vec<Places> = vec![Places::new(); cuts.len() - 1];
    for Glyph { text, origin, bbox: [x0, y0, x1, y1] } in glyphs(document, index, is_stitched)? {
        let y = (y0 + y1) / 2.0;
        if (0.0..=end).contains(&y) {
            let at = (cuts.partition_point(|cut| *cut <= y) - 1).min(expected.len() - 1);
            expected[at].entry(text).or_default().push([origin[0], origin[1] - cuts[at]]);
        } else if y0 < end && y1 > 0.0 && x0 < width && x1 > 0.0 {
            return unsupported("partially_cropped_character");
        }
    }
    let mut out = Builder::new();
    let mut copier = Copier::new(file);
    if let Some(layers) = layers(file) {
        let layers = copier.copy(&layers, &mut out);
        out.set_root("OCProperties", layers);
    }
    slices.write(&mut copier, &mut out);
    let result = Document::open(out.finish().into()).map_err(unread)?;
    if result.page_count() != expected.len() {
        return unsupported("slice_count_mismatch");
    }
    for (at, mut expected) in expected.into_iter().enumerate() {
        let height = cuts[at + 1] - cuts[at];
        let [w, h] = result.page_size(at).map_err(unread)?;
        if (width - w).abs() > 0.02 || (height - h).abs() > 0.02 {
            return unsupported("slice_size_mismatch");
        }
        let mut found = Places::new();
        for Glyph { text, origin, bbox } in glyphs(&result, at, is_stitched)? {
            if !(-2.0..=height + 2.0).contains(&((bbox[1] + bbox[3]) / 2.0)) {
                return unsupported("off_page_character");
            }
            found.entry(text).or_default().push(origin);
        }
        if found.len() != expected.len() || !found.keys().all(|text| expected.contains_key(text)) {
            return unsupported("character_mismatch");
        }
        for (text, places) in found {
            if !is_same(places, expected.remove(&text).unwrap_or_default()) {
                return unsupported("character_geometry_mismatch");
            }
        }
    }
    let page = result.pdf.page(result.page_count() - 1).map_err(unread)?;
    let side = f64::from(page.width().max(page.height()));
    page.render((256.0 / side).min(1.0), true).map_err(unread)?;
    Ok(())
}
