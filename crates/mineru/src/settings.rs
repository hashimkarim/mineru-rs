//! From MinerU's settings to what the conversion needs.

use std::time::Duration;

use blocks::document::Tier;
use config::{Config, LargeEngine, SmallBackend, Vlm};
use fetch::{Source, Store};
use pyext::log::{self, Logger};
use render::Delimiters;

use crate::error::{Code, Error, Result};
use crate::input;
use crate::models::Models;
use pdfdoc::render::Options as Drawing;

use crate::pdf::Options;

const LOG: Logger = Logger("mineru");

fn usage(message: String) -> Error {
    Error::new(Code::InvalidRequest, message)
}

/// Reads the settings. From then on, messages are written as they say.
pub fn load() -> Result<Config> {
    Ok(load_with_sources()?.config)
}

pub fn load_with_sources() -> Result<config::Loaded> {
    let loaded = config::Loaded::load().map_err(usage)?;
    log::set_level(&loaded.config.log.level.name().to_uppercase());
    Ok(loaded)
}

/// How many pages are in memory together, if a variable says so.
fn window() -> Option<usize> {
    const NAME: &str = "MINERU_PROCESSING_WINDOW_SIZE";
    match pyext::env::number::<i64>(NAME) {
        Ok(size) => size.map(|size| size.max(1) as usize),
        Err(why) => {
            LOG.warning(&format!("{why}; the usual size is used"));
            None
        }
    }
}

pub fn options(config: &Config, tier: Tier) -> Result<Options> {
    let mut options = Options::new(tier);
    // PaddleOCR reads every page as a whole.
    options.long_pages = if tier == Tier::PaddleOcrVl { None } else { input::long_pages()? };
    options.least_confidence = config.flash.layout_confidence_threshold;
    options.straightens = config.model.page_rectification;
    options.drawing = Drawing::from_environment();
    let helper = &config.llm_aided;
    if helper.features.title_leveling || helper.features.cross_page_table_cell_merge {
        options.helper = Some(helper.clone());
    }
    if let Some(size) = window() {
        options.window = size;
    }
    Ok(options)
}

pub fn delimiters(config: &Config) -> Delimiters {
    let marks = &config.render.latex_delimiters;
    let pair = |mark: &config::Delimiter| [mark.left.clone(), mark.right.clone()];
    Delimiters { display: pair(&marks.display), inline: pair(&marks.inline) }
}

/// The server for the large model, if there is one.
fn server(vlm: &Vlm) -> Result<Option<vlm::Remote>> {
    vlm.check_environment().map_err(usage)?;
    let given = |text: &String| Some(text.clone()).filter(|text| !text.is_empty());
    Ok(given(&vlm.server_url).map(|url| vlm::Remote {
        url,
        key: given(&vlm.api_key),
        model: given(&vlm.model),
        timeout: Duration::from_secs(vlm.http_timeout.into()),
        most: vlm.max_concurrency as usize,
    }))
}

pub fn models(config: &Config, tier: Tier) -> Result<Models> {
    let model = &config.model;
    if model.small_backend == SmallBackend::Torch {
        return Err(usage("model.small_backend 'torch' is not supported; use onnx".into()));
    }
    let server = server(&model.vlm)?;
    let is_large = matches!(tier, Tier::Standard | Tier::Advanced);
    if is_large && server.is_none() && !matches!(model.vlm.engine, LargeEngine::Auto | LargeEngine::LlamaCpp) {
        let name = model.vlm.engine.name();
        return Err(usage(format!("model.vlm.engine '{name}' is not supported; use llama-cpp or a server")));
    }
    if tier == Tier::PaddleOcrVl {
        // The server in the settings has another model.
        return Ok(Models::new(store(config)).with_card());
    }
    Ok(Models::new(store(config)).with_server(server).with_card())
}

/// Where the models are, and where they come from.
pub fn store(config: &Config) -> Store {
    let source = Source::named(&config.model.source).unwrap_or_else(|| {
        LOG.warning(&format!("Unsupported model source '{}'; falling back to auto.", config.model.source));
        Source::Auto
    });
    Store { folder: config::expand(&config.model.base_dir), source }
}
