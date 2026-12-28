//! Sets text, tables and formulas on pages and writes them as PDF files, as
//! ReportLab does for DocVortex.

mod canvas;
mod color;
mod display;
mod flow;
mod font;
mod formula;
mod fragment;
mod image;
mod lines;
mod number;
mod paragraph;
mod pdf;
mod story;
mod table;
mod title;
mod truetype;
mod words;

pub use color::Color;
pub use display::Display;
pub use flow::{Body, Content, ENDLESS, Flow, Group, Image, Turned, wrap_all};
pub use font::Font;
pub use formula::Formula;
pub use fragment::{Fragment, Kind, Link, Look, Mark, Picture};
pub use paragraph::{Align, Paragraph, Split, Style};
pub use pdf::{Info, Target};
pub use story::{Placed, Sheet, build, place};
pub use table::{Area, Cell, Frame, Table};
pub use title::Title;

/// The file cannot be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;
