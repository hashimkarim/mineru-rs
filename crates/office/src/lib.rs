//! Office files, tables and rich text as the blocks of documents: the port of
//! `analyzers/native/{office,csv.py}` of DocVortex.

mod chart;
pub mod csv;
pub mod doc;
mod grid;
pub mod image;
mod legacy;
mod markers;
mod nest;
pub mod odf;
pub mod package;
pub mod ppt;
pub mod properties;
pub mod rich;
pub mod rtf;
pub mod sheet;
pub mod slides;
pub mod symbols;
pub mod word;
pub mod xls;
pub mod xlsx;

pub use pack::{Error, Result};

/// The blocks of each page, sheet or slide.
pub type Pages = Vec<Vec<blocks::block::Block>>;

fn int(text: &str) -> Option<i64> {
    pyext::strip(text).parse().ok()
}

fn wrong<T>(what: impl Into<String>) -> Result<T> {
    Err(Error::Unusable(what.into()))
}

/// A formula as LaTeX.
pub(crate) fn latex(node: xml::tree::Node) -> Option<String> {
    let math = if node.is(equations::OMML, "oMath") { node } else { node.find(equations::OMML, "oMath")? };
    let latex = equations::omml(math)?;
    Some(pyext::strip(&latex).to_string()).filter(|latex| !latex.is_empty())
}

/// All formulas below an element.
pub(crate) fn formulas_of(shape: xml::tree::Node) -> Vec<String> {
    shape.below().filter(|node| node.is(equations::OMML, "oMath")).filter_map(latex).collect()
}
