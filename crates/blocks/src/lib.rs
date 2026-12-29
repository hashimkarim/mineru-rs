//! What all steps share: blocks, the pieces of their text, tables, and the
//! step from the blocks that were found to those of the document.

pub mod block;
pub mod document;
pub mod normalize;
pub mod post;
pub mod read;
pub mod span;
pub mod table;
pub mod text;
mod wire;
