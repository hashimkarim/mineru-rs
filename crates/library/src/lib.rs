//! The document library: the files of some folders, their contents and a
//! search index. The port of `mineru/doclib` without its server.

pub mod batches;
pub mod cleanup;
pub mod compact;
pub mod endpoint;
pub mod fault;
pub mod files;
pub mod index;
pub mod kinds;
pub mod lists;
pub mod locator;
pub mod names;
pub mod pages;
pub mod place;
pub mod plan;
pub mod queue;
pub mod read;
pub mod rows;
pub mod run;
pub mod scan;
pub mod search;
pub mod servers;
pub mod settings;
pub mod snapshot;
pub mod store;
pub mod usage;
pub mod watch;
pub mod watches;
pub mod words;
pub mod work;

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
