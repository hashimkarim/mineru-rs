//! Makes the blocks of a page from its lines and puts all blocks in order:
//! the port of `_finalize_prepared_page` in `pipeline.py`.

use std::collections::{BTreeSet, HashMap};

use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::graphics::labels;
use crate::index::{self, Needs};
use crate::merging::Seam;
use crate::model::{Id, Kind, Line, Lines};
use crate::output::{Output, normalize};
use crate::overlays::{self, Reader};
use crate::page::Page;
use crate::paragraphs::{self, Around};
use crate::prepare::LastRow;
use crate::prepared::Prepared;
use crate::titles::{self, Body, Setting, Styles};
use crate::{annotations, code, formulas, lists, merging, order, references, watermarks};

/// What the document as a whole says about its text.
pub struct Profiles {
    pub body: Option<Body>,
    /// The same with heights by the size of the fonts.
    pub by_font: Option<Body>,
    pub styles: Option<Styles>,
}

fn split(lines: &Lines, ids: &[Id]) -> (Vec<Id>, Vec<Id>) {
    ids.iter().copied().partition(|id| lines[*id].kind.is_some())
}

/// The formulas as they are found in the lines from before any repair.
fn formulas_again(lines: &[Line], taken: &BTreeSet<i64>, page: &formulas::Page) -> Vec<Block> {
    let (size, tables) = (page.size, page.tables);
    let again = |line: &Line| {
        let mut line = line.clone();
        line.is_scale_repaired = true;
        line.read_markers();
        line
    };
    let mut lines = Lines::new(lines.iter().filter(|l| !taken.contains(&l.source)).map(again).collect());
    let ids: Vec<Id> = lines.ids().collect();
    let ids = merging::join_rows(&mut lines, &ids, size, tables);
    let ids = merging::join_clusters(&mut lines, &ids, size, tables);
    let ids = merging::join_rows(&mut lines, &ids, size, tables);
    let (only, text): (Vec<Id>, Vec<Id>) = ids.into_iter().partition(|id| lines[*id].only_formula);
    let ids: Vec<Id> = text.into_iter().chain(only).collect();
    let ids = merging::restore_rows(&mut lines, &ids, size, tables);
    let ids = merging::join_rows(&mut lines, &ids, size, tables);
    formulas::build(&mut lines, &ids, page).0
}

fn same_places(a: &[Block], b: &[Block]) -> bool {
    let places = |blocks: &[Block]| {
        let mut boxes: Vec<BBox> = blocks.iter().map(|b| b.bbox).collect();
        boxes.sort_by(|a, b| a.partial_cmp(b).expect("finite boxes"));
        boxes
    };
    places(a) == places(b)
}

/// Joins paragraphs whose rows were cut through by scripts, row by row.
fn close_seams(
    lines: &mut Lines,
    blocks: Vec<Block>,
    seams: &[Seam],
    build: impl Fn(&Lines, &[Id]) -> Vec<Block>,
) -> Vec<Block> {
    let mut slots: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    for i in 0..slots.len() {
        let rows = |slot: &Option<Block>| {
            slot.as_ref().filter(|b| b.kind == Kind::Text).map(|b| b.lines.clone()).unwrap_or_default()
        };
        let left = rows(&slots[i]);
        if left.len() < 2 {
            continue;
        }
        for j in (0..slots.len()).filter(|j| *j != i) {
            let right = rows(&slots[j]);
            if right.len() != left.len() {
                continue;
            }
            let seam = |(a, b): (&Id, &Id)| {
                let is =
                    |(source, text): &(i64, String), id: &Id| lines[*id].source == *source && lines[*id].text == *text;
                seams.iter().find(|s| is(&s.left, a) && is(&s.right, b)).map(|s| s.line.clone())
            };
            let Some(joined) = left.iter().zip(&right).map(seam).collect::<Option<Vec<Line>>>() else { continue };
            let first = joined[0].bbox[0];
            if joined.iter().any(|l| (l.bbox[0] - first).abs() > 0.5 * l.height) {
                continue;
            }
            let ids = lines.extend(joined);
            let mut built = build(lines, &ids);
            if built.len() == 1 && built[0].kind == Kind::Text {
                slots[i] = built.pop();
                slots[j] = None;
                break;
            }
        }
    }
    slots.into_iter().flatten().collect()
}

