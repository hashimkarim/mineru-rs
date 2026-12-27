use std::collections::BTreeSet;

use native::block::Block;
use native::formulas::{self, vectors};
use native::geom::{self, BBox};
use native::graphics::strong;
use native::model::{Id, Kind, Line, Lines};
use native::source::Source;
use native::tables::detect;
use native::{lines as native_lines, merging, prepare};
use serde_json::{Value, json};

use crate::merge;

fn line(l: &Line) -> Value {
    let mut value = merge::line(l);
    value["only"] = json!(l.only_formula);
    value["ends"] = json!(l.ends_paragraph);
    value["cjk"] = json!(l.cjk.as_ref().map(|c| json!([c.font.0, c.font.1, c.font.2, c.height])));
    let font = |f: &Option<native::model::Signature>| f.as_ref().map(|f| json!([f.name, f.flags]));
    value["edges"] = json!([font(&l.edge_fonts.0), font(&l.edge_fonts.1)]);
    value["leads"] = json!([l.leads_run_in, l.may_lead_two_lines, l.starts_lowercase, l.starts_footnote]);
    value["paint"] = json!(l.paint_samples);
    let parts = l.wrapped_title.as_ref().map(|p| [merge::line(&p.0), merge::line(&p.1)]);
    value["wrapped"] = json!(parts);
    value
}

fn all(lines: &Lines, ids: &[Id]) -> Vec<Value> {
    lines.view(ids).into_iter().map(line).collect()
}

fn block(b: &Block) -> Value {
    json!({"type": b.kind.name(), "bbox": b.bbox, "angle": b.angle, "content": b.content, "tight": b.tight,
           "hosts": b.prose_sources, "edge": b.decoration.is_some()})
}

fn blocks(blocks: &[Block]) -> Vec<Value> {
    blocks.iter().map(block).collect()
}

/// The steps of the pipeline that concern formulas, with the lines outside
/// the given boxes.
fn page(source: &Source, visuals: &[BBox], tables: &[BBox]) -> Value {
    let (size, rules) = (source.size, &source.rules[..]);
    let barriers: Vec<BBox> = tables.iter().chain(visuals).copied().collect();
    let is_free = |id: &&Id| {
        let b = &source.lines[**id].bbox;
        let (x, y) = (geom::center_x(b), geom::center_y(b));
        !barriers.iter().any(|t| (t[0]..=t[2]).contains(&x) && (t[1]..=t[3]).contains(&y))
    };
    let ids: Vec<Id> = source.ids.iter().filter(is_free).copied().collect();
    let mut lines = source.lines.clone();
    let lines = &mut lines;
    let (drawn, numbers) = vectors::find(source, &barriers, &BTreeSet::new());
    let mut page = json!({"drawn": blocks(&drawn), "numbers": numbers});
    formulas::restore_number_spacing(lines, &ids);
    let (derivations, ids) = formulas::derivation_rows(lines, &ids, rules, &barriers, size);
    page["derivations"] = json!(blocks(&derivations));
    let ends = prepare::last_rows(&lines.view(&ids), &barriers, size, rules);
    let mut ends_lines = Lines::new(ends.iter().map(|(_, l)| l.clone()).collect());
    let ends_ids: Vec<Id> = ends_lines.ids().collect();
    prepare::release_chars(&mut ends_lines, &ends_ids, size);
    let last: Vec<_> =
        ends.iter().zip(&ends_ids).map(|((sources, _), id)| (sources.clone(), ends_lines[*id].clone())).collect();
    page["ends"] = json!(last.iter().map(|(s, l)| json!([s, line(l)])).collect::<Vec<_>>());
    let ids = formulas::restore_fractions(lines, &ids, rules, size);
    prepare::mark_captions(lines, &ids);
    page["fractions"] = json!(all(lines, &ids));
    let ids = merging::join_all(lines, &ids, size, tables);
    let ids = native_lines::attach_interior_scripts(lines, ids, size);
    let (only, ids): (Vec<Id>, Vec<Id>) = ids.iter().copied().partition(|id| lines[*id].only_formula);
    let ids: Vec<Id> = ids.into_iter().chain(only).collect();
    let conditions = formulas::conditions(&lines.view(&ids));
    let ink = formulas::crop_ink(&lines.view(&ids));
    prepare::release_chars(lines, &ids, size);
    page["released"] = json!(all(lines, &ids));
    let ids = merging::restore_rows(lines, &ids, size, tables);
    let ids = merging::join_rows(lines, &ids, size, tables);
    let found =
        formulas::Page { size, tables, visuals, rules, crop_ink: &ink, conditions: &conditions, last_rows: &last };
    let (mut equations, ids) = formulas::build(lines, &ids, &found);
    page["equations"] = json!(blocks(&equations));
    page["rest"] = json!(all(lines, &ids));
    let inks = vectors::unmapped_ink(&source.chars);
    formulas::attach_ink(&mut equations, &inks);
    let ids = formulas::restore_sentences(lines, &ids, rules, size);
    let ids = formulas::restore_calculations(lines, &ids, size, &inks, &mut equations, &barriers);
    page["inks"] = json!(inks);
    page["left"] = json!(all(lines, &ids));
    let count = equations.len();
    equations.extend(visuals.iter().map(|b| Block::image(*b, String::new())));
    for id in &ids {
        let line = &lines[*id];
        let mut block = Block::new(Kind::Text, line.bbox, line.angle, line.text.clone());
        block.lines = vec![*id];
        equations.push(block);
    }
    let is_formula: Vec<bool> = (0..equations.len()).map(|i| i < count).collect();
    let mut all = formulas::reconcile(equations, &is_formula, lines, size, rules, &inks);
    page["peers"] = json!(blocks(&all));
    formulas::absorb_nested(&mut all);
    page["absorbed"] = json!(blocks(&all));
    all.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    page["ordered"] = json!(blocks(&formulas::order_numbers(all)));
    page
}

pub fn lines(path: &str) -> Vec<Value> {
    let sources = match crate::tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let both = |mut source: Source| {
        let strong = strong::boxes(&mut source);
        let tables: Vec<BBox> =
            detect::detect(&source, &strong, &strong).iter().map(|t| t.core.unwrap_or(t.bbox)).collect();
        let visuals: Vec<BBox> = source.images.iter().chain(&strong).copied().collect();
        json!({"file": path, "page": source.index, "real": page(&source, &visuals, &tables), "bare": page(&source, &[], &[])})
    };
    sources.into_iter().map(both).collect()
}
