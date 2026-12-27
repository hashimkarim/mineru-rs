//! The models that look at pages: layout, text, formulas, tables and the
//! language of code. They run on the processor with ONNX Runtime.

pub mod layout;
mod session;

pub use session::{Input, Outputs, Session, Tensor, disable_telemetry, with_threads};

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
