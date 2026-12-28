//! Reads the pages of a PDF: characters, drawings, images, forms and links.
//!
//! The port of DocVortex's `document/pdf`. PDFium does the reading, through
//! DocVortex's own Rust code where that exists, and `pdfobj` gives what PDFium
//! has no call for. A [`Document`] belongs to one thread; to read pages in
//! parallel, open the file once in each.

// The handles come from PDFium's own calls on a page that is still open.
#![allow(clippy::not_unsafe_ptr_arg_deref)]
// `as_chunks` gives arrays, which most of the code around it does not want.
#![allow(clippy::chunks_exact_to_as_chunks)]

pub mod bitmap;
pub mod classify;
mod cover;
pub mod font_use;
mod fonts;
pub mod forms;
pub mod geom;
pub mod images;
pub mod links;
pub mod marks;
pub mod objects;
mod order;
pub mod paths;
pub mod rasters;
pub mod render;
pub mod text;
pub mod unicode;

pub use fonts::library;
pub use order::apart;

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::sync::Arc;

use forms::FormInfo;
use geom::{BBox, Frame};
use images::ImageInfo;
use links::Link;
use paths::{Line, PathInfo};
use text::PageText;

pub struct Document {
    pub pdf: pdfium::Document,
    data: Arc<[u8]>,
    /// `None` if the objects cannot be read.
    file: OnceCell<Option<pdfobj::File>>,
    repairs: RefCell<unicode::Repairs>,
    /// See [`order`].
    is_ordered: bool,
}

/// Everything a page holds, before any of it is interpreted.
pub struct NativePage {
    pub size: [f64; 2],
    pub rotation: i32,
    pub text: Option<PageText>,
    pub lines: Vec<Line>,
    pub paths: Vec<PathInfo>,
    pub images: Vec<ImageInfo>,
    pub form_boxes: Vec<BBox>,
    pub forms: Vec<FormInfo>,
    /// Some text may lie below something opaque.
    pub is_text_uncertain: bool,
    pub signatures: Vec<BBox>,
    pub links: Vec<Link>,
}

impl Document {
    pub fn open(data: Arc<[u8]>) -> pdfium::Result<Self> {
        let pdf = fonts::library()?.open_bytes(data.to_vec(), None)?;
        let _ = pdf.init_forms();
        Ok(Self { pdf, data, file: OnceCell::new(), repairs: RefCell::default(), is_ordered: false })
    }

    /// The file itself.
    pub fn data(&self) -> &Arc<[u8]> {
        &self.data
    }

    pub fn page_count(&self) -> usize {
        self.pdf.page_count()
    }

    pub fn file(&self) -> Option<&pdfobj::File> {
        self.file.get_or_init(|| pdfobj::File::open(self.data.to_vec())).as_ref()
    }

    /// The file and the page's dictionary in it.
    fn source(&self, index: usize) -> Option<(&pdfobj::File, &pdfobj::Dict)> {
        let file = self.file()?;
        Some((file, &file.pages.get(index)?.dict))
    }

    pub fn frame(page: &pdfium::Page) -> pdfium::Result<Frame> {
        Ok(Frame::new(page.bbox()?, page.rotation().unwrap_or(0)))
    }

    /// An entry of the document information, empty if there is none.
    pub fn info(&self, key: &str) -> String {
        self.pdf.info(key)
    }

    /// The width and height of a page as it is seen, in points.
    pub fn page_size(&self, index: usize) -> pdfium::Result<[f64; 2]> {
        Ok(Self::frame(&self.pdf.page(index)?)?.size())
    }

    /// The fill colours of characters that are painted with nothing else, by
    /// their places in the text page.
    pub fn text_paint(&self, index: usize, chars: &[usize]) -> pdfium::Result<BTreeMap<usize, [u32; 4]>> {
        let page = self.pdf.page(index)?;
        let text = page.text_page()?;
        let fns = text.fns();
        let mut found = BTreeMap::new();
        for &at in chars {
            let mut color = [0u32; 4];
            let [r, g, b, a] = &mut color;
            // SAFETY: the text page is open, and PDFium checks the index.
            let is_filled = unsafe {
                let object = (fns.FPDFText_GetTextObject)(text.raw(), at as i32);
                !object.is_null()
                    && (fns.FPDFTextObj_GetTextRenderMode)(object) == 0
                    && (fns.FPDFText_GetFillColor)(text.raw(), at as i32, r, g, b, a) != 0
            };
            if is_filled {
                found.insert(at, color);
            }
        }
        Ok(found)
    }

