use std::collections::{BTreeMap, HashMap};

use native::block::Block;
use native::formulas;
use native::geom::{self, BBox};
use native::graphics::strong;
use native::model::{Id, Kind, Line, Lines};
use native::page::Page;
use native::source::Source;
use native::tables::detect;
use native::titles::{self, Body, Setting, Styles};
use native::{lines as native_lines, merging, prepare};
use serde_json::{Value, json};

fn state(l: &Line) -> Value {
    json!([
        l.source,
        l.text,
        l.kind.map(Kind::name),
        l.title_band,
        l.is_structural_title,
        l.is_section_title,
        l.cannot_be_title,
        l.paragraph,
        l.ends_paragraph,
        l.is_scale_repaired
    ])
}

/// What each step changes.
struct Steps {
    known: Vec<Value>,
    steps: Vec<Value>,
}

impl Steps {
    fn new<'a>(lines: impl IntoIterator<Item = &'a Line>) -> Self {
        let mut steps = Self { known: Vec::new(), steps: Vec::new() };
        steps.note(lines);
        steps
    }

    fn note<'a>(&mut self, lines: impl IntoIterator<Item = &'a Line>) {
        let now: Vec<Value> = lines.into_iter().map(state).collect();
        self.steps.push(if now.len() == self.known.len() {
            let pairs = self.known.iter().zip(&now).enumerate();
            pairs.filter(|(_, (a, b))| a != b).map(|(i, (_, b))| json!([i, b])).collect()
        } else {
            json!(now)
        });
        self.known = now;
    }
}

/// A page with what the search for formulas needs.
pub struct Prepared {
    pub page: Page,
    pub only: Vec<Id>,
    pub conditions: BTreeMap<i64, formulas::Condition>,
    pub ink: BTreeMap<i64, formulas::CropInk>,
}

pub type Places = (Vec<BBox>, Vec<BBox>);

pub fn early(source: &Source, (visuals, tables): &Places, is_repaired: bool) -> (Prepared, Value) {
    let size = source.size;
    let boxes: Vec<BBox> = visuals.iter().chain(tables).copied().collect();
    let mut lines = source.lines.clone();
    for id in &source.ids {
        lines[*id].is_scale_repaired |= is_repaired;
    }
    let is_free = |id: &&Id| {
        let b = &source.lines[**id].bbox;
        let (x, y) = (geom::center_x(b), geom::center_y(b));
        !boxes.iter().any(|t| (t[0]..=t[2]).contains(&x) && (t[1]..=t[3]).contains(&y))
    };
    let ids: Vec<Id> = source.ids.iter().filter(is_free).copied().collect();
    let table_lines: Vec<Line> = lines
        .view(&source.ids)
        .into_iter()
        .filter(|l| tables.iter().any(|t| geom::share_in(&l.bbox, t) >= 0.9))
        .cloned()
        .collect();
    prepare::mark_captions(&mut lines, &ids);
    let mut steps = Steps::new(lines.view(&ids));
    titles::classify_bilingual(&mut lines, &ids);
    steps.note(lines.view(&ids));
    titles::classify_appendix(&mut lines, &ids, size);
    steps.note(lines.view(&ids));
    titles::protect_quotes(&mut lines, &ids);
    steps.note(lines.view(&ids));
    titles::classify_resets(&mut lines, &ids, size, visuals, tables, source.index, &source.ids);
    steps.note(lines.view(&ids));
    titles::restore_bands(&mut lines, &ids, size, &boxes, source.index);
    steps.note(lines.view(&ids));
    titles::protect_parallel_fields(&mut lines, &ids, tables);
    steps.note(lines.view(&ids));
    let mut letters = lines.clone();
    titles::classify_numbered(&mut letters, &ids, size, &boxes, true, false);
    let lettered: Vec<Value> = letters.view(&ids).into_iter().filter(|l| l.kind.is_some()).map(state).collect();
    let ids = merging::join_all(&mut lines, &ids, size, tables);
    let ids = native_lines::attach_interior_scripts(&mut lines, ids, size);
    let (only, ids): (Vec<Id>, Vec<Id>) = ids.iter().copied().partition(|id| lines[*id].only_formula);
    let all: Vec<Id> = ids.iter().chain(&only).copied().collect();
    let (conditions, ink) = (formulas::conditions(&lines.view(&all)), formulas::crop_ink(&lines.view(&all)));
    prepare::release_chars(&mut lines, &ids, size);
    prepare::release_chars(&mut lines, &only, size);
    let block = |kind: Kind| move |b: &BBox| Block::new(kind, *b, 0, String::new());
    let page = Page {
        size,
        lines,
        tables: tables.clone(),
        rules: source.rules.clone(),
        blocks: visuals.iter().map(block(Kind::Image)).chain(tables.iter().map(block(Kind::Table))).collect(),
        table_lines: if ids.len() <= 6 { table_lines } else { Vec::new() },
        keeps_roles: is_repaired,
        ids,
        ..Page::default()
    };
    (Prepared { page, only, conditions, ink }, json!({"early": steps.steps, "letters": lettered}))
}

