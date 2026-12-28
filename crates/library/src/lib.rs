//! The document library: the files of some folders, their contents and a
//! search index. The port of `mineru/doclib` without its server.

pub mod batches;
pub mod fault;
pub mod files;
pub mod index;
pub mod kinds;
pub mod names;
pub mod pages;
pub mod place;
pub mod plan;
pub mod queue;
pub mod rows;
pub mod run;
pub mod scan;
pub mod servers;
pub mod settings;
pub mod store;
pub mod watches;
pub mod words;

use mineru::models::Models;
use mineru::pdf::{Options, Stop};
use render::Delimiters;

use batches::Batches;
use servers::Servers;
use store::Store;

pub struct Library {
    pub store: Store,
    pub batches: Batches,
    pub servers: Servers,
    pub models: Models,
    pub delimiters: Delimiters,
    /// How files are read here.
    pub options: Options,
    /// Asked if all work is to end.
    pub stop: Stop,
    /// After so many milliseconds the work of others is taken over.
    pub scan_timeout: i64,
    pub ingest_timeout: i64,
    pub parse_timeout: i64,
}
