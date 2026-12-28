//! The models of a run. They are loaded when something needs them and stay
//! for all files.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use vision::{Result, detect, formula, layout, text};

use crate::language::Guesser;

/// The models in a folder.
#[derive(Default)]
pub struct Models {
    folder: PathBuf,
    layout: OnceLock<layout::Model>,
    lines: OnceLock<detect::Model>,
    cells: OnceLock<detect::Model>,
    seals: OnceLock<detect::Model>,
    text: OnceLock<text::Model>,
    formulas: OnceLock<formula::Model>,
    tables: OnceLock<tables::Models>,
    reader: OnceLock<vlm::Reader>,
    /// Where the large model is, if not here.
    server: Option<vlm::Remote>,
    pub languages: Guesser,
}

impl Models {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder, ..Self::default() }
    }

    /// The same with a server that runs the large model.
    pub fn with_server(self, server: Option<vlm::Remote>) -> Self {
        Self { server, ..self }
    }

    fn get<'m, T>(&self, place: &'m OnceLock<T>, path: &str, open: impl Fn(&Path) -> Result<T>) -> Result<&'m T> {
        if let Some(model) = place.get() {
            return Ok(model);
        }
        // two threads may both get here, but opening does not load anything
        let model = open(&self.folder.join(path))?;
        Ok(place.get_or_init(|| model))
    }

    pub fn layout(&self) -> Result<&layout::Model> {
        self.get(&self.layout, "Layout/PP-DocLayoutV4/inference.onnx", layout::Model::open)
    }

    /// Finds lines on pages.
    pub fn lines(&self) -> Result<&detect::Model> {
        self.get(&self.lines, "OCR/paddleocr/ch_PP-OCRv6_tiny_det_infer.onnx", detect::Model::open)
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
        if let Some(server) = &self.server {
            return self.get(&self.reader, "", |_| Ok(vlm::Reader::new(Box::new(vlm::Client::connect(server)?))));
        }
        self.get(&self.reader, "../MinerU2.5-Pro-2605-1.2B-GGUF", |folder| {
            // a graphics card is only used if somebody asks for it
            let uses_gpu = match std::env::var("MINERU_LLAMA_CPP_BACKEND").as_deref() {
                Err(_) | Ok("auto" | "cpu") => false,
                Ok("vulkan" | "metal") => true,
                Ok(_) => return Err("MINERU_LLAMA_CPP_BACKEND must be auto, cpu, vulkan or metal".into()),
            };
            let setup = vlm::Setup {
                program: vlm::program()?,
                model: folder.join("MinerU2.5-Pro-2605-1.2B-Q8_0.gguf"),
                eyes: folder.join("mmproj-MinerU2.5-Pro-2605-1.2B-Q8_0.gguf"),
                uses_gpu,
            };
            Ok(vlm::Reader::new(Box::new(vlm::Local::new(setup))))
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

    /// Fails if a model is missing that the tier `basic` needs.
    pub fn check_all(&self) -> Result<()> {
        self.check_first()?;
        self.formulas()?;
        self.tables()?;
        Ok(())
    }
}
