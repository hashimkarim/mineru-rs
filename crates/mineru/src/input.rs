//! From a file of any kind to what the steps for its kind read: the port of
//! `_prepare_input` in `parser/mineru_parser.py` and of `parser/pagination.py`.

use std::path::Path;

use blocks::block::Block;
use blocks::document::{Divided, Document, Properties, TextSource, Tier};
use blocks::span::{Span, Styles};
use markup::page;
use pack::Zip;
use pack::ole::Ole;
use paginate::image::{Prepared, single_page};

use crate::apart::{self, Task};
use crate::detect;
use crate::error::{Code, Error, Result};
use crate::models::Models;
use crate::pdf::{self, Options, Stop};

impl From<paginate::Error> for Error {
    fn from(e: paginate::Error) -> Self {
        match e {
            paginate::Error::Limit(why) => Self::new(Code::ResourceLimit, why),
            paginate::Error::Invalid(why) => Self::failed(why),
        }
    }
}

/// How long pages are divided, from the environment. `None` if they are not.
pub fn long_pages() -> Result<Option<paginate::Options>> {
    let mode = pyext::env::var("MINERU_LONG_PAGE_PAGINATION").unwrap_or_else(|| "auto".into());
    match mode.trim().to_lowercase().as_str() {
        "none" | "off" | "0" | "false" => return Ok(None),
        "auto" | "on" | "1" | "true" | "yes" => {}
        _ => return Err(Error::failed(format!("Invalid MINERU_LONG_PAGE_PAGINATION: {mode:?}"))),
    }
    let mut options = paginate::Options::default();
    if let Some(height) = pyext::env::number("MINERU_LONG_PAGE_MAX_HEIGHT_PX").map_err(Error::failed)? {
        if height < 64 {
            return Err(Error::failed("MINERU_LONG_PAGE_MAX_HEIGHT_PX must be an integer >= 64"));
        }
        options.max_page_height = Some(height);
    }
    Ok(Some(options))
}

fn convert_image(data: &[u8], models: &Models, options: &Options) -> Result<Document> {
    let Prepared { pages, plan } = match &options.long_pages {
        Some(long) => paginate::prepare_image(data, long)?,
        None => single_page(data)?,
    };
    if !options.pages.is_empty() {
        return Err(Error::new(Code::PageRangeInvalid, "pages can only be chosen from PDF files"));
    }
    let pdf = pages.to_pdf();
    drop(pages);
    let plan = plan.map(|plan| (plan.page_count(), plan.to_json()));
    let divided = plan
        .as_ref()
        .filter(|(count, _)| *count > 1)
        .map(|(_, plan)| Divided { pdf: pdf.as_slice().into(), plan: plan.to_string() });
    // The picture is divided by now, or it is one with frames, which stays whole.
    let options = Options { long_pages: None, ..options.clone() };
    let mut out = pdf::convert_with(pdf, Properties::default(), models, &options)?;
    out.image_plan = plan.filter(|_| divided.is_none()).map(|(_, plan)| plan);
    out.divided = divided;
    Ok(out)
}

/// Extensions of the pictures that can be converted.
pub const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "jp2"];

/// Those of the files that only have one way to be read.
pub const FLASH_ONLY: &[&str] = &[
    "csv", "doc", "docx", "epub", "htm", "html", "mht", "mhtml", "odp", "ods", "odt", "ofd", "ppt", "pptx", "rtf",
    "shtml", "tsv", "xls", "xlsx",
];

/// Whether files with this extension, in lower case, can be converted.
pub fn is_convertible(extension: &str) -> bool {
    extension == "pdf" || PICTURES.contains(&extension) || FLASH_ONLY.contains(&extension)
}

/// Formats without pages of a fixed size, which only have one way to be read.
const PLAIN: &[&str] = &[
    "csv", "doc", "docx", "epub", "html", "mhtml", "odp", "ods", "odt", "ofd", "ppt", "pptx", "rtf", "tsv", "xls",
    "xlsx",
];

fn open_document(kind: &str) -> std::result::Result<office::odf::Suffix, pack::Error> {
    office::odf::Suffix::named(kind).ok_or_else(|| pack::Error::Unusable(format!("{kind} is no OpenDocument file")))
}

