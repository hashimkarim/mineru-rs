//! Minimal PDFium bindings: the calls pypdfium2 makes, in the same order and
//! with the same arguments.
//!
//! PDFium is not thread safe. A [`Lib`] is a single loaded instance and every
//! handle derived from it is confined to the thread that created it.
//!
//! What the calls into it rely on: a document, a page and the text of a page are
//! closed when their last owner is dropped, and each keeps what it belongs to.
//! So a handle that can be had from one of them is open. Objects, marks, links
//! and actions belong to a page or a document and last as long. PDFium answers
//! a call with an index that it does not have, or with a null handle, with an
//! error or a null handle.

use std::cell::Cell;
use std::ffi::{CString, c_int, c_ulong, c_void};
use std::fmt;
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub mod copy;
mod marks;
pub mod sys;
pub mod watch;
use copy::Copy;
use cores::Content;
pub use marks::Mark;
use sys::Fns;
pub use sys::RectF;

#[derive(Debug, Clone)]
pub struct Error {
    pub message: String,
    /// `FPDF_GetLastError` value where PDFium reported one.
    pub code: Option<u32>,
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), code: None }
    }

    pub fn is_password(&self) -> bool {
        self.code == Some(4)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub const PAGEOBJ_TEXT: i32 = 1;
pub const PAGEOBJ_PATH: i32 = 2;
pub const PAGEOBJ_IMAGE: i32 = 3;
pub const PAGEOBJ_FORM: i32 = 5;

struct LibInner {
    /// Only taken when this is dropped.
    fns: ManuallyDrop<Fns>,
    /// The copy it was loaded from, if that has to stay. It goes after the
    /// library.
    copy: Option<Copy>,
}

impl Drop for LibInner {
    fn drop(&mut self) {
        // On Windows the values of the main thread go after the exit handlers,
        // the first of which keeps the lock.
        if cfg!(windows) && EXITS.load(Ordering::SeqCst) {
            return;
        }
        let _loader = loader();
        // SAFETY: nothing uses the library after this.
        unsafe {
            (self.fns.FPDF_DestroyLibrary)();
            ManuallyDrop::drop(&mut self.fns);
        }
    }
}

/// Held while an instance is loaded or unloaded, and from the start of the
/// process's exit for good.
///
/// PDFium has exit handlers. Threads unload their instances when they end,
/// which can be after `join` or a scope reported them as done, and so while the
/// process already exits. An instance that goes away while its handler runs
/// ends the process with a segmentation fault.
fn loader() -> MutexGuard<'static, ()> {
    static LOADER: Mutex<()> = Mutex::new(());
    LOADER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the process ends.
static EXITS: AtomicBool = AtomicBool::new(false);

/// The first of the exit handlers: from here on no instance comes or goes.
extern "C" fn keep_instances() {
    if !EXITS.swap(true, Ordering::SeqCst) {
        std::mem::forget(loader());
    }
}

/// One loaded PDFium instance.
#[derive(Clone)]
pub struct Lib(Rc<LibInner>);

fn library_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "libpdfium.dylib"
    } else if cfg!(windows) {
        "pdfium.dll"
    } else {
        "libpdfium.so"
    }
}

