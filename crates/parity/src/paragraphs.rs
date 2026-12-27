use std::collections::BTreeSet;

use native::block::Block;
use native::geom::BBox;
use native::marginals::footnotes;
use native::model::{Id, Kind, Lines};
use native::page::Page;
use native::paragraphs::{self, Around};
use native::source::Source;
use native::titles::{self, Body, Styles};
use native::{lists, merging, references};
use serde_json::{Value, json};

use crate::marginals::DOCUMENT;
use crate::titles::{Places, Prepared, early, late, places_of};

fn describe(lines: &Lines, b: &Block) -> Value {
    let place = &b.place;
    let breaks = &place.breaks;
    let fonts: Vec<(&str, i32)> = b.fonts.iter().map(|f| (&*f.name, f.flags)).collect();
    let sources: Vec<i64> = b.lines.iter().map(|id| lines[*id].source).collect();
    json!([
        b.kind.name(),
        b.bbox,
        b.angle,
        b.content,
        sources,
        b.local_lines,
        b.local_inks,
        b.has_ink,
        b.heights,
        fonts,
        place.lane,
        place.is_span,
        [breaks.is_hard, breaks.is_protected, breaks.is_explicit, breaks.by_rule, breaks.by_shape],
        place.rows,
        place.row,
        place.group,
        place.hanging,
        place.starts_bold,
        b.math,
        b.in_formula,
        b.has_pieces,
        b.obstacles,
    ])
}

/// The blocks after each step that changes them.
struct Steps(Vec<Value>, Value);

impl Steps {
    fn note(&mut self, lines: &Lines, blocks: &[Block]) {
        let now = json!(blocks.iter().map(|b| describe(lines, b)).collect::<Vec<_>>());
        self.0.push(if now == self.1 { Value::Null } else { now.clone() });
        self.1 = now;
    }
}

fn blocks_of(page: &mut Page, ids: &[Id], equations: &[Block], index: usize) -> Value {
    let (size, images) = (page.size, page.images());
    let lines = &mut page.lines;
    let ids = merging::join_metrics(lines, ids, size);
    let ids = merging::join_title_rows(lines, &ids, size);
    let ids = merging::join_plain(lines, &ids, size, &page.tables);
    references::group(lines, &ids, &page.references, &mut page.footnotes);
    if index == 0 {
        references::group_affiliations(lines, &ids, size);
    }
    let lines = &page.lines;
    let grouped: Vec<Value> = lines
        .view(&ids)
        .into_iter()
        .filter(|l| l.paragraph.is_some())
        .map(|l| json!([l.source, l.kind.map(Kind::name), l.paragraph, l.reference_start]))
        .collect();
    let equations: Vec<BBox> = equations.iter().map(Block::core).collect();
    let around = Around {
        size,
        tables: &page.tables,
        rules: &page.rules,
        equations: &equations,
        visuals: &images,
        notes: &page.footnotes,
        index: Some(index),
    };
    let mut steps = Steps(Vec::new(), Value::Null);
    let blocks = paragraphs::build(lines, &ids, &around);
    steps.note(lines, &blocks);
    let blocks = references::join_members(lines, blocks, size);
    steps.note(lines, &blocks);
    let blocks = paragraphs::join_titles(lines, blocks);
    steps.note(lines, &blocks);
    let blocks = if index == 0 { paragraphs::join_front_columns(blocks, size) } else { blocks };
    steps.note(lines, &blocks);
    let blocks = paragraphs::join_captions(lines, blocks, &images, &page.tables);
    steps.note(lines, &blocks);
    let blocks = paragraphs::join_headers(blocks);
    steps.note(lines, &blocks);
    let blocks = paragraphs::restore_around_captions(lines, blocks, &images, size);
    steps.note(lines, &blocks);
    let blocks = paragraphs::join_repeated_titles(blocks, size);
    steps.note(lines, &blocks);
    let blocks = paragraphs::split_notes(lines, blocks, &images);
    steps.note(lines, &blocks);
    let mut blocks = lists::split(lines, blocks, &page.bullets);
    steps.note(lines, &blocks);
    for (i, block) in blocks.iter_mut().enumerate() {
        block.code_marker = Some(i as i64);
    }
    let order: Vec<_> = references::order_body_above(lines, blocks, page).iter().map(|b| b.code_marker).collect();
    json!({"groups": grouped, "notes": page.footnotes, "blocks": steps.0, "order": order})
}

fn read(sources: &[Source], places: &[Places], is_bare: bool) -> Vec<Value> {
    let (mut pages, mut rest) = (Vec::new(), Vec::new());
    for (source, places) in sources.iter().zip(places) {
        let (mut prepared, _) = early(source, places, false);
        let page = &mut prepared.page;
        page.bullets = source.paths.iter().filter(|path| lists::may_be_bullet(path)).map(|path| path.bbox).collect();
        if is_bare {
            let region = |id: &Id| (page.lines[*id].bbox, BTreeSet::from([page.lines[*id].source]));
            let regions: Vec<_> = page.ids.iter().step_by(4).map(region).collect();
            references::group_formula_prose(&mut page.lines, &page.ids, &regions);
        }
        footnotes::classify_page(page);
        pages.push(prepared.page);
        rest.push((prepared.only, prepared.conditions, prepared.ink));
    }
    paragraphs::note_compounds(&mut pages);
    DOCUMENT.iter().for_each(|step| step(&mut pages));
    let (usual, whole) = (Body::of(&pages, false), Body::of(&pages, true));
    let styles = Styles::of(&pages, usual.as_ref());
    titles::classify_structural(&mut pages, whole.as_ref(), usual.as_ref(), styles.as_ref());
    titles::classify_recurrent(&mut pages);
    references::mark(&mut pages);
    for (i, page) in pages.iter_mut().enumerate() {
        if page.references.are_numbered {
            references::group(&mut page.lines, &page.ids, &page.references, &mut page.footnotes);
        }
        titles::classify_compact(page, i);
    }
    let mut output = Vec::new();
    for (i, (page, (only, conditions, ink))) in pages.into_iter().zip(rest).enumerate() {
        let found = &page.references;
        let known = json!([found.regions, found.are_numbered, found.are_bracketed]);
        let tails: Vec<Value> = page
            .lines()
            .into_iter()
            .filter(|l| !l.hyphen_tails.is_empty())
            .map(|l| json!([l.source, l.hyphen_tails]))
            .collect();
        let mut prepared = Prepared { page, only, conditions, ink };
        let (_, ids, equations) = late(&mut prepared, i, usual.as_ref(), whole.as_ref(), styles.as_ref());
        let mut value = blocks_of(&mut prepared.page, &ids, &equations, i);
        value["references"] = known;
        value["tails"] = json!(tails);
        output.push(value);
    }
    output
}

pub fn lines(path: &str) -> Vec<Value> {
    let mut sources = match crate::tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let places: Vec<Places> = sources.iter_mut().map(places_of).collect();
    let nothing = vec![(Vec::new(), Vec::new()); sources.len()];
    let mut output = Vec::new();
    for (mode, places) in [("real", places), ("bare", nothing)] {
        for (i, mut value) in read(&sources, &places, mode == "bare").into_iter().enumerate() {
            value["file"] = json!(path);
            value["mode"] = json!(mode);
            value["page"] = json!(i);
            output.push(value);
        }
    }
    output
}