fn body(body: Option<&Body>) -> Value {
    json!(body.map(|b| {
        let mut fonts: Vec<(&str, i32)> = b.fonts.iter().map(|f| (&*f.name, f.flags)).collect();
        fonts.sort();
        json!([b.height, b.weight, fonts, b.has_repairs])
    }))
}

fn split(lines: &Lines, ids: &[Id]) -> (Vec<Id>, Vec<Id>) {
    ids.iter().copied().partition(|id| lines[*id].kind.is_some())
}

pub fn late(
    prepared: &mut Prepared,
    index: usize,
    usual: Option<&Body>,
    whole: Option<&Body>,
    styles: Option<&Styles>,
) -> (Value, Vec<Id>, Vec<Block>) {
    let page = &mut prepared.page;
    let (size, images, containers) = (page.size, page.images(), page.containers());
    let lines = &mut page.lines;
    let (mut known, ids) = split(lines, &page.ids);
    let prose = titles::caption_tails(lines, &ids, &containers);
    let ids: Vec<Id> = ids.iter().chain(&prepared.only).copied().collect();
    let scales: HashMap<i64, bool> = ids.iter().map(|id| (lines[*id].source, lines[*id].is_scale_repaired)).collect();
    if page.has_font_scale {
        ids.iter().for_each(|id| lines[*id].is_scale_repaired = true);
    }
    let ids = merging::restore_rows(lines, &ids, size, &page.tables);
    let ids = merging::join_rows(lines, &ids, size, &page.tables);
    let found = formulas::Page {
        size,
        tables: &page.tables,
        visuals: &images,
        rules: &page.rules,
        crop_ink: &prepared.ink,
        conditions: &prepared.conditions,
        last_rows: &[],
    };
    let (equations, ids) = formulas::build(lines, &ids, &found);
    if page.has_font_scale {
        for id in &ids {
            let line = &mut lines[*id];
            line.is_scale_repaired = scales.get(&line.source).copied().unwrap_or(line.is_scale_repaired);
        }
    }
    let (more, mut ids) = split(lines, &ids);
    known.extend(more);
    let mut steps = Steps::new(lines.view(&ids));
    titles::classify_explicit(lines, &ids, size, &containers, usual);
    steps.note(lines.view(&ids));
    titles::classify_resets_in_text(lines, &ids, size, &containers, usual);
    steps.note(lines.view(&ids));
    titles::classify_body_height(lines, &ids, size, &containers, usual);
    steps.note(lines.view(&ids));
    let setting = Setting {
        containers: &containers,
        captioned: &images,
        prose: &prose,
        body: usual,
        styles,
        ..Setting::new(size, index)
    };
    titles::classify(lines, &ids, &setting);
    steps.note(lines.view(&ids));
    titles::protect_sentences(lines, &ids);
    steps.note(lines.view(&ids));
    let candidates = lines.view(&ids).iter().filter(|l| l.is(Kind::ParagraphTitle)).map(|l| l.source).collect();
    titles::promote_document_title(lines, &ids, size, index, &containers, whole.or(usual), &candidates);
    steps.note(lines.view(&ids));
    known.append(&mut ids);
    let ids = known;
    steps.note(lines.view(&ids));
    merging::demote_run_ins(lines, &ids, size);
    steps.note(lines.view(&ids));
    titles::demote_repeated_items(lines, &ids, usual);
    steps.note(lines.view(&ids));
    titles::classify_panels(lines, &ids, &images, size[0]);
    steps.note(lines.view(&ids));
    titles::classify_numbered(lines, &ids, size, &containers, false, page.keeps_roles);
    steps.note(lines.view(&ids));
    titles::restore_hanging(lines, &ids);
    steps.note(lines.view(&ids));
    let ids = titles::restore_wrapped(lines, &ids, size);
    steps.note(lines.view(&ids));
    titles::restore_beside_images(lines, &ids, &images);
    steps.note(lines.view(&ids));
    titles::classify_short_cjk(lines, &ids);
    steps.note(lines.view(&ids));
    (json!({"prose": prose, "late": steps.steps}), ids, equations)
}

