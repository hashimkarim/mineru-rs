//! The models that look at pages: layout, text, formulas, tables and the
//! language of code. They run with ONNX Runtime on the processor, and those that
//! gain from it on a graphics card.

pub mod bent;
pub mod card;
pub mod detect;
pub mod elsewhere;
pub mod formula;
pub mod language;
pub mod layout;
mod proto;
pub mod sample;
mod session;
pub mod shapes;
pub mod text;
mod weights;

pub use session::{Bound, Input, Outputs, Session, Tensor, prepare, spread, spread_pairs, with_threads};

const LOG: pyext::log::Logger = pyext::log::Logger("vision");

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
