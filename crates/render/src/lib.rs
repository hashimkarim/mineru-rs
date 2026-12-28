//! Writes documents: the port of DocVortex's `render` package.

mod anchors;
mod assets;
pub mod content_list;
pub mod docx;
pub mod epub;
pub mod files;
mod grid;
pub mod html;
mod items;
pub mod latex;
pub mod markdown;
pub mod output;
pub mod pdf;
mod plan;
mod prepared;
pub mod structured;

/// The signs around formulas.
#[derive(Clone, Debug, PartialEq)]
pub struct Delimiters {
    pub display: [String; 2],
    pub inline: [String; 2],
}

impl Default for Delimiters {
    fn default() -> Self {
        Self { display: ["$$".into(), "$$".into()], inline: ["$".into(), "$".into()] }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Text that goes on over pages is joined; headers and footers are left out.
    #[default]
    Default,
    /// Each page by itself, with everything on it.
    Full,
}
