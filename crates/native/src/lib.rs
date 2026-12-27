//! Finds the blocks of a PDF page from its characters and drawings alone:
//! the port of DocVortex's `analyzers/native/pdf`.

// Tuples keep what belongs to one step of a function together.
#![allow(clippy::type_complexity)]

pub mod algorithm;
pub mod annotations;
pub mod block;
pub mod captions;
pub mod code;
pub mod collect;
pub mod drop_caps;
pub mod evidence;
pub mod finalize;
pub mod forms;
pub mod formulas;
pub mod geom;
pub mod glyphs;
pub mod graphics;
pub mod index;
pub mod inline;
pub mod join;
pub mod lanes;
pub mod layout;
pub mod lines;
pub mod lists;
pub mod marginals;
pub mod merging;
pub mod metrics;
pub mod model;
pub mod noise;
pub mod order;
pub mod output;
pub mod overlays;
pub mod page;
pub mod paragraphs;
pub mod pipeline;
pub mod prepare;
pub mod prepared;
pub mod rasters;
pub mod recover;
pub mod references;
pub mod repair;
pub mod risk;
pub mod roles;
pub mod scripts;
pub mod source;
pub mod spatial;
pub mod tables;
pub mod text;
pub mod titles;
pub mod watermarks;