/// What a file says about itself.
fn read_properties(data: &[u8], kind: &str) -> std::result::Result<Properties, pack::Error> {
    match kind {
        "docx" | "pptx" | "xlsx" => office::properties::of_package(&Zip::open(data)?, kind),
        "odt" | "ods" | "odp" => office::odf::properties(data, open_document(kind)?),
        "ofd" => ofd::properties(data),
        "rtf" => office::rtf::properties(data),
        "doc" | "ppt" | "xls" => office::properties::of_compound(&Ole::open(data)?, kind),
        _ => Ok(Properties { page_count: Some(1), page_count_kind: Some("logical"), ..Properties::default() }),
    }
}

/// The same. Damage there does not keep a file from being read.
fn properties(data: &[u8], kind: &str) -> Result<Properties> {
    match read_properties(data, kind) {
        Err(e @ pack::Error::Limit(_)) => Err(e.into()),
        Err(e) => {
            pyext::log::Logger("mineru").warning(&format!("the properties of the file cannot be read: {e}"));
            Ok(Properties::default())
        }
        Ok(properties) => Ok(properties),
    }
}

/// The largest file whose properties are read, other than packages of Office.
const MOST_DESCRIBED: usize = 512 << 20;

/// The kind of a file, and what it says about itself.
pub fn describe(data: Vec<u8>, path: &Path, models: &Models) -> Result<(String, Properties)> {
    if apart::is_possible() {
        return apart::ask(&Task::Describe { path: path.into() }, &data, Some(models), &Stop::default());
    }
    describe_here(data, path, models)
}

pub(crate) fn describe_here(data: Vec<u8>, path: &Path, models: &Models) -> Result<(String, Properties)> {
    let run = std::panic::AssertUnwindSafe(|| describe_known(data, path, models));
    std::panic::catch_unwind(run).unwrap_or_else(|_| Err(Error::failed("the file led to an internal error")))
}

/// The kind of a file, named by its usual extension.
pub fn kind(data: &[u8], path: &Path, models: &Models) -> Result<String> {
    let run =
        std::panic::AssertUnwindSafe(|| detect::kind(data, &split_name(path).1.to_lowercase(), &models.languages));
    std::panic::catch_unwind(run).unwrap_or_else(|_| Err(Error::failed("the file led to an internal error")))
}

/// Whether a kind is one of pictures.
pub fn is_picture(kind: &str) -> bool {
    detect::is_image(kind)
}

fn describe_known(data: Vec<u8>, path: &Path, models: &Models) -> Result<(String, Properties)> {
    let extension = split_name(path).1.to_lowercase();
    let is_office = |kind: &str| ["docx", "pptx", "xlsx"].contains(&kind);
    let kind = if is_office(&extension) { extension } else { detect::kind(&data, &extension, &models.languages)? };
    if !is_office(&kind) && data.len() > MOST_DESCRIBED {
        return Err(Error::new(Code::ResourceLimit, "the file is too large to read its properties"));
    }
    let properties = match &*kind {
        "pdf" => crate::properties::read(&pdfdoc::Document::open(data.into())?),
        "html" => {
            let source = page::Source::file(path).map_err(|e| Error::failed(format!("{}: {e}", path.display())))?;
            page::describe(&data, &source)?
        }
        "mhtml" => markup::mhtml::describe(&data)?,
        "epub" => markup::epub::describe(&data)?,
        kind if PLAIN.contains(&kind) => read_properties(&data, kind)?,
        _ => return Err(Error::new(Code::FileTypeUnsupported, format!("Unsupported file type: {kind}"))),
    };
    Ok((kind, properties))
}

/// Whether text is raised and lowered at once, which Python refuses.
fn has_wrong_styles(block: &Block) -> bool {
    fn is_wrong(span: &Span) -> bool {
        match span {
            Span::Text { styles, .. } => styles.has(Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT)),
            Span::Link { content, .. } => content.iter().any(is_wrong),
            Span::Equation { .. } | Span::Code { .. } => false,
        }
    }
    block.spans().iter().any(is_wrong) || block.children().iter().any(has_wrong_styles)
}

