//! The models of a run. They are loaded when something needs them and stay
//! for all files.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::apart::answers;
use crate::device;
use fetch::{LARGE, LARGE_FILES, PADDLE, PADDLE_FILES, Repo, SMALL, Store};
use imgops::Rgb;
use vision::card::Card;
use vision::layout::Answer;
use vision::{Result, detect, formula, layout, text};

use crate::language::Guesser;

/// The models, which are fetched if they are not here.
pub struct Models {
    store: Store,
    layout: OnceLock<layout::Model>,
    lines: OnceLock<detect::Model>,
    cells: OnceLock<detect::Model>,
    seals: OnceLock<detect::Model>,
    text: OnceLock<text::Model>,
    formulas: OnceLock<formula::Model>,
    tables: OnceLock<tables::Models>,
    reader: OnceLock<vlm::Reader>,
    /// PaddleOCR-VL.
    paddle: OnceLock<Box<dyn vlm::Engine>>,
    /// What finds regions for it, if not the layout model.
    finder: Option<Finder>,
    /// Where the large model is, if not here.
    server: Option<vlm::Remote>,
    /// Whether they may run on a graphics card.
    uses_card: bool,
    pub languages: Guesser,
}

/// Stands in for the layout model.
pub type Finder = Box<dyn Fn(&Rgb) -> vision::Result<Answer> + Send + Sync>;

impl Models {
    pub fn new(store: Store) -> Self {
        Self {
            store,
            layout: OnceLock::new(),
            lines: OnceLock::new(),
            cells: OnceLock::new(),
            seals: OnceLock::new(),
            text: OnceLock::new(),
            formulas: OnceLock::new(),
            tables: OnceLock::new(),
            reader: OnceLock::new(),
            paddle: OnceLock::new(),
            finder: None,
            server: None,
            uses_card: false,
            languages: Guesser::default(),
        }
    }

    /// The models of the process that started this one.
    pub fn elsewhere() -> Self {
        Self::new(Store { folder: PathBuf::new(), source: fetch::Source::Local })
    }

    /// The same with a server that runs the large model.
    pub fn with_server(self, server: Option<vlm::Remote>) -> Self {
        Self { server, ..self }
    }

    /// The same, on a graphics card if there is a good one.
    pub fn with_card(self) -> Self {
        Self { uses_card: true, ..self }
    }