    /// The rules and paths of a page alone.
    pub fn read_drawings(&self, index: usize) -> pdfium::Result<(Vec<paths::Line>, Vec<paths::PathInfo>)> {
        let page = self.pdf.page(index)?;
        Ok(paths::read(&page, &Self::frame(&page)?))
    }

    /// See [`rasters::verify_repaint`].
    pub fn is_repaint(&self, index: usize, base: BBox, overlay: BBox, drawing: BBox) -> bool {
        self.pdf.page(index).is_ok_and(|page| rasters::verify_repaint(&page, base, overlay, drawing))
    }

    /// See [`rasters::visible_underlay`].
    pub fn visible_underlay(&self, index: usize, base: BBox, note: BBox, unit: BBox) -> Option<imgops::Rgb> {
        rasters::visible_underlay(&self.pdf.page(index).ok()?, base, note, unit)
    }

    /// The visible text of a page alone.
    pub fn read_text(&self, index: usize) -> pdfium::Result<Option<text::PageText>> {
        let page = self.pdf.page(index)?;
        let frame = Self::frame(&page)?;
        Ok(self.text_of(&page, &page.text_page()?, &frame, index)?.0)
    }

    /// All text of a page, also what is hidden, cut off or covered.
    pub fn read_all_text(&self, index: usize) -> pdfium::Result<Option<text::PageText>> {
        let page = self.pdf.page(index)?;
        let frame = Self::frame(&page)?;
        self.text_with(&page, &page.text_page()?, &frame, index, None)
    }

    /// The visible text, and whether it is uncertain what is visible.
    fn text_of(
        &self,
        page: &pdfium::Page,
        text_page: &pdfium::TextPage,
        frame: &Frame,
        index: usize,
    ) -> pdfium::Result<(Option<text::PageText>, bool)> {
        let visibility = cover::read(page, frame, self.source(index));
        let is_uncertain = visibility.as_ref().is_some_and(|v| v.1);
        let shown = visibility.as_ref().map(|v| &v.0);
        Ok((self.text_with(page, text_page, frame, index, shown)?, is_uncertain))
    }

    fn text_with(
        &self,
        page: &pdfium::Page,
        text_page: &pdfium::TextPage,
        frame: &Frame,
        index: usize,
        shown: Option<&text::Visibility>,
    ) -> pdfium::Result<Option<text::PageText>> {
        let repair = |indices: &[usize]| {
            unicode::recover(text_page, indices, self.source(index), &mut self.repairs.borrow_mut())
        };
        Ok(text::read(text_page, page.bbox()?, frame.rotation, shown, repair))
    }

    pub fn read_page(&self, index: usize) -> pdfium::Result<NativePage> {
        let page = self.pdf.page(index)?;
        let frame = Self::frame(&page)?;
        let (lines, paths) = paths::read(&page, &frame);
        let mut extents = objects::Extents::new();
        let form_boxes = objects::form_boxes(&page, &frame, &mut extents);
        let text_page = page.text_page()?;
        let (forms, rasters) = if form_boxes.is_empty() {
            Default::default()
        } else {
            forms::read(&page, &text_page, &frame, self.source(index), &mut extents)
        };
        let (text, is_text_uncertain) = self.text_of(&page, &text_page, &frame, index)?;
        Ok(NativePage {
            size: frame.size(),
            rotation: frame.rotation,
            text,
            lines,
            paths,
            images: images::read(&page, &frame, &rasters),
            form_boxes,
            forms,
            is_text_uncertain,
            signatures: links::signatures(&page, &frame),
            links: links::links(&page, &frame),
        })
    }
}
