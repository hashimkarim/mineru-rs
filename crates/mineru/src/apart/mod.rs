//! Reads files in other processes, one file at a time in each. PDFium can crash,
//! never come to an end or take all memory, and nothing within a process can
//! stop that. So a file that leads to it only ends the process that reads it,
//! and the next file gets a new one.
//!
//! The models stay in the process that started the others, which ask it for
//! what they need: see [`vision::elsewhere`]. Everything else that depends on
//! what is in a file happens in the new process.

pub(crate) mod answers;
mod child;
mod parent;
pub mod pdf;
mod places;
mod system;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use config::LlmAided;
use cores::Content;
use pdfdoc::render::Options as Drawing;
use wire::{Broken, Bytes, Wire, record};

use crate::error::{Error, Result};
use crate::input::Output;
use crate::pdf::{Ocr, Options, Stop};
use crate::selection::Selection;
use crate::shots;

pub use child::work;
pub use parent::{ask, finish};
pub use places::expect;

/// The first argument of a process that reads files.
const COMMAND: &str = "read-apart";

/// What goes over the connection besides questions about models.
mod kind {
    /// To the new process: what it may use and has to do, and then where the
    /// file is or what is in it.
    pub const TASK: u8 = 0;
    pub const FILE: u8 = 1;
    pub const BYTES: u8 = 5;
    /// The answer to a question, or why there is none.
    pub const ANSWER: u8 = 2;
    pub const FAILURE: u8 = 3;
    /// The same, if the large model does not run any more.
    pub const UNAVAILABLE: u8 = 4;
    /// From the new process: the result.
    pub const DONE: u8 = 255;
    /// A message for the log.
    pub const LOG: u8 = 254;
    /// Says from time to time that the process is still there.
    pub const ALIVE: u8 = 253;
}

/// Whether this program has called [`work`], so that it can be started again
/// for a file.
static IS_POSSIBLE: AtomicBool = AtomicBool::new(false);

/// Whether files are to be read in other processes: not in one of these, and
/// not in tests, which are other programs.
pub fn is_possible() -> bool {
    IS_POSSIBLE.load(Ordering::Relaxed)
}

/// What another process is to read. It opens a file itself, so that nobody has
/// it in memory before it is known what it is.
#[derive(Clone, Copy)]
pub enum Held<'a> {
    File(&'a Path),
    Bytes(&'a [u8]),
}

impl Held<'_> {
    /// Its content, for work in this process.
    pub fn content(self) -> Result<Content> {
        match self {
            Self::File(path) => Content::of(path).map_err(|e| Error::failed(format!("{}: {e}", path.display()))),
            Self::Bytes(data) => Ok(data.to_vec().into()),
        }
    }
}

/// What a new process has to do with a file.
pub enum Task {
    /// Convert it: a document, or a file that is written.
    Convert { from: From, options: Box<Options>, to: Option<Output> },
    /// Find out its kind.
    Kind { path: PathBuf },
    /// Find out its kind and what it says about itself.
    Describe { path: PathBuf },
    /// What a PDF says about itself.
    Properties,
    /// Count the pages of a PDF.
    Count,
    /// Divide long pages of a PDF: the new one and its plan, if there are any.
    Divide(paginate::Options),
    /// Make a picture of a page.
    Draw(shots::Spot),
    /// Write a picture in another format.
    Encode(shots::Format),
}

impl Task {
    /// Whether it is done soon and somebody waits for it.
    fn is_small(&self) -> bool {
        !matches!(self, Self::Convert { .. } | Self::Divide(_))
    }
}

/// What is known about a file besides its content.
pub enum From {
    Path(PathBuf),
    Sent { extension: String, page: markup::page::Source },
}

/// What a new process may use.
struct Means {
    cores: usize,
    /// Of memory, in bytes.
    most: u64,
    /// From which rank messages are written.
    level: u8,
}

record! { Means { cores, most, level } }

impl Wire for From {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Path(path) => {
                out.push(0);
                path.put(out);
            }
            Self::Sent { extension, page } => {
                (1u8, extension.clone()).put(out);
                (page.uri.clone(), page.folder.clone(), page.encoding.clone()).put(out);
            }
        }
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        Ok(match from.get::<u8>()? {
            0 => Self::Path(from.get()?),
            _ => {
                let extension = from.get()?;
                let (uri, folder, encoding) = from.get()?;
                Self::Sent { extension, page: markup::page::Source { uri, folder, encoding } }
            }
        })
    }
}