/// Where the shared library is looked for: `PDFIUM_LIB`, next to the
/// executable (or its `lib/` sibling), then the system loader path.
pub fn library_path() -> PathBuf {
    if let Some(path) = std::env::var_os("PDFIUM_LIB") {
        return path.into();
    }
    let name = library_name();
    if let Ok(exe) = pyext::path::program()
        && let Some(dir) = exe.parent()
    {
        for candidate in [dir.join(name), dir.join("lib").join(name), dir.join("../lib").join(name)] {
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    name.into()
}

impl Lib {
    pub fn load(path: &Path) -> Result<Self> {
        let _loader = loader();
        // SAFETY: the library is PDFium, whose code runs as it is loaded, and nothing else
        // runs in it yet.
        let library = unsafe { libloading::Library::new(path) }.map_err(|e| {
            let reason = std::error::Error::source(&e).map(|reason| format!(": {reason}")).unwrap_or_default();
            Error::new(format!("cannot load PDFium from {}: {e}{reason}", path.display()))
        })?;
        // SAFETY: the functions have the types that PDFium's headers give.
        let fns = unsafe { Fns::load(library) }.map_err(|e| Error::new(format!("incompatible PDFium library: {e}")))?;
        let config = sys::LibraryConfig {
            version: 2,
            user_font_paths: null_mut(),
            isolate: null_mut(),
            v8_embedder_slot: 0,
            platform: null_mut(),
            renderer_type: 0,
            _reserved: [0; 4],
        };
        // SAFETY: this instance was just loaded, and the settings are as the version
        // needs.
        unsafe {
            (fns.FPDF_InitLibraryWithConfig)(&config);
            // Handlers run in reverse order, so this comes before those that
            // PDFium registered just now.
            libc::atexit(keep_instances);
        }
        Ok(Self(Rc::new(LibInner { fns: ManuallyDrop::new(fns), copy: None })))
    }

    /// The instance shared by this thread. The first thread to ask gets the
    /// library itself; every other thread loads a private copy, because two
    /// threads must never be inside the same PDFium instance.
    pub fn shared() -> Result<Self> {
        static CLAIMED: AtomicBool = AtomicBool::new(false);
        thread_local!(static LIB: std::cell::RefCell<Option<Lib>> = const { std::cell::RefCell::new(None) });
        LIB.with(|slot| {
            if let Some(lib) = &*slot.borrow() {
                return Ok(lib.clone());
            }
            let path = library_path();
            let lib = if CLAIMED.swap(true, Ordering::SeqCst) {
                Self::load_copy(Copy::of(&path).map_err(|e| Error::new(format!("cannot copy PDFium: {e}")))?)?
            } else {
                Self::load(&path)?
            };
            *slot.borrow_mut() = Some(lib.clone());
            Ok(lib)
        })
    }

    /// Load an instance with its own global state, by loading a copy of the
    /// file: the dynamic loader shares instances for the same inode, and also for
    /// the same path, whatever is there by now.
    fn load_copy(copy: Copy) -> Result<Self> {
        let mut lib = Self::load(copy.path())?;
        if let Some(inner) = Rc::get_mut(&mut lib.0) {
            inner.copy = copy.once_loaded();
        }
        Ok(lib)
    }

    /// The entry points, for calls this crate does not wrap.
    pub fn fns(&self) -> &Fns {
        &self.0.fns
    }

    pub fn open_bytes(&self, data: impl Into<Content>, password: Option<&str>) -> Result<Document> {
        let data = data.into();
        let c_password = password.map(CString::new).transpose().map_err(|_| Error::new("password contains NUL"))?;
        let _working = watch::begin();
        // SAFETY: the data has this length, and is kept with the document.
        let raw = unsafe {
            (self.0.fns.FPDF_LoadMemDocument64)(
                data.as_ptr().cast(),
                data.len(),
                c_password.as_ref().map_or(std::ptr::null(), |p| p.as_ptr()),
            )
        };
        self.finish_open(raw, Some(data))
    }

    fn finish_open(&self, raw: *mut c_void, data: Option<Content>) -> Result<Document> {
        let fns = &self.0.fns;
        // SAFETY: PDFium takes a null handle for a document without pages.
        if unsafe { (fns.FPDF_GetPageCount)(raw) } < 1 {
            // SAFETY: the call has no conditions. The number's size differs from
            // system to system.
            #[allow(clippy::unnecessary_cast)]
            let code = unsafe { (fns.FPDF_GetLastError)() } as u32;
            let reason = match code {
                0 => "Success",
                1 => "Unknown error",
                2 => "File access error",
                3 => "Data format error",
                4 => "Incorrect password error",
                5 => "Unsupported security scheme error",
                6 => "Page not found or content error",
                _ => "None",
            };
            if !raw.is_null() {
                // SAFETY: the document was opened just now, and nothing else has it.
                unsafe { (fns.FPDF_CloseDocument)(raw) };
            }
            return Err(Error { message: format!("Failed to load document (PDFium: {reason})."), code: Some(code) });
        }
        Ok(Document(Rc::new(DocInner {
            lib: self.clone(),
            raw,
            form: Cell::new(null_mut()),
            _form_info: Box::new(sys::FormFillInfo { version: 2, _padding: 0, callbacks: [null_mut(); 63] }),
            _data: data,
        })))
    }
}

struct DocInner {
    lib: Lib,
    raw: *mut c_void,
    form: Cell<*mut c_void>,
    _form_info: Box<sys::FormFillInfo>,
    _data: Option<Content>,
}

impl Drop for DocInner {
    fn drop(&mut self) {
        let fns = &self.lib.0.fns;
        // SAFETY: nothing else has the handle any more, and it is not used after this.
        unsafe {
            if !self.form.get().is_null() {
                (fns.FPDFDOC_ExitFormFillEnvironment)(self.form.get());
            }
            (fns.FPDF_CloseDocument)(self.raw);
        }
    }
}

#[derive(Clone)]
pub struct Document(Rc<DocInner>);

impl Document {
    pub fn fns(&self) -> &Fns {
        &self.0.lib.0.fns
    }

    pub fn raw(&self) -> *mut c_void {
        self.0.raw
    }

    /// The form environment, null without one.
    pub fn form(&self) -> *mut c_void {
        self.0.form.get()
    }

    pub fn page_count(&self) -> usize {
        // SAFETY: the document is open as long as this has it.
        unsafe { (self.fns().FPDF_GetPageCount)(self.0.raw) }.max(0) as usize
    }

    /// `PdfDocument.get_metadata_value`: an entry of the document information,
    /// empty if there is none.
    pub fn info(&self, key: &str) -> String {
        let Ok(key) = std::ffi::CString::new(key) else { return String::new() };
        let get = self.fns().FPDF_GetMetaText;
        // SAFETY: the buffer has the size that PDFium asks for.
        let data = unsafe {
            let size = get(self.0.raw, key.as_ptr(), std::ptr::null_mut(), 0);
            let mut data = vec![0u8; size as usize];
            get(self.0.raw, key.as_ptr(), data.as_mut_ptr().cast(), size);
            data
        };
        let units: Vec<u16> = data.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        String::from_utf16_lossy(units.strip_suffix(&[0]).unwrap_or(&units))
    }

    /// `PdfDocument.init_forms`: a no-op for documents without forms.
    pub fn init_forms(&self) -> Result<()> {
        let fns = self.fns();
        // SAFETY: the document is open as long as this has it.
        if !self.0.form.get().is_null() || unsafe { (fns.FPDF_GetFormType)(self.0.raw) } == 0 {
            return Ok(());
        }
        let _working = watch::begin();
        let info: *const sys::FormFillInfo = &*self.0._form_info;
        // SAFETY: the document is open, and keeps the structure as long.
        let form = unsafe { (fns.FPDFDOC_InitFormFillEnvironment)(self.0.raw, info.cast_mut()) };
        if form.is_null() {
            return Err(Error::new("Initializing form env failed for document."));
        }
        self.0.form.set(form);
        Ok(())
    }

    /// A new PDF file with some of the pages.
    pub fn copy_pages(&self, indices: &[usize]) -> Result<Vec<u8>> {
        unsafe extern "C" fn write(this: *mut sys::FileWrite, data: *const c_void, size: c_ulong) -> c_int {
            // SAFETY: PDFium hands back the struct that it was given, and as
            // much data as it says.
            unsafe { (*this).data.extend_from_slice(std::slice::from_raw_parts(data.cast(), size as usize)) };
            1
        }
        let _working = watch::begin();
        let fns = self.fns();
        let indices: Vec<c_int> = indices.iter().map(|i| *i as c_int).collect();
        let mut file = sys::FileWrite { version: 1, write, data: Vec::new() };
        // SAFETY: the new document lives until it is closed below, and the
        // list has the length that is given.
        unsafe {
            let new = (fns.FPDF_CreateNewDocument)();
            if new.is_null() {
                return Err(Error::new("Failed to create a new document."));
            }
            let count = indices.len() as c_ulong;
            let is_copied = (fns.FPDF_ImportPagesByIndex)(new, self.raw(), indices.as_ptr(), count, 0) != 0;
            let is_saved = is_copied && (fns.FPDF_SaveAsCopy)(new, &mut file, 0) != 0;
            (fns.FPDF_CloseDocument)(new);
            if !is_copied {
                return Err(Error::new("Failed to import pages."));
            }
            if !is_saved {
                return Err(Error::new("Failed to save document."));
            }
        }
        Ok(file.data)
    }

    /// Whether the file is encrypted, be it without a password.
    pub fn is_encrypted(&self) -> bool {
        // SAFETY: the document is open as long as this has it.
        unsafe { (self.fns().FPDF_GetSecurityHandlerRevision)(self.raw()) >= 0 }
    }

    /// The size of a page, without loading it.
    pub fn page_size(&self, index: usize) -> Result<(f64, f64)> {
        let mut size = sys::SizeF::default();
        // SAFETY: the document is open as long as this has it.
        if unsafe { (self.fns().FPDF_GetPageSizeByIndexF)(self.raw(), index as c_int, &mut size) } == 0 {
            return Err(Error::new("Failed to get page size by index."));
        }
        Ok((f64::from(size.width), f64::from(size.height)))
    }

    pub fn page(&self, index: usize) -> Result<Page> {
        let working = watch::begin();
        let fns = self.fns();
        // SAFETY: the document is open. An index that it does not have gives null.
        let raw = unsafe { (fns.FPDF_LoadPage)(self.0.raw, index as c_int) };
        if raw.is_null() {
            return Err(Error::new("Failed to load page."));
        }
        let form = self.0.form.get();
        if !form.is_null() {
            // SAFETY: the page was just loaded, and the forms belong to its document.
            unsafe { (fns.FORM_OnAfterLoadPage)(raw, form) };
        }
        Ok(Page(Rc::new(PageInner { doc: self.clone(), raw, form, _working: working })))
    }
}

struct PageInner {
    doc: Document,
    raw: *mut c_void,
    form: *mut c_void,
    _working: watch::Working,
}

impl Drop for PageInner {
    fn drop(&mut self) {
        let fns = self.doc.fns();
        // SAFETY: nothing else has the handle any more, and it is not used after this.
        unsafe {
            if !self.form.is_null() {
                (fns.FORM_OnBeforeClosePage)(self.raw, self.form);
            }
            (fns.FPDF_ClosePage)(self.raw);
        }
    }
}

#[derive(Clone)]
pub struct Page(Rc<PageInner>);

/// Packed 8-bit RGB pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitmap {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl Page {
    pub fn fns(&self) -> &Fns {
        self.0.doc.fns()
    }

    pub fn raw(&self) -> *mut c_void {
        self.0.raw
    }

    pub fn document(&self) -> &Document {
        &self.0.doc
    }

    pub fn width(&self) -> f32 {
        // SAFETY: the page is open as long as this has it.
        unsafe { (self.fns().FPDF_GetPageWidthF)(self.0.raw) }
    }

    pub fn height(&self) -> f32 {
        // SAFETY: the page is open as long as this has it.
        unsafe { (self.fns().FPDF_GetPageHeightF)(self.0.raw) }
    }

    /// Clockwise rotation in degrees.
    pub fn rotation(&self) -> Result<i32> {
        // SAFETY: the page is open as long as this has it.
        match unsafe { (self.fns().FPDFPage_GetRotation)(self.0.raw) } {
            quarter @ 0..=3 => Ok(quarter * 90),
            _ => Err(Error::new("Failed to get page rotation.")),
        }
    }

    /// `(left, bottom, right, top)`.
    pub fn bbox(&self) -> Result<[f64; 4]> {
        let mut rect = RectF::default();
        // SAFETY: the page is open as long as this has it.
        if unsafe { (self.fns().FPDF_GetPageBoundingBox)(self.0.raw, &mut rect) } == 0 {
            return Err(Error::new("Failed to get page bounding box."));
        }
        Ok([rect.left as f64, rect.bottom as f64, rect.right as f64, rect.top as f64])
    }

    /// `page.render(scale=..., draw_annots=...)` converted to RGB.
    pub fn render(&self, scale: f64, draw_annots: bool) -> Result<Bitmap> {
        self.render_rgb(scale, draw_annots, true)
    }

    /// The same without what is filled into forms.
    pub fn render_without_forms(&self, scale: f64) -> Result<Bitmap> {
        self.render_rgb(scale, true, false)
    }

    fn render_rgb(&self, scale: f64, draw_annots: bool, draw_forms: bool) -> Result<Bitmap> {
        let (width, height, mut rgb) = self.render_raw(scale, 2, 3, i32::from(draw_annots), draw_forms)?;
        for pixel in rgb.as_chunks_mut::<3>().0 {
            pixel.swap(0, 2);
        }
        Ok(Bitmap { width, height, rgb })
    }

    fn render_raw(
        &self,
        scale: f64,
        format: c_int,
        channels: usize,
        flags: c_int,
        draw_forms: bool,
    ) -> Result<(usize, usize, Vec<u8>)> {
        let width = (self.width() as f64 * scale).ceil() as i64;
        let height = (self.height() as f64 * scale).ceil() as i64;
        if width < 1 || height < 1 {
            return Err(Error::new("Crop exceeds page dimensions"));
        }
        let (w, h) = (width as c_int, height as c_int);
        let (width, height) = (width as usize, height as usize);
        let fns = self.fns();
        // SAFETY: the page and its forms are open, and `paint` gives a bitmap that exists.
        let buffer = self.paint([width, height], format, channels, |bitmap| unsafe {
            (fns.FPDF_RenderPageBitmap)(bitmap, self.0.raw, 0, 0, w, h, 0, flags);
            if draw_forms && !self.0.form.is_null() {
                (fns.FPDF_FFLDraw)(self.0.form, bitmap, self.0.raw, 0, 0, w, h, 0, flags);
            }
        })?;
        Ok((width, height, buffer))
    }

    /// The pixels of a white bitmap after `draw`.
    fn paint(
        &self,
        [width, height]: [usize; 2],
        format: c_int,
        channels: usize,
        draw: impl FnOnce(*mut c_void),
    ) -> Result<Vec<u8>> {
        let stride = width.saturating_mul(channels);
        // PDFium counts bytes in a `c_int`, too.
        if stride > c_int::MAX as usize || height > c_int::MAX as usize {
            return Err(Error::new("Failed to create bitmap."));
        }
        let mut buffer = cores::memory::buffer(width, height, channels, 0xFF).map_err(|e| Error::new(&e))?;
        let fns = self.fns();
        let place = buffer.as_mut_ptr().cast();
        // SAFETY: the bitmap uses the buffer, which has its size and stays
        // until it is destroyed.
        unsafe {
            let bitmap = (fns.FPDFBitmap_CreateEx)(width as c_int, height as c_int, format, place, stride as c_int);
            if bitmap.is_null() {
                return Err(Error::new("Failed to create bitmap."));
            }
            draw(bitmap);
            (fns.FPDFBitmap_Destroy)(bitmap);
        }
        Ok(buffer)
    }

    /// Some rows of the picture that the page has at `scale`, without what is
    /// filled into forms. Blue comes first.
    pub fn render_rows(&self, scale: f64, rows: std::ops::Range<usize>) -> Result<Vec<u8>> {
        let side = |length: f32| (f64::from(length) * scale).ceil() as usize;
        let (width, height) = (side(self.width()), side(self.height()));
        // SAFETY: the page and its forms are open, and `paint` gives a bitmap that exists.
        self.paint([width, rows.len()], 2, 3, |bitmap| unsafe {
            let (w, h, top) = (width as c_int, height as c_int, rows.start as c_int);
            (self.fns().FPDF_RenderPageBitmap)(bitmap, self.0.raw, 0, -top, w, h, 0, 1);
        })
    }

    /// A picture of `size` pixels to which `matrix` takes the points of the
    /// page. Blue comes first.
    pub fn render_with(&self, matrix: sys::Matrix, size: [usize; 2]) -> Result<Vec<u8>> {
        let clip = sys::RectF { left: 0.0, top: 0.0, right: size[0] as f32, bottom: size[1] as f32 };
        // SAFETY: the page and its forms are open, and `paint` gives a bitmap that exists.
        self.paint(size, 2, 3, |bitmap| unsafe {
            (self.fns().FPDF_RenderPageBitmapWithMatrix)(bitmap, self.0.raw, &matrix, &clip, 1);
        })
    }

    /// `FPDF_PageToDevice` for a device of `size` units.
    pub fn to_device(&self, size: (i32, i32), x: f64, y: f64) -> (i32, i32) {
        let (mut dx, mut dy) = (0, 0);
        // SAFETY: the page is open as long as this has it.
        unsafe { (self.fns().FPDF_PageToDevice)(self.0.raw, 0, 0, size.0, size.1, 0, x, y, &mut dx, &mut dy) };
        (dx, dy)
    }

    pub fn text_page(&self) -> Result<TextPage> {
        // SAFETY: the page is open.
        let raw = unsafe { (self.fns().FPDFText_LoadPage)(self.0.raw) };
        if raw.is_null() {
            return Err(Error::new("Failed to load text page."));
        }
        Ok(TextPage { page: self.clone(), raw })
    }

    /// `page.get_objects(filter=..., max_depth=...)`, depth first.
    pub fn objects(&self, filter: &[i32], max_depth: usize) -> Result<Vec<PageObject>> {
        let mut out = Vec::new();
        self.collect_objects(null_mut(), 0, max_depth, filter, &mut out)?;
        Ok(out)
    }

    fn collect_objects(
        &self,
        form: *mut c_void,
        level: usize,
        max_depth: usize,
        filter: &[i32],
        out: &mut Vec<PageObject>,
    ) -> Result<()> {
        let fns = self.fns();
        // SAFETY: the page is open, and so are the forms on it. An index that they do not
        // have gives null.
        let count = unsafe {
            if form.is_null() { (fns.FPDFPage_CountObjects)(self.0.raw) } else { (fns.FPDFFormObj_CountObjects)(form) }
        };
        if count < 0 {
            return Err(Error::new("Failed to get number of pageobjects."));
        }
        for i in 0..count {
            // SAFETY: the page is open, and so are the forms on it. An index that they do not
            // have gives null.
            let raw = unsafe {
                if form.is_null() {
                    (fns.FPDFPage_GetObject)(self.0.raw, i)
                } else {
                    (fns.FPDFFormObj_GetObject)(form, i as c_ulong)
                }
            };
            if raw.is_null() {
                return Err(Error::new("Failed to get pageobject."));
            }
            // SAFETY: the object belongs to a page that is open.
            let kind = unsafe { (fns.FPDFPageObj_GetType)(raw) };
            if filter.is_empty() || filter.contains(&kind) {
                out.push(PageObject { page: self.clone(), raw, kind });
            }
            if kind == PAGEOBJ_FORM && level + 1 < max_depth {
                self.collect_objects(raw, level + 1, max_depth, filter, out)?;
            }
        }
        Ok(())
    }
}

pub struct PageObject {
    page: Page,
    raw: *mut c_void,
    pub kind: i32,
}

impl PageObject {
    /// `(left, bottom, right, top)` in the coordinate space of the container.
    pub fn bounds(&self) -> Result<[f64; 4]> {
        let (mut l, mut b, mut r, mut t) = (0.0, 0.0, 0.0, 0.0);
        // SAFETY: the object belongs to a page that is open.
        if unsafe { (self.page.fns().FPDFPageObj_GetBounds)(self.raw, &mut l, &mut b, &mut r, &mut t) } == 0 {
            return Err(Error::new("Failed to locate pageobject."));
        }
        Ok([l as f64, b as f64, r as f64, t as f64])
    }
}

pub struct TextPage {
    page: Page,
    raw: *mut c_void,
}

impl Drop for TextPage {
    fn drop(&mut self) {
        // SAFETY: nothing else has the handle any more, and it is not used after this.
        unsafe { (self.page.fns().FPDFText_ClosePage)(self.raw) }
    }
}

impl TextPage {
    pub fn fns(&self) -> &Fns {
        self.page.fns()
    }

    pub fn raw(&self) -> *mut c_void {
        self.raw
    }

    pub fn count_chars(&self) -> Result<usize> {
        // SAFETY: the text is open as long as this has it. A character that is not there
        // gives an error.
        let count = unsafe { (self.fns().FPDFText_CountChars)(self.raw) };
        usize::try_from(count).map_err(|_| Error::new("Failed to get character count."))
    }

    /// `textpage.get_text_bounded()` for the whole page.
    pub fn bounded_text(&self) -> Result<String> {
        let [left, bottom, right, top] = self.page.bbox()?;
        // SAFETY: the text is open, and the buffer has the size that is given.
        let read = |buffer, len| unsafe {
            (self.fns().FPDFText_GetBoundedText)(self.raw, left, top, right, bottom, buffer, len)
        };
        let len = read(std::ptr::null_mut(), 0);
        let mut units = vec![0u16; usize::try_from(len).unwrap_or(0)];
        if len > 0 {
            read(units.as_mut_ptr(), len);
        }
        Ok(char::decode_utf16(units).filter_map(|c| c.ok()).collect())
    }

    pub fn unicode(&self, i: usize) -> u32 {
        // SAFETY: the text is open as long as this has it. A character that is not there
        // gives an error.
        unsafe { (self.fns().FPDFText_GetUnicode)(self.raw, i as c_int) }
    }

    pub fn angle(&self, i: usize) -> f64 {
        // SAFETY: the text is open as long as this has it. A character that is not there
        // gives an error.
        unsafe { (self.fns().FPDFText_GetCharAngle)(self.raw, i as c_int) as f64 }
    }

    /// Whether a word goes on in the next line after this character.
    pub fn is_hyphen(&self, i: usize) -> bool {
        // SAFETY: the text is open as long as this has it. A character that is not there
        // gives an error.
        unsafe { (self.fns().FPDFText_IsHyphen)(self.raw(), i as c_int) == 1 }
    }

    pub fn is_generated(&self, i: usize) -> i32 {
        // SAFETY: the text is open as long as this has it. A character that is not there
        // gives an error.
        unsafe { (self.fns().FPDFText_IsGenerated)(self.raw, i as c_int) }
    }

    /// `(left, bottom, right, top)`.
    pub fn loose_char_box(&self, i: usize) -> Option<[f64; 4]> {
        let mut rect = RectF::default();
        // SAFETY: the text is open as long as this has it. A character that is not there
        // gives an error.
        let ok = unsafe { (self.fns().FPDFText_GetLooseCharBox)(self.raw, i as c_int, &mut rect) };
        (ok != 0).then_some([rect.left as f64, rect.bottom as f64, rect.right as f64, rect.top as f64])
    }

    /// `(left, bottom, right, top)`.
    pub fn char_box(&self, i: usize) -> Option<[f64; 4]> {
        let (mut l, mut b, mut r, mut t) = (0.0, 0.0, 0.0, 0.0);
        // SAFETY: the text is open as long as this has it. A character that is not there
        // gives an error.
        let ok = unsafe { (self.fns().FPDFText_GetCharBox)(self.raw, i as c_int, &mut l, &mut r, &mut b, &mut t) };
        (ok != 0).then_some([l, b, r, t])
    }

    /// Raw font name bytes (without NUL) and flags; the buffer is reused.
    pub fn font_info<'a>(&self, i: usize, buffer: &'a mut Vec<u8>) -> (&'a [u8], i32) {
        if buffer.len() < 256 {
            buffer.resize(256, 0);
        }
        let mut flags = 0;
        let get = self.fns().FPDFText_GetFontInfo;
        let mut length =
            // SAFETY: the text is open, and the buffer has the size that is given.
            unsafe { get(self.raw, i as c_int, buffer.as_mut_ptr().cast(), buffer.len() as c_ulong, &mut flags) };
        if length as usize > buffer.len() {
            buffer.resize(length as usize, 0);
            length =
                // SAFETY: the text is open, and the buffer has the size that is given.
                unsafe { get(self.raw, i as c_int, buffer.as_mut_ptr().cast(), buffer.len() as c_ulong, &mut flags) };
        }
        if length == 0 {
            return (&[], 0);
        }
        let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
        (&buffer[..end], flags)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// Two threads in one instance would crash now and then.
    #[test]
    fn copies_are_instances_of_their_own() {
        let path = library_path();
        #[cfg(windows)]
        let _alone = copy::TESTED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        #[cfg(windows)]
        let copies = [Copy::of; 4];
        #[cfg(not(windows))]
        let copies = [Copy::of, Copy::of, Copy::in_folder, Copy::in_folder];
        let all = copies.map(|copy| Lib::load_copy(copy(&path).unwrap()).unwrap());
        let place = |lib: &Lib| lib.fns().FPDF_LoadPage as usize;
        assert_eq!(all.iter().map(place).collect::<HashSet<_>>().len(), all.len());
    }
}
