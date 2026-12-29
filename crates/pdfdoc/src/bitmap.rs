//! Pixels from PDFium: decoded images and rendered parts of a page.

use std::ffi::{c_int, c_void};

use imgops::{Gray, Image, Rgb};
use pdfium::Page;

/// The pixels of a PDFium bitmap, rows without padding.
pub struct Pixels {
    pub w: usize,
    pub h: usize,
    /// Gray, blue-green-red, the same with an unused byte, or with alpha.
    pub format: c_int,
    pub data: Vec<u8>,
}

pub const GRAY: c_int = 1;
pub const BGR: c_int = 2;
pub const BGRA: c_int = 4;

fn channels(format: c_int) -> usize {
    match format {
        GRAY => 1,
        BGR => 3,
        _ => 4,
    }
}

impl Pixels {
    /// Takes over a bitmap that PDFium made for us.
    pub fn take(page: &Page, bitmap: *mut c_void) -> Option<Self> {
        if bitmap.is_null() {
            return None;
        }
        let fns = page.fns();
        // SAFETY: the bitmap is not null, its rows are as long as it says, and it is
        // destroyed once.
        unsafe {
            let format = (fns.FPDFBitmap_GetFormat)(bitmap);
            let w = (fns.FPDFBitmap_GetWidth)(bitmap).max(0) as usize;
            let h = (fns.FPDFBitmap_GetHeight)(bitmap).max(0) as usize;
            let stride = (fns.FPDFBitmap_GetStride)(bitmap).max(0) as usize;
            let buffer = (fns.FPDFBitmap_GetBuffer)(bitmap).cast::<u8>();
            let row = w * channels(format);
            let mut data = Vec::new();
            let usable = !buffer.is_null() && (1..=4).contains(&format) && row <= stride && row * h > 0;
            if usable {
                data.reserve_exact(row * h);
                for y in 0..h {
                    data.extend_from_slice(std::slice::from_raw_parts(buffer.add(y * stride), row));
                }
            }
            (fns.FPDFBitmap_Destroy)(bitmap);
            usable.then_some(Self { w, h, format, data })
        }
    }

    pub fn rgb(&self) -> Rgb {
        let data = match self.format {
            GRAY => self.data.iter().map(|v| [*v; 3]).collect(),
            _ => self.data.chunks_exact(channels(self.format)).map(|p| [p[2], p[1], p[0]]).collect(),
        };
        Image::from_vec(self.w, self.h, data)
    }

    pub fn alpha(&self) -> Option<Gray> {
        let data = || self.data.chunks_exact(4).map(|p| p[3]).collect();
        (self.format == BGRA).then(|| Image::from_vec(self.w, self.h, data()))
    }

    /// The share of the height above the first row with something in it.
    pub fn blank_top(&self) -> f64 {
        use docvortex_core::pixels;
        if self.w * self.h > 4_000_000 {
            return 0.0;
        }
        match self.format {
            GRAY => pixels::blank_top_gray(&self.data, self.w, self.h),
            BGRA => {
                // On white, as Pillow does it.
                let over = |v: u8, a: u8| {
                    let (a, v) = (u32::from(a) << 7, u32::from(v));
                    let sum = v * a + 255 * ((255 << 7) - a) + (0x80 << 7);
                    (((sum >> 8) + sum) >> 8 >> 7) as u8
                };
                let flat: Vec<u8> =
                    self.data.chunks_exact(4).flat_map(|p| [2, 1, 0].map(|i| over(p[i], p[3]))).collect();
                pixels::blank_top_rgb(&flat, self.w, self.h)
            }
            _ => {
                let flat: Vec<u8> = self.rgb().data.concat();
                pixels::blank_top_rgb(&flat, self.w, self.h)
            }
        }
    }
}

/// `page.render(scale=…, crop=…)`: what lies between the margins `crop`
/// (left, bottom, right, top) in points, on white or on nothing.
pub fn render(page: &Page, scale: f64, crop: [f64; 4], transparent: bool) -> Option<Pixels> {
    let whole = |v: f64| (v * scale).ceil() as i64;
    let (w, h) = (whole(f64::from(page.width())), whole(f64::from(page.height())));
    let [left, bottom, right, top] = crop.map(whole);
    let (width, height) = (w - left - right, h - bottom - top);
    if width < 1 || height < 1 || width * height > i64::from(i32::MAX) / 4 {
        return None;
    }
    let format = if transparent { BGRA } else { BGR };
    let stride = width as usize * channels(format);
    let mut data = vec![if transparent { 0 } else { 0xFF }; stride * height as usize];
    let fns = page.fns();
    let form = page.document().form();
    // SAFETY: the bitmap uses the buffer, which has its size and stays until it is
    // destroyed.
    unsafe {
        let (cw, ch) = (width as c_int, height as c_int);
        let bitmap = (fns.FPDFBitmap_CreateEx)(cw, ch, format, data.as_mut_ptr().cast(), stride as c_int);
        if bitmap.is_null() {
            return None;
        }
        let (x, y) = (-left as c_int, -top as c_int);
        (fns.FPDF_RenderPageBitmap)(bitmap, page.raw(), x, y, w as c_int, h as c_int, 0, 1);
        if !form.is_null() {
            (fns.FPDF_FFLDraw)(form, bitmap, page.raw(), x, y, w as c_int, h as c_int, 0, 1);
        }
        (fns.FPDFBitmap_Destroy)(bitmap);
    }
    Some(Pixels { w: width as usize, h: height as usize, format, data })
}

pub const MAX_EDGE: f64 = 3500.0;

/// The scale for a resolution of 200 dots per inch, less for large pages.
pub fn image_scale(size: [f64; 2]) -> f64 {
    clamp_scale(200.0 / 72.0, size[0].max(size[1]), MAX_EDGE)
}

pub fn clamp_scale(scale: f64, long_side: f64, max_edge: f64) -> f64 {
    let mut scale = scale;
    if long_side <= 0.0 || max_edge <= 0.0 {
        return scale;
    }
    if long_side * scale > max_edge {
        scale = max_edge / long_side;
    }
    while scale > 0.0 && (long_side * scale).ceil() > max_edge {
        scale = scale.next_down();
    }
    scale
}
