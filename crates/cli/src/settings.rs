//! From MinerU's settings to what the conversion needs.

use std::time::Duration;

use blocks::document::Tier;
use config::{Config, Device, LargeEngine, SmallBackend, Vlm};
use mineru::error::Result;
use mineru::input;
use mineru::models::Models;
use mineru::pdf::Options;
use pyext::log::{self, Logger};
use render::Delimiters;

use crate::usage;

const LOG: Logger = Logger("mineru");

pub fn log(config: &Config) {
    log::set_level(&config.log.level.name().to_uppercase());
}

pub fn options(config: &Config, tier: Tier) -> Result<Options> {
    let mut options = Options::new(tier);
    options.long_pages = input::long_pages()?;
    options.least_confidence = config.flash.layout_confidence_threshold;
    options.straightens = config.model.page_rectification;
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
    if model.onnx_device == Device::Gpu {
        LOG.warning("model.onnx_device is gpu, but the small models only run on the processor");
    }
    let server = server(&model.vlm)?;
    let is_large = matches!(tier, Tier::Standard | Tier::Advanced);
    if is_large && server.is_none() && !matches!(model.vlm.engine, LargeEngine::Auto | LargeEngine::LlamaCpp) {
        let name = model.vlm.engine.name();
        return Err(usage(format!("model.vlm.engine '{name}' is not supported; use llama-cpp or a server")));
    }
    let folder = config::expand(&model.base_dir).join("MinerU-4.5_models_onnx");
    Ok(Models::new(folder).with_server(server))
}
