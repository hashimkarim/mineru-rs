//! From the pages of a PDF to their blocks: the port of `pipeline.py`.

use pdfdoc::Document;

use crate::collect::{PageInput, read_page};
use crate::evidence::{LinkLine, SpacingLine, StyleLine};
use crate::finalize::{Profiles, finalize};
use crate::formulas::vectors;
use crate::geom::Size;
use crate::graphics::strong;
use crate::metrics::{self, PageLines};
use crate::model::Kind;
use crate::output::Output;
use crate::overlays::Reader;
use crate::page::Page;
use crate::prepared::{Expansion, Prepared, Setting, prepare};
use crate::repair::Transcriber;
use crate::source::Source;
use crate::tables::build::trailing_grid;
use crate::titles::{Body, Styles};
use crate::{forms, inline, marginals, noise, paragraphs, rasters, references, risk, titles};

/// What the lines of a page say about parts of their text.
#[derive(Default)]
pub struct Evidence {
    pub styles: Vec<StyleLine>,
    pub links: Vec<LinkLine>,
    pub spacing: Vec<SpacingLine>,
}

/// The pages of a document as they were read, with what they share worked
/// out.
#[derive(Default)]
pub struct Sources {
    pub pages: Vec<Source>,
    pub evidence: Vec<Evidence>,
}

/// Reads all pages, with the lines that lack characters as `transcriber` reads
/// them.
pub fn read(document: &Document, transcriber: Option<&dyn Transcriber>) -> pdfium::Result<Vec<PageInput>> {
    (0..document.page_count()).map(|index| read_page(document, index, transcriber)).collect()
}

/// Puts the pages together. Repeated images and watermarks are judged over the whole document.
pub fn collect(mut inputs: Vec<PageInput>, reader: &dyn Reader) -> Sources {
    let mut sources = Sources::default();
    let (mut images, mut has_links) = (Vec::new(), Vec::new());
    for page in &mut inputs {
        let mut source = std::mem::take(&mut page.source);
        source.ids = source.lines.extend(std::mem::take(&mut page.lines));
        sources.pages.push(source);
        images.push(std::mem::take(&mut page.images));
        has_links.push(!page.links.is_empty());
        sources.evidence.push(Evidence {
            styles: std::mem::take(&mut page.styles),
            links: std::mem::take(&mut page.links),
            spacing: std::mem::take(&mut page.spacing),
        });
    }
    rasters::select(&mut sources.pages, &images, &has_links);
    for source in &mut sources.pages {
        let drawings = strong::boxes(source);
        let index = source.index;
        noise::exclude(source, &drawings, |chars| reader.paint(index, chars));
        strong::join_plot_descriptions(source);
    }
    sources
}

/// Takes everything but text out of the pages.
pub fn prepare_all(sources: &mut Sources, reader: &dyn Reader) -> Vec<Prepared> {
    let pages: Vec<PageLines> =
        sources.pages.iter().map(|page| PageLines { size: page.size, lines: page.lines() }).collect();
    let plan = &metrics::plan(&pages);
    for source in &mut sources.pages {
        for id in source.ids.clone() {
            plan.apply(&mut source.lines[id], source.index, false);
        }
    }
    marginals::classify_sources(&mut sources.pages);
    forms::normalize(&mut sources.pages);
    let rules = marginals::header_rules(&sources.pages);
    let mut out: Vec<Prepared> = Vec::new();
    let mut grid = None;
    let pages = std::mem::take(&mut sources.pages);
    for ((mut source, evidence), rules) in pages.into_iter().zip(&mut sources.evidence).zip(&rules) {
        source.previous_grid = grid.take();
        let mut setting =
            Setting { plan, boxes: plan.char_boxes(source.index), header_rules: rules, opened: &[], reader };
        let opened = if source.is_text_uncertain { Vec::new() } else { forms::expandable(&mut source) };
        let mut expansion = None;
        if !opened.is_empty() {
            let (mut styles, mut links) = (evidence.styles.clone(), evidence.links.clone());
            setting.opened = &opened;
            let prepared = prepare(&mut source.clone(), &mut styles, &mut links, &setting);
            setting.opened = &[];
            expansion = Some(Box::new(Expansion { prepared, styles, links }));
        }
        let mut prepared = prepare(&mut source, &mut evidence.styles, &mut evidence.links, &setting);
        prepared.expansion = expansion;
        // The lines went from the source to the prepared page.
        std::mem::swap(&mut source.lines, &mut prepared.page.lines);
        grid = last_grid(&source, &prepared.page);
        std::mem::swap(&mut source.lines, &mut prepared.page.lines);
        out.push(prepared);
    }
    out
}

