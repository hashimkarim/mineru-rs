//! Reads PDFs by the structure that they have themselves, such as those that
//! Word writes: which text is a heading, a list or a table. What the
//! structure leaves out goes the way of all other PDFs. The port of
//! DocVortex's `tagged.py` and the modules around it.

mod assemble;
mod lines;
pub mod math;
pub mod page;
pub mod tree;

pub use assemble::{Assembled, Assembler, Tagged};