fn put_long(long: &paginate::Options, out: &mut Vec<u8>) {
    let paginate::Options {
        target_ratio,
        dpi,
        max_source_pixels,
        max_analysis_pixels,
        max_candidates,
        max_search_edges,
        max_pages,
        max_page_height,
        is_lossless,
    } = long;
    (*target_ratio, *dpi).put(out);
    [*max_source_pixels, *max_analysis_pixels, *max_candidates, *max_search_edges, *max_pages].put(out);
    (*max_page_height, *is_lossless).put(out);
}

fn get_long(from: &mut Bytes) -> wire::Result<paginate::Options> {
    let (target_ratio, dpi) = from.get()?;
    let [max_source_pixels, max_analysis_pixels, max_candidates, max_search_edges, max_pages] = from.get()?;
    let (max_page_height, is_lossless) = from.get()?;
    Ok(paginate::Options {
        target_ratio,
        dpi,
        max_source_pixels,
        max_analysis_pixels,
        max_candidates,
        max_search_edges,
        max_pages,
        max_page_height,
        is_lossless,
    })
}

impl Wire for Options {
    fn put(&self, out: &mut Vec<u8>) {
        // All but `stop`, which ends the process from outside.
        let Self {
            tier,
            ocr,
            pages,
            least_confidence,
            drawing,
            straightens,
            window,
            long_pages,
            describes_pictures,
            helper,
            stop: _,
        } = self;
        (*tier, String::from(ocr.name()), pages.given().to_owned()).put(out);
        (*least_confidence, drawing.dpi).put(out);
        (drawing.upscale, drawing.longest).put(out);
        (*straightens, *window, *describes_pictures).put(out);
        long_pages.is_some().put(out);
        if let Some(long) = long_pages {
            put_long(long, out);
        }
        // Its JSON leaves the key out.
        let helper = helper.as_ref().and_then(|h| Some((serde_json::to_string(h).ok()?, h.api_key.clone())));
        helper.put(out);
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        let (tier, ocr, pages): (_, String, String) = from.get()?;
        let (least_confidence, dpi) = from.get()?;
        let (upscale, longest) = from.get()?;
        let (straightens, window, describes_pictures) = from.get()?;
        let long_pages = if from.get()? { Some(get_long(from)?) } else { None };
        let helper: Option<(String, String)> = from.get()?;
        let helper = helper.map(|(text, api_key)| {
            serde_json::from_str(&text).map(|known: LlmAided| LlmAided { api_key, ..known }).map_err(|_| Broken)
        });
        Ok(Self {
            tier,
            ocr: Ocr::named(&ocr).ok_or(Broken)?,
            pages: Selection::parse(&pages).map_err(|_| Broken)?,
            least_confidence,
            drawing: Drawing { dpi, upscale, longest },
            straightens,
            window,
            long_pages,
            describes_pictures,
            helper: helper.transpose()?,
            stop: Stop::default(),
        })
    }
}

impl Wire for Task {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Convert { from, options, to } => {
                out.push(0);
                from.put(out);
                options.put(out);
                to.put(out);
            }
            Self::Describe { path } => {
                out.push(1);
                path.put(out);
            }
            Self::Properties => out.push(2),
            Self::Count => out.push(3),
            Self::Divide(long) => {
                out.push(4);
                put_long(long, out);
            }
            Self::Draw(spot) => {
                out.push(5);
                spot.put(out);
            }
            Self::Encode(format) => {
                out.push(6);
                format.put(out);
            }
            Self::Kind { path } => {
                out.push(7);
                path.put(out);
            }
        }
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        Ok(match from.get::<u8>()? {
            0 => Self::Convert { from: from.get()?, options: from.get()?, to: from.get()? },
            1 => Self::Describe { path: from.get()? },
            2 => Self::Properties,
            3 => Self::Count,
            4 => Self::Divide(get_long(from)?),
            5 => Self::Draw(from.get()?),
            6 => Self::Encode(from.get()?),
            7 => Self::Kind { path: from.get()? },
            _ => return Err(Broken),
        })
    }
}

#[cfg(test)]
mod tests {
    use blocks::document::Tier;

    use super::*;

    #[test]
    fn options_come_back() {
        let mut options = Options::new(Tier::Standard);
        options.pages = Selection::parse("2-3,r1").unwrap();
        options.ocr = Ocr::Ocr;
        options.helper = Some(LlmAided { api_key: "secret".into(), ..LlmAided::default() });
        options.long_pages = Some(paginate::Options { max_page_height: Some(99), ..Default::default() });
        options.window = 3;
        let back: Options = wire::value_of(&wire::bytes_of(&options)).unwrap();
        assert_eq!(format!("{back:?}"), format!("{options:?}"));
    }
}
