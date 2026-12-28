//! Which files have to be read page after page.
//!
//! PDFium brings two fonts that take the place of those a file lacks. They come
//! in any weight and width, and each use leaves them as it needed them. The next
//! letter is measured with what it finds, be it in another page or file. So the
//! boxes of such letters depend on all that was read before, and are those of
//! Python only if one thread reads the pages in order and does nothing else.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use pdfium::PAGEOBJ_TEXT;

use crate::{Document, objects};

const FAMILIES: [&[u8]; 2] = [b"Chrome Sans MM\0", b"Chrome Serif MM\0"];

/// Runs `f` in a new thread, whose PDFium shares nothing with that of this one.
pub fn apart<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    thread::scope(|scope| scope.spawn(f).join()).unwrap_or_else(|e| std::panic::resume_unwind(e))
}

impl Document {
    /// Whether text on a page is in one of the fonts of PDFium that change.
    fn has_changing_font(&self, index: usize) -> bool {
        let Ok(page) = self.pdf.page(index) else { return false };
        let fns = page.fns();
        let mut last = std::ptr::null_mut();
        objects::members(&page, PAGEOBJ_TEXT).iter().any(|text| {
            let mut name = [0u8; 32];
            // SAFETY: the page is open. PDFium writes no more than fits.
            unsafe {
                let font = (fns.FPDFTextObj_GetFont)(text.raw);
                if font.is_null() || std::mem::replace(&mut last, font) == font {
                    return false;
                }
                (fns.FPDFFont_GetFamilyName)(font, name.as_mut_ptr().cast(), name.len());
            }
            FAMILIES.iter().any(|family| name.starts_with(family))
        })
    }

    /// Finds out whether the pages have to be read in order.
    pub fn look_for_changing_fonts(&mut self) {
        let count = self.page_count();
        if count < 2 {
            // Nothing is lost by the order, so there is no need to look.
            self.is_ordered = true;
            return;
        }
        let data = &self.data;
        let found = AtomicBool::new(false);
        // Not in this thread, where it would change the fonts.
        let looked = apart(|| {
            cores::each(
                count,
                4,
                |_| Document::open(data.clone()),
                |document, index| {
                    if !found.load(Ordering::Relaxed) && document.has_changing_font(index) {
                        found.store(true, Ordering::Relaxed);
                    }
                    pdfium::Result::Ok(())
                },
            )
        });
        self.is_ordered = looked.is_ok() && found.into_inner();
    }

    pub fn is_ordered(&self) -> bool {
        self.is_ordered
    }

    /// `f` of the pages `0..count`, or of what else is counted so: at the same
    /// time, each thread with a document of its own, or in order.
    pub fn each<T: Send, E: Send + From<pdfium::Error>>(
        &self,
        count: usize,
        least: usize,
        f: impl Fn(&Document, usize) -> Result<T, E> + Sync,
    ) -> Result<Vec<T>, E> {
        if self.is_ordered {
            return (0..count).map(|index| f(self, index)).collect();
        }
        let data = &self.data;
        cores::each(count, least, |_| Ok(Document::open(data.clone())?), f)
    }
}
