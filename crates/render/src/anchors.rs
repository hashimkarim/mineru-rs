//! The names by which links find blocks: the port of
//! `render/_internal/common/anchors.py`.

use blocks::block::{Block, Kind};
use blocks::post::Page;

/// The name of a block, if it has one and shows any text.
pub fn anchor(block: &Block) -> Option<&str> {
    let name = pyext::strip(block.anchor.as_deref()?);
    (!name.is_empty() && !pyext::strip(&block.plain()).is_empty()).then_some(name)
}

pub fn is_annotation(kind: Kind) -> bool {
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

/// All names that links can lead to, in the order of the document. A name can
/// be there twice.
pub fn all(pages: &[Page]) -> Vec<&str> {
    let mut names = Vec::new();
    for block in pages.iter().flat_map(|page| &page.blocks) {
        match block.kind {
            Kind::Text | Kind::DocTitle | Kind::ParagraphTitle | Kind::PageFootnote => names.extend(anchor(block)),
            _ if block.kind.parts().is_some() => {
                names.extend(block.children().iter().filter(|c| is_annotation(c.kind)).filter_map(anchor));
            }
            _ => {}
        }
    }
    names
}
