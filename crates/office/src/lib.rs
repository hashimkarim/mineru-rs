//! Office files, tables and rich text as the blocks of documents: the port of
//! `analyzers/native/{office,csv.py}` of DocVortex.

mod chart;
pub mod csv;
pub mod image;
pub mod package;
pub mod properties;
pub mod rich;
pub mod sheet;
pub mod slides;
pub mod symbols;
pub mod word;

pub use pack::{Error, Result};

/// The blocks of each page, sheet or slide.
pub type Pages = Vec<Vec<blocks::block::Block>>;

fn int(text: &str) -> Option<i64> {
    pyext::strip(text).parse().ok()
}

fn wrong<T>(what: impl Into<String>) -> Result<T> {
    Err(Error::Unusable(what.into()))
}
