//! The models that look at pages: layout, text, formulas, tables and the
//! language of code. They run on the processor with ONNX Runtime.

pub mod bent;
pub mod detect;
pub mod formula;
pub mod language;
pub mod layout;
mod proto;
pub mod sample;
mod session;
pub mod shapes;
pub mod text;
mod weights;

pub use session::{Bound, Input, Outputs, Session, Tensor, prepare, spread, with_threads};

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