    /// The graphics card that the models run on.
    fn card(&self) -> Option<&'static Card> {
        if self.uses_card { device::selection(&self.store).card.as_ref() } else { None }
    }

    /// Whether the models run on a graphics card.
    pub fn has_card(&self) -> bool {
        answers::has_card().unwrap_or_else(|| self.card().is_some())
    }

    /// Where a file or folder of the small models is.
    pub fn place(&self, path: &str) -> Result<PathBuf> {
        if let Some(place) = answers::file(path) {
            return place;
        }
        self.card();
        self.store.need(&SMALL, path)
    }

    fn get<'m, T>(&self, place: &'m OnceLock<T>, path: &str, open: impl Fn(&Path) -> Result<T>) -> Result<&'m T> {
        if let Some(model) = place.get() {
            return Ok(model);
        }
        // two threads may both get here, but opening does not load anything
        let model = open(&self.place(path)?)?;
        Ok(place.get_or_init(|| model))
    }

    pub fn layout(&self) -> Result<&layout::Model> {
        self.get(&self.layout, "Layout/PP-DocLayoutV4/inference.onnx", layout::Model::open)
    }

    /// Finds lines on pages.
    pub fn lines(&self) -> Result<&detect::Model> {
        // a graphics card has time for the larger one
        let size = if self.has_card() { "small" } else { "tiny" };
        self.get(&self.lines, &format!("OCR/paddleocr/ch_PP-OCRv6_{size}_det_infer.onnx"), detect::Model::open)
    }

    /// Finds lines in tables.
    pub fn cells(&self) -> Result<&detect::Model> {
        self.get(&self.cells, "OCR/paddleocr/ch_PP-OCRv6_small_det_infer.onnx", detect::Model::open_for_tables)
    }

    /// Finds lines on seals.
    pub fn seals(&self) -> Result<&detect::Model> {
        self.get(&self.seals, "OCR/paddleocr/seal_PP-OCRv4_det_infer.onnx", detect::Model::open_for_seals)
    }

    /// Reads lines.
    pub fn text(&self) -> Result<&text::Model> {
        self.get(&self.text, "OCR/paddleocr/ch_PP-OCRv6_small_rec_infer.onnx", text::Model::open)
    }

    pub fn formulas(&self) -> Result<&formula::Model> {
        self.get(&self.formulas, "MFR/pp_formulanet_plus_m_lite", formula::Model::open)
    }

    pub fn tables(&self) -> Result<&tables::Models> {
        self.get(&self.tables, "Table", tables::Models::open)
    }

    /// The same with a model that reads parts of pages.
    pub fn with_reader(self, reader: vlm::Reader) -> Self {
        Self { reader: reader.into(), ..self }
    }

    /// The model that reads parts of pages. Without a server it is run on this
    /// computer.
    pub fn reader(&self) -> Result<&vlm::Reader> {
        if let Some(reader) = self.reader.get() {
            return Ok(reader);
        }
        if let Some(reader) = answers::reader() {
            let reader = reader?;
            return Ok(self.reader.get_or_init(|| reader));
        }
        let engine: Box<dyn vlm::Engine> = match &self.server {
            Some(server) => Box::new(vlm::Client::connect(server)?),
            None => Box::new(self.local(&LARGE, LARGE_FILES, vlm::Style::MinerU)?),
        };
        Ok(self.reader.get_or_init(|| vlm::Reader::new(engine)))
    }

    /// A model that llama.cpp runs on this computer.
    fn local(&self, repo: &Repo, files: [&str; 2], style: vlm::Style) -> Result<vlm::Local> {
        let place = vlm::Place::named(std::env::var("MINERU_LLAMA_CPP_BACKEND").ok().as_deref())?;
        let place = place.unwrap_or_else(|| self.card().map_or(vlm::Place::Processor, device::of_large_model));
        let program = vlm::program()?;
        let folder = self.store.need(repo, "")?;
        let [model, eyes] = files.map(|name| folder.join(name));
        Ok(vlm::Local::new(vlm::Setup { program, model, eyes, place, style }))
    }

    /// PaddleOCR-VL, which is run on this computer.
    pub fn paddle(&self) -> Result<&dyn vlm::Engine> {
        if let Some(engine) = self.paddle.get() {
            return Ok(engine.as_ref());
        }
        let engine: Box<dyn vlm::Engine> = match answers::paddle() {
            Some(engine) => Box::new(engine?),
            None => Box::new(self.local(&PADDLE, PADDLE_FILES, vlm::Style::PaddleOcr)?),
        };
        Ok(self.paddle.get_or_init(|| engine).as_ref())
    }

    /// The same with other answers for the tier `paddleocr-vl`.
    pub fn with_paddle(self, finder: Finder, engine: Box<dyn vlm::Engine>) -> Self {
        Self { paddle: engine.into(), finder: Some(finder), ..self }
    }

    /// What the layout model says about a page for the tier `paddleocr-vl`.
    pub fn find_for_paddle(&self, page: &Rgb) -> Result<Answer> {
        Ok(match &self.finder {
            Some(find) => find(page)?,
            None => self.layout()?.read_for_paddle(page)?,
        })
    }

    /// Fails if a model is missing that scans need in the tier `flash`.
    pub fn check_first(&self) -> Result<()> {
        self.layout()?;
        self.lines()?;
        self.cells()?;
        self.text()?;
        Ok(())
    }

    /// Fails if a model is missing that the tier `paddleocr-vl` needs.
    pub fn check_paddle(&self) -> Result<()> {
        self.layout()?;
        self.paddle()?;
        Ok(())
    }

    /// Fails if a model is missing that the tier `basic` needs.
    pub fn check_all(&self) -> Result<()> {
        self.check_first()?;
        self.formulas()?;
        self.tables()?;
        Ok(())
    }
}
