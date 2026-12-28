//! Sets text, tables and formulas on pages and writes them as PDF files, as
//! ReportLab does for DocVortex.

mod canvas;
mod color;
mod font;
mod formula;
mod fragment;
mod image;
mod lines;
mod number;
mod paragraph;
mod pdf;
mod truetype;
mod words;

pub use color::Color;
pub use font::Font;
pub use formula::Formula;
pub use fragment::{Fragment, Kind, Link, Look, Mark, Picture};
pub use paragraph::{Align, Paragraph, Split, Style};
pub use pdf::{Info, Target};

/// The file cannot be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;
