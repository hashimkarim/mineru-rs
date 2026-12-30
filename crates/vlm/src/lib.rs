//! The model that reads parts of pages, and whole pages: what it is asked,
//! and what its answers mean. The port of `mineru_vl_utils`.

mod clean;
mod client;
mod code;
pub mod gguf;
pub mod layout;
mod local;
mod reader;
mod tables;

use blocks::block::{BBox, Kind};

pub use client::{Client, PADDLE_TOKENS, Remote};
pub use code::write as write_code;
pub use local::{Local, PAUSES, Place, Setup, Style, Unavailable, program};
pub use reader::{Ask, Engine, Error, Reader, Request, Result, Task};

/// A part of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: Kind,
    pub bbox: BBox,
    /// How far it is turned, if that is known.
    pub angle: Option<i32>,
    pub content: Option<String>,
    /// Whether its text goes on that of the block before it.
    pub merges: bool,
    pub sub_type: Option<String>,
    /// A number of the caller's.
    pub number: Option<usize>,
    /// Whether it is a picture that went into a table.
    is_absorbed: bool,
    tokens: Vec<tables::Token>,
}

impl Block {
    pub fn new(kind: Kind, bbox: BBox) -> Self {
        Self {
            kind,
            bbox,
            angle: None,
            content: None,
            merges: false,
            sub_type: None,
            number: None,
            is_absorbed: false,
            tokens: Vec::new(),
        }
    }
}
