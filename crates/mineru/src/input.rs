//! From a file of any kind to what the steps for its kind read: the port of
//! `_prepare_input` in `parser/mineru_parser.py` and of `parser/pagination.py`.

use blocks::document::{Divided, Document, Properties};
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

/// Converts a file. `extension` is that of its name.
pub fn convert(data: Vec<u8>, extension: &str, models: &Models, options: &Options) -> Result<Document> {
    let kind = detect::kind(&data, &extension.to_lowercase(), &models.languages)?;
    if detect::is_image(&kind) {
        convert_image(&data, models, options)
    } else if kind == "pdf" {
        pdf::convert(data, models, options)
    } else {
        Err(Error::new(Code::FileTypeUnsupported, format!("Unsupported file type: {kind}")))
    }
}
