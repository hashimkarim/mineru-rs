//! Divides long pages into pages of a usual height, and makes PDF files of
//! pictures: the port of DocVortex's `document/image_pagination.py`,
//! `_wide_folds.py` and `_streaming_png.py`. DocVortex's own Rust code finds
//! the places to cut.

mod content;
mod document;
mod folds;
pub mod image;
pub mod plan;
mod png_rows;
mod protect;
mod single;
mod stop;
mod streams;
mod vector;

pub use document::{Chosen, Division, divide_long_pages};
pub use image::{Prepared, prepare_image};
pub use plan::{Options, Plan};
pub use single::read_single_picture;

#[derive(Debug)]
pub enum Error {
    /// The input needs more than the limits allow.
    Limit(String),
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let (Error::Limit(why) | Error::Invalid(why)) = self;
        f.write_str(why)
    }
}

impl std::error::Error for Error {}

fn limit<T>(why: &str) -> Result<T> {
    Err(Error::Limit(why.into()))
}

fn invalid<T>(why: &str) -> Result<T> {
    Err(Error::Invalid(why.into()))
}

/// The text of a page. Flaws that only matter for it leave the file as good as
/// it was: what is written anew does not depend on them.
fn read_text(document: &pdfdoc::Document, index: usize) -> pdfium::Result<Option<pdfdoc::text::PageText>> {
    match document.file() {
        Some(file) => file.leniently(|_| document.read_all_text(index)),
        None => document.read_all_text(index),
    }
}