/// The paragraph that ends with the row of a proof's end.
fn paragraph_before(lines: &Lines, blocks: &[Block], touched: &[usize], (sources, host): &LastRow) -> Option<usize> {
    let baseline = host.baseline?;
    let own = touched.iter().flat_map(|i| &blocks[*i].lines);
    if !host.text.chars().next().is_some_and(pyext::is_lower)
        || !touched.iter().any(|i| blocks[*i].kind == Kind::ParagraphTitle)
        || own.into_iter().any(|id| !sources.contains(&lines[*id].source))
    {
        return None;
    }
    let em = host.height;
    blocks.iter().position(|block| {
        if block.kind != Kind::Text || block.lines.is_empty() {
            return false;
        }
        let mut last = &lines[block.lines[0]];
        for line in lines.view(&block.lines) {
            if line.source > last.source {
                last = line;
            }
        }
        sources.first() == Some(&(last.source + 1))
            && last.baseline.is_some_and(|b| (0.8 * em..=1.9 * em).contains(&(baseline - b)))
            && (block.bbox[0] - host.bbox[0]).abs() <= 0.5 * em
            && (last.bbox[2] - host.bbox[2]).abs() <= em
            && pyext::rstrip(&block.content).chars().next_back().is_some_and(pyext::is_alpha)
    })
}

/// Puts the mark at the end of a proof into the paragraph that it ends.
fn join_last_rows(lines: &mut Lines, blocks: &mut Vec<Block>, rows: &[LastRow]) {
    for row in rows {
        let (sources, host) = row;
        let is_touched = |b: &Block| {
            matches!(b.kind, Kind::Text | Kind::ParagraphTitle)
                && b.lines.iter().any(|id| sources.contains(&lines[*id].source))
        };
        let mut touched: Vec<usize> = (0..blocks.len()).filter(|i| is_touched(&blocks[*i])).collect();
        let members = |touched: &[usize]| touched.iter().flat_map(|i| blocks[*i].lines.clone()).collect::<Vec<Id>>();
        let mut own = members(&touched);
        let known: BTreeSet<i64> = own.iter().map(|id| lines[*id].source).collect();
        if !sources.is_subset(&known)
            || !own.iter().any(|id| pyext::strip(&lines[*id].text) == "▲")
            || known.last() > sources.last()
        {
            continue;
        }
        if let Some(before) = paragraph_before(lines, blocks, &touched, row) {
            touched.push(before);
            touched.sort_unstable();
            own = members(&touched);
        }
        let mut merged = paragraphs::join_blocks(blocks, &touched, false);
        let is_foreign = |(j, other): (usize, &Block)| {
            !touched.contains(&j)
                && geom::share_in(&other.bbox, &merged.bbox) >= 0.9
                && touched.iter().all(|i| geom::share_in(&other.bbox, &blocks[*i].bbox) < 0.85)
        };
        if blocks.iter().enumerate().any(is_foreign) {
            continue;
        }
        let boxes = |of: fn(&Block) -> &Vec<BBox>| {
            let is_whole = |i: &usize| blocks[*i].lines.len() == of(&blocks[*i]).len();
            if !touched.iter().all(is_whole) {
                return None;
            }
            let pairs = touched.iter().flat_map(|i| blocks[*i].lines.iter().zip(of(&blocks[*i])));
            let (last, mut rest): (Vec<_>, Vec<_>) = pairs.partition(|(id, _)| sources.contains(&lines[**id].source));
            let hull = geom::hull(last.iter().map(|(_, b)| *b));
            Some(rest.drain(..).map(|(_, b)| *b).chain(hull).collect::<Vec<BBox>>())
        };
        let (local_lines, local_inks) = (boxes(|b| &b.local_lines), boxes(|b| &b.local_inks));
        merged.local_lines = local_lines.unwrap_or(merged.local_lines);
        merged.local_inks = local_inks.unwrap_or(merged.local_inks);
        merged.kind = Kind::Text;
        merged.lines = own.into_iter().filter(|id| !sources.contains(&lines[*id].source)).collect();
        merged.lines.push(lines.push(host.clone()));
        merged.content = references::text_of_members(&lines.view(&merged.lines));
        blocks[touched[0]] = merged;
        touched[1..].iter().rev().for_each(|i| drop(blocks.remove(*i)));
    }
}

