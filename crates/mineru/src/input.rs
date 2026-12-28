//! From a file of any kind to what the steps for its kind read: the port of
//! `_prepare_input` in `parser/mineru_parser.py` and of `parser/pagination.py`.

use blocks::document::{Divided, Document, Properties, TextSource, Tier};
use pack::Zip;
use pack::ole::Ole;
use paginate::image::{Prepared, single_page};

use crate::detect;
use crate::error::{Code, Error, Result};
use crate::models::Models;
use crate::pdf::{self, Options};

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
    let mut out = pdf::convert_with(pdf, Properties::default(), models, options)?;
    out.image_plan = plan.filter(|_| divided.is_none()).map(|(_, plan)| plan);
    out.divided = divided;
    Ok(out)
}

/// Formats without pages of a fixed size, which only have one way to be read.
const PLAIN: &[&str] = &["csv", "tsv"];

/// What a file says about itself. Damage there does not keep it from being
/// read.
fn properties(data: &[u8], kind: &str) -> Result<Properties> {
    let read = || match kind {
        "docx" | "pptx" | "xlsx" => office::properties::of_package(&Zip::open(data)?, kind),
        "doc" | "ppt" | "xls" => office::properties::of_compound(&Ole::open(data)?, kind),
        _ => Ok(Properties { page_count: Some(1), page_count_kind: Some("logical"), ..Properties::default() }),
    };
    match read() {
        Err(e @ pack::Error::Limit(_)) => Err(e.into()),
        Err(e) => {
            pyext::log::Logger("mineru").warning(&format!("the properties of the file cannot be read: {e}"));
            Ok(Properties::default())
        }
        Ok(properties) => Ok(properties),
    }
}

fn convert_plain(data: &[u8], kind: &'static str, models: &Models, options: &Options) -> Result<Document> {
    if !options.pages.is_empty() {
        return Err(Error::new(Code::PageRangeInvalid, "pages can only be chosen from PDF files"));
    }
    let properties = properties(data, kind)?;
    let pages = match kind {
        "csv" | "tsv" => office::csv::convert(data, kind == "tsv")?,
        _ => return Err(Error::failed(format!("Unsupported file type: {kind}"))),
    };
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

/// Converts a file. `extension` is that of its name.
pub fn convert(data: Vec<u8>, extension: &str, models: &Models, options: &Options) -> Result<Document> {
    let kind = detect::kind(&data, &extension.to_lowercase(), &models.languages)?;
    if detect::is_image(&kind) {
        convert_image(&data, models, options)
    } else if kind == "pdf" {
        pdf::convert(data, models, options)
    } else if let Some(kind) = PLAIN.iter().find(|known| **known == kind) {
        convert_plain(&data, kind, models, options)
    } else {
        Err(Error::new(Code::FileTypeUnsupported, format!("Unsupported file type: {kind}")))
    }
}
