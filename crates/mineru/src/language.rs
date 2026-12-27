//! Names the language of code that the file does not name.

use std::sync::OnceLock;

use pyext::log::Logger;
use vision::language::{Model, UNKNOWN};

const LOG: Logger = Logger("mineru");

/// The model is loaded for the first piece of code.
#[derive(Default)]
pub struct Guesser(OnceLock<Option<Model>>);

impl Guesser {
    pub fn guess(&self, code: &str) -> String {
        let warn = |e: &vision::Error| LOG.warning(&format!("the language of code stays unknown: {e}"));
        let model = self.0.get_or_init(|| Model::open().inspect_err(warn).ok());
        let name = model.as_ref().and_then(|model| model.read(code).inspect_err(warn).ok());
        name.unwrap_or(UNKNOWN).into()
    }
}
