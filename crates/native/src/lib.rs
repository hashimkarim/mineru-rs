//! Finds the blocks of a PDF page from its characters and drawings alone:
//! the port of DocVortex's `analyzers/native/pdf`.

// Tuples keep what belongs to one step of a function together.
#![allow(clippy::type_complexity)]

pub mod geom;
pub mod lines;
pub mod metrics;
pub mod model;