fn last_grid(source: &Source, page: &Page) -> Option<crate::source::ContinuationGrid> {
    let is_marginal = |kind: Option<Kind>| matches!(kind, Some(Kind::Header | Kind::Footer | Kind::PageNumber));
    let blocks = page.blocks.iter().filter(|b| !is_marginal(Some(b.kind))).map(|b| b.bbox);
    let lines = source.lines.view(&page.ids).into_iter().filter(|l| !is_marginal(l.kind)).map(|l| l.bbox);
    trailing_grid(source, &page.blocks, blocks.chain(lines))
}

/// Finds headers, notes and titles by what the pages have in common.
fn classify(pages: &mut [Page]) -> Profiles {
    marginals::classify_repeated_images(pages);
    marginals::classify_repeated(pages);
    marginals::classify_split_rows(pages);
    marginals::classify_compound_header(pages);
    marginals::classify_ruled_headers(pages);
    marginals::classify_ruled_footers(pages);
    marginals::classify_beyond_page_numbers(pages);
    marginals::classify_below_footnotes(pages);
    marginals::classify_first_footer(pages);
    let (body, by_font) = (Body::of(pages, false), Body::of(pages, true));
    if let Some(body) = &body {
        pages.iter_mut().for_each(|page| marginals::footnotes::classify_page_images(page, Some(body.height)));
    }
    let styles = Styles::of(pages, body.as_ref());
    titles::classify_structural(pages, by_font.as_ref(), body.as_ref(), styles.as_ref());
    titles::classify_recurrent(pages);
    Profiles { body, by_font, styles }
}

/// Looks at pages just before their blocks are made, and at the blocks before their text gets its styles.
pub trait Watch {
    fn page(&mut self, prepared: &Prepared, evidence: &Evidence, profiles: &Profiles);
    fn blocks(&mut self, blocks: &[Output]);
}

impl Watch for () {
    fn page(&mut self, _: &Prepared, _: &Evidence, _: &Profiles) {}
    fn blocks(&mut self, _: &[Output]) {}
}

/// The blocks of a page.
pub struct PageBlocks {
    pub size: Size,
    pub blocks: Vec<Output>,
    /// What shows whether these can be trusted.
    pub risk: risk::Evidence,
}

/// The blocks of all pages. `with_header` are pages where a header says
/// that references continue. What shows the risk still has the banners that
/// repeat, see [`risk::forget_repeated`].
pub fn analyze(
    mut sources: Sources,
    with_header: &[usize],
    reader: &dyn Reader,
    watch: &mut dyn Watch,
) -> Vec<PageBlocks> {
    let mut prepared = prepare_all(&mut sources, reader);
    let mut pages: Vec<Page> = prepared.iter_mut().map(|p| std::mem::take(&mut p.page)).collect();
    vectors::classify_repeated(&mut pages);
    paragraphs::note_compounds(&mut pages);
    let profiles = classify(&mut pages);
    with_header.iter().for_each(|index| pages[*index].references.has_header = true);
    references::mark(&mut pages);
    for (index, page) in pages.iter_mut().enumerate() {
        if page.references.are_numbered {
            references::group(&mut page.lines, &page.ids, &page.references, &mut page.footnotes);
        }
        titles::classify_compact(page, index);
    }
    let mut out = Vec::new();
    for (index, ((page, mut prepared), evidence)) in
        pages.into_iter().zip(prepared).zip(&mut sources.evidence).enumerate()
    {
        prepared.page = page;
        if let Some(expansion) = prepared.expansion.take() {
            let Expansion { prepared: opened, styles, links } = *expansion;
            prepared = opened;
            evidence.styles = styles;
            evidence.links = links;
        }
        watch.page(&prepared, evidence, &profiles);
        let mut blocks = finalize(&mut prepared, index, &profiles, reader);
        watch.blocks(&blocks);
        inline::apply(&mut blocks, evidence, &prepared.scripts, prepared.page.size);
        out.push(PageBlocks { size: prepared.page.size, blocks, risk: prepared.risk });
    }
    out
}
