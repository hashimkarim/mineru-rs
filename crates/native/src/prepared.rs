//! Takes figures, tables, code and formulas out of a page: the port of
//! `_prepare_page_source` in `pipeline.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::block::Block;
use crate::evidence::{self, LinkLine, StyleLine};
use crate::formulas::{self, CropInk, vectors};
use crate::geom::{self, BBox};
use crate::graphics::faces::Region;
use crate::graphics::{self, captioned, labels, parallel, partitions, strong};
use crate::index::{self, Needs};
use crate::marginals::footnotes::{self, Around};
use crate::merging::Seam;
use crate::metrics::Plan;
use crate::model::{Char, Id, Kind, Line, Lines};
use crate::overlays::{self, Members, Reader};
use crate::page::Page;
use crate::prepare::LastRow;
use crate::risk::Evidence;
use crate::scripts::ScriptLine;
use crate::source::{BoxMap, Source};
use crate::tables::{build, detect, numeric, regions};
use crate::{
    algorithm, captions, code, lines, lists, merging, prepare, references, roles, scripts, titles, watermarks,
};

/// A page with its text still in lines, and what is needed to join them.
#[derive(Default)]
pub struct Prepared {
    pub page: Page,
    /// Lines that can only be parts of formulas.
    pub only: Vec<Id>,
    pub conditions: BTreeMap<i64, formulas::Condition>,
    pub ink: BTreeMap<i64, CropInk>,
    /// Where glyphs are shown that have no text.
    pub unmapped: Vec<BBox>,
    /// The ends of proofs.
    pub last_rows: Vec<LastRow>,
    pub seams: Vec<Seam>,
    /// The lines as they were, if some font's boxes are inflated.
    pub canonical: Vec<Line>,
    pub scripts: Vec<ScriptLine>,
    /// Filled shapes that may be figures.
    pub regions: Vec<Region>,
    pub raster_captions: BoxMap<(BBox, String)>,
    /// What shows whether its blocks can be trusted.
    pub risk: Evidence,
    /// The same page with the text of its forms read as text of the page.
    pub expansion: Option<Box<Expansion>>,
}

pub struct Expansion {
    pub prepared: Prepared,
    pub styles: Vec<StyleLine>,
    pub links: Vec<LinkLine>,
}

/// What the document knows about a page.
pub struct Setting<'a> {
    pub plan: &'a Plan,
    /// The mended boxes of its characters.
    pub boxes: HashMap<usize, BBox>,
    /// The rule under its header.
    pub header_rules: &'a [BBox],
    /// Forms whose text is read as text of the page.
    pub opened: &'a [BBox],
    pub reader: &'a dyn Reader,
}

fn boxes(blocks: &[Block]) -> Vec<BBox> {
    blocks.iter().map(|b| b.bbox).collect()
}

fn sources_of(lines: &Lines, ids: &[Id], test: impl Fn(&Line) -> bool) -> BTreeSet<i64> {
    lines.view(ids).into_iter().filter(|l| test(l)).map(|l| l.source).collect()
}

/// Cuts tables with proven columns out of figures of the same width.
fn cut_tables(mut figures: Vec<BBox>, mut tables: Vec<BBox>) -> Vec<BBox> {
    tables.sort_by(|a, b| a.partial_cmp(b).expect("finite boxes"));
    for table in &tables {
        let parts = |figure: BBox| {
            if !regions::cuts(table, &figure) {
                return vec![figure];
            }
            let [left, top, right, bottom] = figure;
            let bands = [(top, table[1]), (table[3], bottom)].into_iter();
            bands.filter(|(from, to)| to > from).map(|(from, to)| [left, from, right, to]).collect()
        };
        figures = figures.into_iter().flat_map(parts).collect();
    }
    figures
}

/// The lines among which most is looked for. The others already have a role
/// or belong to a figure with a caption.
struct Views {
    all: Vec<Id>,
    open: Vec<Id>,
    publications: Vec<BBox>,
}

