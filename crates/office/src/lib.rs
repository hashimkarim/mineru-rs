//! Office files, tables and rich text as the blocks of documents: the port of
//! `analyzers/native/{office,csv.py}` of DocVortex.

pub mod csv;
pub mod properties;

pub use pack::{Error, Result};

/// The blocks of each page, sheet or slide.
pub type Pages = Vec<Vec<blocks::block::Block>>;