/// Gives blocks the box of their ink where it is known.
fn apply_ink(blocks: &mut [Block], size: Size) {
    for block in blocks {
        let mut bbox = block.tight.take().and_then(geom::coerce);
        let inks = std::mem::take(&mut block.local_inks);
        if block.has_ink && !inks.is_empty() && inks.iter().all(|b| geom::coerce(*b).is_some()) {
            let turned: Vec<BBox> = inks.iter().map(|b| geom::turned(b, size, block.angle)).collect();
            bbox = geom::hull(&turned);
            block.local_lines = inks;
        }
        block.has_ink = false;
        if let Some(bbox) = bbox.and_then(|b| geom::clip(b, size)) {
            block.bbox = bbox;
        }
    }
}

/// Splits the page's lines into tables of contents, formulas and text whose
/// titles are known. Gives the blocks of the first two.
fn find_roles(prepared: &mut Prepared, index: usize, profiles: &Profiles) -> (Vec<Block>, Vec<Block>, Vec<Id>) {
    let (body, styles) = (profiles.body.as_ref(), profiles.styles.as_ref());
    let page = &mut prepared.page;
    let (size, images, all_boxes) = (page.size, page.images(), page.all_boxes());
    let before = page.ids.clone();
    let is_text = |lines: &Lines, id: &Id| !lines[*id].is(Kind::Index);
    let (mut known, open) = split(&page.lines, &page.ids);
    let needs = Needs { heading: true, ..Needs::default() };
    let mut contents = index::extract(&mut page.lines, &open, size, &all_boxes, needs);
    let open: Vec<Id> = open.into_iter().filter(|id| is_text(&page.lines, id)).collect();
    let visuals: Vec<BBox> =
        page.blocks.iter().filter(|b| matches!(b.kind, Kind::Image | Kind::Table)).map(|b| b.bbox).collect();
    let mut prose = titles::caption_tails(&page.lines, &open, &visuals);
    let (more, open) = split(&page.lines, &open);
    known.extend(more);
    let ids: Vec<Id> = open.into_iter().chain(prepared.only.iter().copied()).collect();
    let lines = &mut page.lines;
    let scales: HashMap<i64, bool> = ids.iter().map(|id| (lines[*id].source, lines[*id].is_scale_repaired)).collect();
    if page.has_font_scale {
        ids.iter().for_each(|id| lines[*id].is_scale_repaired = true);
    }
    let ids = merging::restore_rows(lines, &ids, size, &page.tables);
    let ids = merging::join_rows(lines, &ids, size, &page.tables);
    let around = formulas::Page {
        size,
        tables: &page.tables,
        visuals: &images,
        rules: &page.rules,
        crop_ink: &prepared.ink,
        conditions: &prepared.conditions,
        last_rows: &prepared.last_rows,
    };
    let (mut equations, ids) = formulas::build(lines, &ids, &around);
    if page.has_font_scale && !prepared.canonical.is_empty() {
        let taken: BTreeSet<i64> = known.iter().map(|id| lines[*id].source).collect();
        let again = formulas_again(&prepared.canonical, &taken, &around);
        if same_places(&again, &equations) {
            equations = again;
        }
    }
    prepared.canonical.clear();
    formulas::attach_ink(&mut equations, &prepared.unmapped);
    if page.has_font_scale {
        for id in &ids {
            let line = &mut lines[*id];
            line.is_scale_repaired = scales.get(&line.source).copied().unwrap_or(line.is_scale_repaired);
        }
    }
    contents.extend(index::extract(lines, &ids, size, &all_boxes, Needs::default()));
    let ids: Vec<Id> = ids.into_iter().filter(|id| is_text(lines, id)).collect();
    let (more, ids) = split(lines, &ids);
    known.extend(more);
    if page.keeps_roles {
        let regions: Vec<BBox> = equations.iter().map(|b| b.bbox).collect();
        let both: Vec<Id> = known.iter().chain(&ids).copied().collect();
        watermarks::protect_formulas(lines, &both, &regions, &before);
    }
    let containers: Vec<BBox> = page.blocks.iter().filter(|b| b.inline_row.is_none()).map(|b| b.bbox).collect();
    if index == 0 {
        references::group_affiliations(lines, &ids, size);
    }
    let captioned: Vec<BBox> =
        page.blocks.iter().filter(|b| matches!(b.kind, Kind::Image | Kind::Code)).map(|b| b.bbox).collect();
    let ids = formulas::restore_sentences(lines, &ids, &page.rules, size);
    let ids = formulas::restore_calculations(lines, &ids, size, &prepared.unmapped, &mut equations, &containers);
    titles::classify_explicit(lines, &ids, size, &containers, body);
    titles::classify_resets_in_text(lines, &ids, size, &containers, body);
    titles::classify_body_height(lines, &ids, size, &containers, body);
    let ends = lines.view(&ids).into_iter().filter(|l| l.ends_paragraph && l.text.ends_with('▲')).map(|l| l.source);
    prose.extend(ends);
    let setting = Setting {
        containers: &containers,
        captioned: &captioned,
        prose: &prose,
        body,
        styles,
        ..Setting::new(size, index)
    };
    titles::classify(lines, &ids, &setting);
    titles::protect_sentences(lines, &ids);
    let candidates = lines.view(&ids).iter().filter(|l| l.is(Kind::ParagraphTitle)).map(|l| l.source).collect();
    let by_font = profiles.by_font.as_ref().or(body);
    titles::promote_document_title(lines, &ids, size, index, &containers, by_font, &candidates);
    known.extend(ids);
    let ids = known;
    if index == 0 {
        for id in &ids {
            let text = pyext::casefold(pyext::strip(&lines[*id].text));
            if matches!(&*text, "abstract" | "摘要") {
                lines[*id].kind = Some(Kind::ParagraphTitle);
            }
        }
    }
    merging::demote_run_ins(lines, &ids, size);
    titles::demote_repeated_items(lines, &ids, body);
    titles::classify_panels(lines, &ids, &captioned, size[0]);
    titles::classify_numbered(lines, &ids, size, &containers, false, page.keeps_roles);
    titles::restore_hanging(lines, &ids);
    let ids = titles::restore_wrapped(lines, &ids, size);
    titles::restore_beside_images(lines, &ids, &images);
    titles::classify_short_cjk(lines, &ids);
    let ids = merging::join_metrics(lines, &ids, size);
    (contents, equations, ids)
}