impl Views {
    fn show_open(&self, source: &mut Source) {
        source.ids.clone_from(&self.open);
        source.publications.clone_from(&self.publications);
    }

    fn show_all(&self, source: &mut Source) {
        source.ids.clone_from(&self.all);
        source.publications.clear();
    }
}

/// What was found on a page besides its text, in the order of its kinds.
#[derive(Default)]
struct Parts {
    contents: Vec<Block>,
    /// Figures found by their captions.
    captioned: Vec<Block>,
    ruled_code: Vec<Block>,
    notes: Vec<Block>,
    tables: Vec<Block>,
    code: Vec<Block>,
    forms: Vec<Block>,
    figures: Vec<Block>,
    images: Vec<Block>,
    formulas: Vec<Block>,
    derivations: Vec<Block>,
    detached: Vec<Block>,
    regions: Vec<Region>,
    /// The boxes of strong drawings.
    cores: Vec<BBox>,
}

impl Parts {
    fn pictures(&self) -> Vec<BBox> {
        [&self.captioned, &self.forms, &self.figures, &self.images].into_iter().flat_map(|b| boxes(b)).collect()
    }

    fn into_blocks(self) -> Vec<Block> {
        [
            self.ruled_code,
            self.notes,
            self.tables,
            self.code,
            self.forms,
            self.figures,
            self.images,
            self.formulas,
            self.derivations,
            self.detached,
            self.captioned,
            self.contents,
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// Finds everything on a page that is not its text. Gives the lines that are
/// left as well.
fn take_parts(
    source: &mut Source,
    links: &[LinkLine],
    setting: &Setting,
    keeps_roles: &mut bool,
    risk: &mut Evidence,
) -> (Parts, Vec<Id>) {
    let size = source.size;
    let mut parts = Parts::default();
    let containers: Vec<BBox> = source.images.iter().chain(&source.signatures).copied().collect();
    let needs = Needs { heading: true, explicit_heading: true };
    parts.contents = index::extract(&mut source.lines, &source.ids, size, &containers, needs);
    let in_contents = sources_of(&source.lines, &source.ids, |l| l.is(Kind::Index));
    let (figures, mut in_figures) = captioned::supported(source);
    parts.captioned = figures;
    let first_cores = strong::boxes(source);
    let known: Vec<BBox> = parts.captioned.iter().chain(&parts.contents).map(|b| b.bbox).collect();
    let (figures, claims) = partitions::build(source, &first_cores, &known);
    parts.captioned.extend(figures);
    in_figures.extend(claims);
    let captioned = boxes(&parts.captioned);
    let is_in_figure = |b: &BBox| captioned.iter().any(|f| geom::share_of_smaller(b, f) >= 0.8);
    *keeps_roles = source.rules.len() >= 4
        && source.discarded_forms.iter().any(|at| source.forms.get(*at).is_some_and(|f| !is_in_figure(&f.bbox)));
    if *keeps_roles {
        watermarks::protect_lines(source);
    }
    let around: Vec<BBox> = source.images.iter().chain(&captioned).chain(&first_cores).copied().collect();
    titles::classify_numbered(&mut source.lines, &source.ids, size, &around, true, *keeps_roles);

    let is_open = |id: &Id| {
        let line = &source.lines[*id];
        line.kind.is_none() && !in_figures.contains(&line.source)
    };
    let views = Views {
        all: source.ids.clone(),
        open: source.ids.iter().copied().filter(is_open).collect(),
        publications: source.lines().iter().filter(|l| roles::is_publication(&l.text)).map(|l| l.bbox).collect(),
    };
    let is_opened =
        |b: &BBox| setting.opened.iter().any(|open| geom::share_in(b, open) >= 0.8 && geom::share_in(open, b) >= 0.8);
    let forms: Vec<BBox> =
        graphics::forms::select(source).into_iter().filter(|b| !is_opened(b) && !is_in_figure(b)).collect();
    views.show_open(source);
    parts.cores = strong::boxes(source);
    parts.cores.extend(&captioned);
    let callouts: Vec<BBox> = source.callouts.iter().map(|(_, b)| *b).collect();
    parts.cores.retain(|b| !callouts.iter().any(|callout| geom::share_in(b, callout) >= 0.85));
    if !parts.cores.is_empty() {
        let numbers = numeric::aligned(source, &source.images);
        parts.cores.retain(|b| {
            !numbers
                .iter()
                .any(|t| geom::share_of_smaller(b, &t.bbox) >= 0.5 && geom::area(b) >= 0.25 * geom::area(&t.bbox))
        });
    }
    let excluded: Vec<BBox> = forms.iter().chain(&parts.cores).chain(&containers).copied().collect();
    let (ruled_code, in_ruled_code) = code::between_rules(source, &excluded, &BTreeSet::new());
    parts.ruled_code = ruled_code;
    let excluded: Vec<BBox> = parts.cores.iter().copied().chain(boxes(&parts.ruled_code)).collect();
    let drawn: Vec<BBox> = parts.cores.iter().filter(|b| !captioned.contains(b)).copied().collect();
    let rules = source.rules.clone();
    source.rules.retain(|r| !setting.header_rules.contains(&r.bbox));
    let mut tables = detect::detect(source, &excluded, &drawn);
    source.rules = rules;
    tables.retain(|t| {
        let is_nested = |form: &BBox| {
            let area = geom::area(form);
            area > 0.0 && geom::area(&t.bbox) < 0.5 * area && geom::share_in(&t.bbox, form) >= 0.9
        };
        !forms.iter().any(is_nested)
    });
    views.show_all(source);
    let calibrated: HashMap<usize, BBox> = setting.plan.calibrated_boxes(source.index).into_iter().flatten().collect();
    let built = build::build(source, &mut tables, &calibrated);
    parts.notes = built.notes;
    parts.cores = cut_tables(std::mem::take(&mut parts.cores), built.independent);
    risk.add_drawings(parts.cores.iter().copied());
    if source.fingerprints.is_some() {
        risk.note_drawn_banners(&source.paths, &captioned);
    }
    for mut block in built.tables {
        if block.caption_rows.is_empty() && !algorithm::labels(&block.content).is_empty() {
            block.kind = Kind::Code;
            block.language = Some("txt".into());
            parts.ruled_code.push(block);
            continue;
        }
        let lines = source.lines();
        let members: Vec<&Line> = lines.into_iter().filter(|l| geom::share_in(&l.bbox, &block.bbox) >= 0.95).collect();
        block.is_numeric_grid = labels::is_numeric_grid(&members);
        parts.tables.push(block);
    }
    let mut claimed: BTreeSet<i64> = built.lines;
    claimed.extend(in_figures);
    claimed.extend(in_contents);
    claimed.extend(in_ruled_code);
    let tables = boxes(&parts.tables);
    let forms: Vec<BBox> =
        forms.into_iter().filter(|b| !tables.iter().any(|t| geom::share_of_smaller(b, t) >= 0.5)).collect();
    let is_marginal = |id: &Id| matches!(source.lines[*id].kind, Some(Kind::Header | Kind::Footer));
    let marginal: Vec<Id> = views.all.iter().copied().filter(is_marginal).collect();
    views.show_open(source);
    let excluded: Vec<BBox> = [&tables, &forms, &parts.cores, &containers].into_iter().flatten().copied().collect();
    let (found, in_code) = code::on_panels(source, &excluded, &claimed, &marginal);
    parts.code = found;
    claimed.extend(in_code);
    let (found, in_forms) = graphics::forms::build(source, &forms, &claimed);
    parts.forms = found;
    claimed.extend(in_forms);

    let is_linked = |link: &&LinkLine| matches!(link.ranges[..], [(0, end, _)] if end == pyext::len(&link.text));
    let linked: BTreeSet<i64> = links.iter().filter(is_linked).map(|link| link.source).collect();
    let excluded: Vec<BBox> = [&tables, &forms, &boxes(&parts.ruled_code), &boxes(&parts.code), &captioned, &callouts]
        .into_iter()
        .flatten()
        .copied()
        .collect();
    let all: Vec<Line> = views.all.iter().map(|id| source.lines[*id].clone()).collect();
    let found = labels::find(source, &excluded, &claimed, &parts.cores, &all.iter().collect::<Vec<_>>(), &linked);
    drop(all);
    parts.regions = found.deferred;
    let mut in_detached: BTreeSet<i64> = BTreeSet::new();
    for group in &found.detached {
        let members: Vec<_> = source.lines.view(group).into_iter().map(|l| (l, l.ink_or_box())).collect();
        let own: BTreeSet<i64> = members.iter().map(|(l, _)| l.source).collect();
        if !own.is_disjoint(&in_detached) {
            continue;
        }
        if let Some(block) = formulas::block_of(&members, size, 0, members.first().map(|(l, _)| l.source)) {
            parts.detached.push(block);
            in_detached.extend(own);
        }
    }
    claimed.extend(in_detached);
    let mut in_drawings = found.claimed;
    let (mut figures, mut members): (Vec<Block>, Members) = found.blocks.into_iter().unzip();

    // From here on `source.images` are those not taken as parts of others.
    let images = source.images.clone();
    let fixed: Vec<BBox> =
        [&parts.tables, &parts.ruled_code, &parts.code, &parts.captioned].into_iter().flat_map(|b| boxes(b)).collect();
    let mut frames = Vec::new();
    if images.len() >= 2 && (!figures.is_empty() || !parts.forms.is_empty()) {
        views.show_all(source);
        let is_drawing = overlays::are_drawings(source, &parts.forms);
        let place: Vec<usize> = (0..parts.forms.len()).filter(|i| is_drawing[*i]).collect();
        let drawings: Vec<BBox> =
            boxes(&figures).into_iter().chain(place.iter().map(|i| parts.forms[*i].bbox)).collect();
        let others = parts.forms.iter().zip(&is_drawing).filter(|(_, is_drawing)| !**is_drawing).map(|(b, _)| b.bbox);
        let fixed: Vec<BBox> = fixed.iter().copied().chain(others).collect();
        let found = overlays::repaints(source, &drawings, &fixed, &linked, setting.reader);
        if !found.used.is_empty() {
            let count = figures.len();
            let used_forms: BTreeSet<usize> =
                found.used.iter().filter(|i| **i >= count).map(|i| place[i - count]).collect();
            drop_blocks(&mut parts.forms, &used_forms);
            drop_figures(&mut figures, &mut members, &mut in_drawings, &found.used);
            source.images = found.images;
        }
        frames = found.frames;
    }
    if !source.inset_bases.is_empty() && !figures.is_empty() {
        views.show_all(source);
        let protected: Vec<BBox> = fixed
            .iter()
            .chain(&boxes(&parts.forms))
            .chain(&frames)
            .chain(&source.trusted)
            .chain(&source.signatures)
            .copied()
            .collect();
        let (layers, insets) = overlays::insets(source, &source.images, &figures, &members, &protected);
        if !insets.is_empty() {
            drop_figures(&mut figures, &mut members, &mut in_drawings, &insets);
            source.images.retain(|b| !layers.contains(b));
        }
    }
    parts.figures = figures;
    claimed.extend(in_drawings);
    let around = |parts: &Parts| -> Vec<BBox> {
        [&parts.tables, &parts.ruled_code, &parts.code, &parts.forms, &parts.figures, &parts.images, &parts.captioned]
            .into_iter()
            .flat_map(|b| boxes(b))
            .collect()
    };
    views.show_open(source);
    let (found, in_images) = graphics::rasters::build(source, &around(&parts), &claimed, &frames);
    parts.images = found;
    claimed.extend(in_images);
    views.show_all(source);
    note_rasters(source, &captioned, risk);
    views.show_open(source);
    if !source.images.is_empty() && !parts.forms.is_empty() {
        let others: Vec<BBox> = fixed.into_iter().chain(boxes(&parts.figures)).chain(boxes(&parts.images)).collect();
        overlays::find_underlays(source, &mut parts.forms, &others, setting.reader);
    }
    source.images = images;
    if source.composites.iter().any(|info| info.pair.is_some_and(|(_, crop)| crop != info.bbox)) {
        let mut lines = std::mem::take(&mut source.lines);
        let view = Source {
            lines: lines.clone(),
            ids: source.ids.clone(),
            composites: source.composites.clone(),
            size,
            ..Source::default()
        };
        overlays::find_backdrops(&view, &mut lines, &mut parts.images);
        source.lines = lines;
    }
    if !source.discarded_forms.is_empty() {
        views.show_all(source);
        let covered: Vec<BBox> = boxes(&parts.tables).into_iter().chain(parts.pictures()).collect();
        let grids = overlays::outlined_grids(source, &covered);
        risk.add_drawings(boxes(&grids));
        parts.figures.extend(grids);
    }
    views.show_open(source);
    let (found, in_formulas) = vectors::find(source, &around(&parts), &claimed);
    parts.formulas = found;
    claimed.extend(in_formulas);
    views.show_all(source);
    let left = views.all.iter().copied().filter(|id| !claimed.contains(&source.lines[*id].source)).collect();
    (parts, left)
}

/// Notes the images of a page that others do not hide.
fn note_rasters(source: &Source, captioned: &[BBox], risk: &mut Evidence) {
    let original =
        |b: &BBox| source.callouts.iter().filter(|(_, box_)| *box_ == b).last().map_or(*b, |(raster, _)| *raster);
    let is_shown = |b: &&BBox| !graphics::rasters::is_text_background(source, b);
    let rasters: Vec<BBox> = source.images.iter().filter(is_shown).map(original).collect();
    let hidden = if source.composites.is_empty() { Vec::new() } else { graphics::rasters::hidden(source, &rasters) };
    risk.add_rasters(rasters.into_iter().filter(|b| !hidden.contains(b)));
    if let Some(fingerprints) = &source.fingerprints {
        let callouts = source.callouts.iter().map(|(raster, _)| raster);
        let captions = source.captions.iter().map(|(raster, _)| raster);
        let protected: Vec<BBox> = callouts.chain(captions).chain(captioned).copied().collect();
        risk.note_raster_banners(fingerprints, &protected);
    }
}

fn drop_blocks(blocks: &mut Vec<Block>, used: &BTreeSet<usize>) {
    let mut at = 0..;
    blocks.retain(|_| !used.contains(&at.next().unwrap_or_default()));
}

/// Removes figures and gives their lines back.
fn drop_figures(figures: &mut Vec<Block>, members: &mut Members, claimed: &mut BTreeSet<i64>, used: &BTreeSet<usize>) {
    for own in used.iter().filter_map(|i| members.get(*i)) {
        claimed.retain(|source| !own.contains(source));
    }
    let mut at = 0..;
    members.retain(|_| !used.contains(&at.next().unwrap_or_default()));
    drop_blocks(figures, used);
}

/// Gives lines whose ink lies inside figures back to these.
fn reclaim(source: &Source, lines: &[Id], parts: &mut Parts) -> BTreeSet<Id> {
    let cores = &parts.cores;
    let mut pictures: Vec<&mut Block> =
        [&mut parts.captioned, &mut parts.forms, &mut parts.figures, &mut parts.images].into_iter().flatten().collect();
    let mut owned: Vec<Vec<Id>> = vec![Vec::new(); pictures.len()];
    for id in lines {
        let line = &source.lines[*id];
        if line.kind.is_some() || captions::is_caption(&line.text) {
            continue;
        }
        let ink = line.ink_or_box();
        let holds = |b: &BBox| {
            let drawn = cores.iter().filter(|core| geom::share_in(core, b) >= 0.95).map(geom::area);
            geom::share_in(&ink, b) >= 0.98
                && (graphics::forms::allows(source, line, b) || drawn.sum::<f64>() >= 0.25 * geom::area(b))
        };
        let around = (0..pictures.len()).filter(|i| holds(&pictures[*i].bbox));
        if let Some(owner) = geom::first_min(around, |i| geom::area(&pictures[*i].bbox)) {
            owned[owner].push(*id);
        }
    }
    for (picture, members) in pictures.iter_mut().zip(&owned).filter(|(_, members)| !members.is_empty()) {
        let members = source.lines.view(members);
        let text = labels::spatial_content(&members, source.size);
        let texts = [std::mem::take(&mut picture.content), text];
        picture.content = texts.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
        picture.retain(&members);
    }
    owned.into_iter().flatten().collect()
}

/// Splits a page into its parts and its lines of text.
pub fn prepare(
    source: &mut Source,
    styles: &mut Vec<StyleLine>,
    links: &mut Vec<LinkLine>,
    setting: &Setting,
) -> Prepared {
    let (size, index) = (source.size, source.index);
    if index == 0 {
        footnotes::classify_correspondence(source);
    }
    // Of a page with its forms opened it is not known how much is drawn.
    let mut risk = Evidence::new(source, source.drawings.filter(|_| setting.opened.is_empty()), &Vec::new());
    let mut keeps_roles = false;
    let (mut parts, ids) = take_parts(source, links, setting, &mut keeps_roles, &mut risk);
    for id in &ids {
        setting.plan.apply(&mut source.lines[*id], index, true);
    }
    let tables = boxes(&parts.tables);
    let next = |lines: &Lines, ids: &[Id]| ids.iter().map(|id| lines[*id].source).max().unwrap_or(-1) + 1;
    let known: HashMap<i64, BBox> = source.lines().iter().map(|l| (l.source, l.bbox)).collect();
    let first_new = next(&source.lines, &source.ids);
    let (ids, split) = lines::resplit_columns(&mut source.lines, &ids, size, &setting.boxes, first_new);
    let parts_of = |of: i64| {
        let found = split.get(&of)?;
        let mut parts = source.lines.view(&found.parts);
        parts.sort_by_key(|l| (l.run, l.source));
        Some((&source.lines[found.source], parts))
    };
    evidence::follow(styles, &known, parts_of, true);
    evidence::follow(links, &known, parts_of, false);
    let first_new = first_new.max(next(&source.lines, &ids));
    let images: Vec<BBox> = [&parts.forms, &parts.figures, &parts.images].into_iter().flat_map(|b| boxes(b)).collect();
    let ids = parallel::split(&mut source.lines, &ids, &source.rules, &images, &tables, size, first_new);
    let reclaimed = reclaim(source, &ids, &mut parts);
    let ids: Vec<Id> = ids.into_iter().filter(|id| !reclaimed.contains(id)).collect();

    let pictures = parts.pictures();
    let barriers: Vec<BBox> = tables.iter().chain(&pictures).copied().collect();
    let mut page = Page { size, tables, rules: source.rules.clone(), keeps_roles, ..Page::default() };
    let all = source.ids.clone();
    let mut taken = std::mem::take(&mut source.lines);
    let lines = &mut taken;
    formulas::restore_number_spacing(lines, &ids);
    let (derivations, ids) = formulas::derivation_rows(lines, &ids, &page.rules, &barriers, size);
    parts.derivations = derivations;
    let rows = prepare::last_rows(&lines.view(&ids), &barriers, size, &page.rules);
    let (inner, last_rows): (Vec<LastRow>, Vec<LastRow>) =
        rows.into_iter().partition(|(sources, l)| sources.len() > 2 || l.text.starts_with([')', ']', '!']));
    let ids = if inner.is_empty() { ids } else { prepare::replace_rows(lines, &ids, inner) };
    let last_rows = release_rows(last_rows, |row| &mut row.1, size);
    let ids = formulas::restore_fractions(lines, &ids, &page.rules, size);
    let canonical = if setting.plan.is_style_anomalous() {
        let copy = |id: &Id| {
            let mut line = lines[*id].clone();
            line.read_markers();
            line
        };
        ids.iter().map(copy).collect()
    } else {
        Vec::new()
    };
    prepare::mark_captions(lines, &ids);
    titles::classify_bilingual(lines, &ids);
    titles::classify_appendix(lines, &ids, size);
    titles::protect_quotes(lines, &ids);
    let prose = parts.formulas.iter().filter(|b| !b.prose_sources.is_empty());
    let prose: Vec<_> = prose.map(|b| (b.bbox, b.prose_sources.clone())).collect();
    references::group_formula_prose(lines, &ids, &prose);
    titles::classify_resets(lines, &ids, size, &pictures, &page.tables, index, &all);
    let around: Vec<BBox> = pictures.iter().chain(&page.tables).copied().collect();
    titles::restore_bands(lines, &ids, size, &around, index);
    let around = Around { images: &pictures, tables: &page.tables, rules: &page.rules, size };
    footnotes::classify_below_images(lines, &ids, around, None);
    titles::protect_parallel_fields(lines, &ids, &page.tables);
    page.footnotes = footnotes::classify(lines, &ids, around, &all);
    let ids = merging::join_all(lines, &ids, size, &page.tables);
    let ids = lines::attach_interior_scripts(lines, ids, size);
    let seams = merging::script_seams(&lines.view(&ids), size);
    let seams = release_rows(seams, |seam| &mut seam.line, size);
    let (only, ids): (Vec<Id>, Vec<Id>) = ids.iter().copied().partition(|id| lines[*id].only_formula);
    let chars: Vec<&Char> = source.chars.iter().map(|c| &**c).collect();
    let scripts = scripts::find(&lines.view(&ids), &chars, &page.rules, size);
    let both: Vec<Id> = ids.iter().chain(&only).copied().collect();
    let (conditions, ink) = (formulas::conditions(&lines.view(&both)), formulas::crop_ink(&lines.view(&both)));
    prepare::release_chars(lines, &ids, size);
    prepare::release_chars(lines, &only, size);
    if ids.len() <= 6 {
        let is_in_table = |l: &&Line| page.tables.iter().any(|t| geom::share_in(&l.bbox, t) >= 0.9);
        page.table_lines = lines.view(&all).into_iter().filter(is_in_table).cloned().collect();
    }
    page.bullets = source.paths.iter().filter(|path| lists::may_be_bullet(path)).map(|path| path.bbox).collect();
    page.ids = ids;
    page.lines = std::mem::take(lines);
    let regions = std::mem::take(&mut parts.regions);
    page.blocks = parts.into_blocks();
    footnotes::classify_page(&mut page);
    Prepared {
        page,
        only,
        conditions,
        ink,
        unmapped: vectors::unmapped_ink(&source.chars),
        last_rows,
        seams,
        canonical,
        scripts,
        regions,
        raster_captions: source.captions.clone(),
        risk,
        expansion: None,
    }
}

/// Lets go of the characters of lines that are not among those of the page.
fn release_rows<T>(mut rows: Vec<T>, line: impl Fn(&mut T) -> &mut Line, size: geom::Size) -> Vec<T> {
    let mut lines = Lines::new(rows.iter_mut().map(|row| line(row).clone()).collect());
    let ids: Vec<Id> = lines.ids().collect();
    prepare::release_chars(&mut lines, &ids, size);
    rows.iter_mut().zip(ids).for_each(|(row, id)| *line(row) = lines[id].clone());
    rows
}