fn convert_plain(
    data: &[u8],
    origin: Origin,
    kind: &'static str,
    models: &Models,
    options: &Options,
) -> Result<Document> {
    if !options.pages.is_empty() {
        return Err(Error::new(Code::PageRangeInvalid, "pages can only be chosen from PDF files"));
    }
    let (properties, pages) = match kind {
        "csv" | "tsv" => (properties(data, kind)?, office::csv::convert(data, kind == "tsv")?),
        "doc" => (properties(data, kind)?, office::doc::convert(data)?),
        "docx" => (properties(data, kind)?, office::word::convert(data)?),
        "ppt" => (properties(data, kind)?, office::ppt::convert(data)?),
        "pptx" => (properties(data, kind)?, office::slides::convert(data)?),
        "xlsx" => (properties(data, kind)?, office::xlsx::convert(data)?),
        "rtf" => (properties(data, kind)?, office::rtf::convert(data)?),
        "xls" => (properties(data, kind)?, office::xls::convert(data)?),
        "ofd" => (properties(data, kind)?, ofd::convert(data)?),
        "odt" | "ods" | "odp" => (properties(data, kind)?, office::odf::convert(data, open_document(kind)?)?),
        "html" => {
            let source = match origin {
                Origin::Path(path) => {
                    page::Source::file(path).map_err(|e| Error::failed(format!("{}: {e}", path.display())))?
                }
                Origin::Sent { page, .. } => page.clone(),
            };
            let (properties, blocks) = page::convert(data, &source)?;
            (properties, vec![blocks])
        }
        "mhtml" => {
            let (properties, blocks) = markup::mhtml::convert(data)?;
            (properties, vec![blocks])
        }
        "epub" => markup::epub::convert(data)?,
        _ => return Err(Error::failed(format!("Unsupported file type: {kind}"))),
    };
    if pages.iter().flatten().any(has_wrong_styles) {
        return Err(Error::failed("text cannot be both superscript and subscript"));
    }
    let pages = pages.into_iter().enumerate().collect();
    Ok(Document {
        suffix: kind,
        properties,
        tier: Tier::Flash,
        source: TextSource::Txt,
        layout: None,
        transforms: Vec::new(),
        pages: blocks::post::pages(pages, &|code| models.languages.guess(code)),
        is_full: true,
        image_plan: None,
        divided: None,
    })
}

/// The name without its extension and the extension, as Python splits them.
pub fn split_name(path: &Path) -> (String, String) {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match name.rfind('.') {
        Some(at) if at > 0 && at + 1 < name.len() => (name[..at].into(), name[at + 1..].into()),
        _ => (name, String::new()),
    }
}

/// Where a file is from.
#[derive(Clone, Copy)]
pub enum Origin<'a> {
    /// Its name helps to tell its kind, and a page may use files next to it.
    Path(&'a Path),
    /// Only its extension, in lower case, and what is known if it is a page.
    Sent { extension: &'a str, page: &'a page::Source },
}

/// Converts a file with this content.
pub fn convert(data: Vec<u8>, path: &Path, models: &Models, options: &Options) -> Result<Document> {
    convert_from(data, Origin::Path(path), models, options)
}

pub fn convert_from(data: Vec<u8>, origin: Origin, models: &Models, options: &Options) -> Result<Document> {
    if apart::is_possible() {
        let from = match origin {
            Origin::Path(path) => apart::From::Path(path.into()),
            Origin::Sent { extension, page } => apart::From::Sent { extension: extension.into(), page: page.clone() },
        };
        let task = Task::Convert { from, options: options.clone().into() };
        return apart::ask(&task, &data, Some(models), &options.stop);
    }
    convert_here(data, origin, models, options)
}

/// The same in this process.
pub(crate) fn convert_here(data: Vec<u8>, origin: Origin, models: &Models, options: &Options) -> Result<Document> {
    // A fault in the port ends with this file. Nothing that the closure uses
    // is changed half-way: the models are only read.
    let run = std::panic::AssertUnwindSafe(|| convert_known(data, origin, models, options));
    std::panic::catch_unwind(run).unwrap_or_else(|_| Err(Error::failed("the file led to an internal error")))
}

fn convert_known(data: Vec<u8>, origin: Origin, models: &Models, options: &Options) -> Result<Document> {
    let extension = match origin {
        Origin::Path(path) => split_name(path).1.to_lowercase(),
        Origin::Sent { extension, .. } => extension.into(),
    };
    let kind = detect::kind(&data, &extension, &models.languages)?;
    if detect::is_image(&kind) {
        convert_image(&data, models, options)
    } else if kind == "pdf" {
        pdf::convert(data, models, options)
    } else if let Some(kind) = PLAIN.iter().find(|known| **known == kind) {
        convert_plain(&data, origin, kind, models, options)
    } else {
        Err(Error::new(Code::FileTypeUnsupported, format!("Unsupported file type: {kind}")))
    }
}