/// Notes the colours of titles, which tell different ones apart.
fn read_colours(lines: &mut Lines, ids: &[Id], index: usize, reader: &dyn Reader) {
    let is_title = |id: &&Id| {
        let line = &lines[**id];
        matches!(line.kind, Some(Kind::ParagraphTitle | Kind::DocTitle)) && !line.paint_samples.is_empty()
    };
    let ids: Vec<Id> = ids.iter().filter(is_title).copied().collect();
    if ids.len() < 2 {
        return;
    }
    let samples: Vec<usize> = ids.iter().flat_map(|id| lines[*id].paint_samples.iter().copied()).collect();
    let colours = reader.paint(index, &samples);
    for id in ids {
        let line = &mut lines[id];
        let own: Vec<_> = line.paint_samples.iter().map(|i| colours.get(i)).collect();
        if let Some([r, g, b, alpha]) = own[0]
            && *alpha != 0
            && own.iter().all(|colour| *colour == own[0])
        {
            line.rgb = Some([*r as u8, *g as u8, *b as u8]);
        }
    }
}

/// The blocks of the page's text.
fn build_text(prepared: &mut Prepared, ids: &[Id], equations: &[Block], index: usize) -> Vec<Block> {
    let Prepared { page, seams, last_rows, .. } = prepared;
    let (size, images) = (page.size, page.images());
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
    let lines = &mut page.lines;
    let build = |lines: &Lines, ids: &[Id]| paragraphs::build(lines, ids, &around);
    let mut blocks = build(lines, ids);
    if !seams.is_empty() {
        blocks = close_seams(lines, blocks, seams, build);
    }
    blocks = references::join_members(lines, blocks, size);
    join_last_rows(lines, &mut blocks, last_rows);
    blocks = paragraphs::join_titles(lines, blocks);
    if index == 0 {
        blocks = paragraphs::join_front_columns(blocks, size);
    }
    let is_grid = |b: &&Block| b.kind == Kind::Table && b.is_numeric_grid;
    let grids: Vec<BBox> = page.blocks.iter().filter(is_grid).map(|b| b.bbox).collect();
    blocks = paragraphs::join_captions(lines, blocks, &images, &grids);
    blocks = paragraphs::join_headers(blocks);
    blocks = paragraphs::restore_around_captions(lines, blocks, &images, size);
    blocks = paragraphs::join_repeated_titles(blocks, size);
    blocks = paragraphs::split_notes(lines, blocks, &images);
    lists::split(lines, blocks, &page.bullets)
}

