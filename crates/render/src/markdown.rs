//! Markdown: the port of `render/_internal/markdown`.

mod blocks;
pub(crate) mod escape;
pub(crate) mod inline;
mod table;

use std::collections::HashSet;

use ::blocks::block::{Block, Kind};
use ::blocks::post::Page;

use crate::plan::{Planned, plan};
use crate::{Delimiters, Mode};

/// Writes the picture of a block in its own way.
pub type WritePicture<'a> = &'a dyn Fn(&Block) -> String;

#[derive(Clone, Default)]
pub struct Options<'a> {
    pub mode: Mode,
    pub delimiters: Delimiters,
    /// Stands before the paths of pictures.
    pub base: String,
    pub picture: Option<WritePicture<'a>>,
}

pub fn render(pages: &[Page], options: &Options) -> String {
    let mut writer = blocks::Writer { options, targets: Some(targets(pages)), written: HashSet::new() };
    let pages: Vec<String> = plan(pages, options.mode)
        .iter()
        .map(|page| {
            let shown = page
                .iter()
                .filter(|p| !p.is_removed && !(options.mode == Mode::Default && p.block.kind.is_auxiliary()));
            let texts = shown.map(|planned| writer.block(planned)).filter(|text| !pyext::strip(text).is_empty());
            texts.map(|text| text.trim_matches('\n').to_string()).collect::<Vec<_>>().join("\n\n")
        })
        .collect();
    match options.mode {
        Mode::Full => pages.join("\n\n---\n\n"),
        Mode::Default => pages.into_iter().filter(|page| !page.is_empty()).collect::<Vec<_>>().join("\n\n"),
    }
}

/// One block by itself, whether or not text goes on from it.
pub(crate) fn single(block: &Block, options: &Options) -> String {
    alone(options).block(&Planned::new(0, block))
}

/// What a figure, table, chart or listing says, without its picture.
pub(crate) fn body(block: &Block, options: &Options) -> String {
    block.body().map(|body| alone(options).reading(block, body)).unwrap_or_default()
}

fn alone<'a>(options: &'a Options) -> blocks::Writer<'a> {
    blocks::Writer { options, targets: None, written: HashSet::new() }
}

/// The name by which links find a block, if it shows any text.
fn anchor(block: &Block) -> Option<&str> {
    let name = pyext::strip(block.anchor.as_deref()?);
    (!name.is_empty() && !pyext::strip(&block.plain()).is_empty()).then_some(name)
}

fn is_annotation(kind: Kind) -> bool {
    use Kind::*;
    matches!(
        kind,
        ImageCaption
            | ImageFootnote
            | TableCaption
            | TableFootnote
            | ChartCaption
            | ChartFootnote
            | CodeCaption
            | CodeFootnote
    )
}

/// All names that links can lead to.
fn targets(pages: &[Page]) -> HashSet<String> {
    let mut names = HashSet::new();
    for block in pages.iter().flat_map(|page| &page.blocks) {
        match block.kind {
            Kind::Text | Kind::DocTitle | Kind::ParagraphTitle | Kind::PageFootnote => names.extend(anchor(block)),
            Kind::Image | Kind::Table | Kind::Chart | Kind::Code => {
                names.extend(block.children().iter().filter(|c| is_annotation(c.kind)).filter_map(anchor));
            }
            _ => {}
        }
    }
    names.into_iter().map(str::to_string).collect()
}
