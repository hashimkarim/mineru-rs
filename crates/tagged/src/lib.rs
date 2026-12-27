//! Reads PDFs by the structure that they have themselves, such as those that
//! Word writes: which text is a heading, a list or a table. What the
//! structure leaves out goes the way of all other PDFs. The port of
//! DocVortex's `tagged.py` and the modules around it.

mod analysis;
mod assemble;
pub mod captions;
pub mod frames;
mod lines;
pub mod math;
pub mod order;
pub mod page;
pub mod tree;
pub mod visible;

pub use analysis::{Found, analyze};
pub use assemble::{Assembled, Assembler, Tagged};