/// Joins what belongs together among all blocks of a page and puts them in
/// the order of reading.
pub fn arrange(prepared: &Prepared, mut blocks: Vec<Block>) -> Vec<Block> {
    let page: &Page = &prepared.page;
    let (lines, size) = (&page.lines, page.size);
    labels::settle_regions(&mut blocks, &prepared.regions, lines, size);
    annotations::recover_bands(lines, &mut blocks, &page.rules);
    let is_formula: Vec<bool> = blocks.iter().map(|b| b.is_from_lines).collect();
    let mut blocks = formulas::reconcile(blocks, &is_formula, lines, size, &page.rules, &prepared.unmapped);
    formulas::absorb_nested(&mut blocks);
    apply_ink(&mut blocks, size);
    annotations::restore_raster_captions(&mut blocks, size, prepared.raster_captions.iter());
    let regions = annotations::bind(&mut blocks, size);
    let blocks = order::sort(lines, blocks, size, &regions);
    let blocks = order::keep_columns(lines, blocks, size);
    let blocks = references::order_body_above(lines, blocks, page);
    let blocks = order::sort_affiliations(blocks);
    let under = |mut block: Block| [block.underlay.take().map(|b| *b), Some(block)];
    let blocks = blocks.into_iter().flat_map(under).flatten().collect();
    let blocks = overlays::replace_backdrops(blocks);
    code::order_numbers(blocks, |b| lines.view(&b.lines).iter().map(|l| l.source).collect())
}

/// The blocks of a page in the order of reading.
pub fn finalize(prepared: &mut Prepared, index: usize, profiles: &Profiles, reader: &dyn Reader) -> Vec<Output> {
    let (contents, mut equations, ids) = find_roles(prepared, index, profiles);
    let page = &mut prepared.page;
    let size = page.size;
    read_colours(&mut page.lines, &ids, index, reader);
    let ids = merging::join_title_rows(&mut page.lines, &ids, size);
    let ids = merging::join_plain(&mut page.lines, &ids, size, &page.tables);
    references::group(&mut page.lines, &ids, &page.references, &mut page.footnotes);
    if index == 0 {
        references::group_affiliations(&mut page.lines, &ids, size);
    }
    let text = build_text(prepared, &ids, &equations, index);
    equations.iter_mut().for_each(|b| b.is_from_lines = true);
    let mut blocks = std::mem::take(&mut prepared.page.blocks);
    blocks.extend(equations.into_iter().chain(contents).chain(text));
    let blocks = arrange(prepared, blocks);
    blocks.into_iter().filter_map(|b| normalize(&prepared.page.lines, b, size)).collect()
}
