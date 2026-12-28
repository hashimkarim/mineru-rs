//! HTML and XHTML: the tree of a document and the way from there to blocks.

pub mod anchors;
pub mod encoding;
mod formula;
pub mod html;
pub mod page;
mod project;
mod resources;
mod select;
mod style;
pub mod tree;

pub use project::{Context, Found, Projector};
pub use style::{Look, Stylesheet};

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The document is larger than allowed.
    Limit(String),
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;
