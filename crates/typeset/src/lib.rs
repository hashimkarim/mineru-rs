//! Sets text, tables and formulas on pages and writes them as PDF files, as
//! ReportLab does for DocVortex.

mod canvas;
mod color;
mod font;
mod formula;
mod image;
mod number;
mod pdf;
mod truetype;

pub use color::Color;
pub use font::Font;
pub use formula::Formula;
pub use pdf::{Info, Target};