fn merge(mut value: Value, other: Value) -> Value {
    if let (Some(value), Value::Object(other)) = (value.as_object_mut(), other) {
        value.extend(other);
    }
    value
}

fn read(path: &str, mode: &str, sources: &[Source], places: &[Places]) -> Vec<Value> {
    let (all, output): (Vec<Prepared>, Vec<Value>) =
        sources.iter().zip(places).map(|(source, places)| early(source, places, mode == "repaired")).unzip();
    let mut pages: Vec<Page> = Vec::new();
    let mut rest = Vec::new();
    for prepared in all {
        pages.push(prepared.page);
        rest.push((prepared.only, prepared.conditions, prepared.ink));
    }
    let (usual, whole) = (Body::of(&pages, false), Body::of(&pages, true));
    let styles = Styles::of(&pages, usual.as_ref());
    fn all_lines(pages: &[Page]) -> impl Iterator<Item = &Line> {
        pages.iter().flat_map(Page::lines)
    }
    let mut steps = Steps::new(all_lines(&pages));
    titles::classify_structural(&mut pages, whole.as_ref(), usual.as_ref(), styles.as_ref());
    steps.note(all_lines(&pages));
    titles::classify_recurrent(&mut pages);
    steps.note(all_lines(&pages));
    for (i, page) in pages.iter_mut().enumerate() {
        titles::classify_compact(page, i);
    }
    steps.note(all_lines(&pages));
    let looks: Vec<Value> = styles
        .iter()
        .flat_map(|s| &s.0)
        .map(|s| {
            let side = if s.is_centered { "center" } else { "left" };
            json!([s.family, s.flags, s.ratio, s.weight, side, s.offset, s.count, s.pages])
        })
        .collect();
    let mut result = vec![json!({
        "file": path, "mode": mode, "body": body(usual.as_ref()), "canonical": body(whole.as_ref()), "looks": looks,
        "document": steps.steps[1..],
    })];
    for (i, (page, (only, conditions, ink))) in pages.into_iter().zip(rest).enumerate() {
        let mut prepared = Prepared { page, only, conditions, ink };
        let (late, ..) = late(&mut prepared, i, usual.as_ref(), whole.as_ref(), styles.as_ref());
        result.push(merge(merge(json!({"file": path, "mode": mode, "page": i}), output[i].clone()), late));
    }
    result
}

/// Where a page has figures and tables.
pub fn places_of(source: &mut Source) -> Places {
    let strong = strong::boxes(source);
    let tables = detect::detect(source, &strong, &strong).iter().map(|t| t.core.unwrap_or(t.bbox)).collect();
    (source.images.iter().chain(&strong).copied().collect(), tables)
}

pub fn lines(path: &str) -> Vec<Value> {
    let mut sources = match crate::tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let places: Vec<Places> = sources.iter_mut().map(places_of).collect();
    let nothing = vec![(Vec::new(), Vec::new()); sources.len()];
    let mut output = read(path, "real", &sources, &places);
    output.extend(read(path, "bare", &sources, &nothing));
    output.extend(read(path, "repaired", &sources, &places));
    output
}
