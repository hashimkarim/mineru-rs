//! The images on a page and what can be told from their pixels alone.

use std::collections::HashMap;

use imgops::{Filter, resize};
use pdfium::{PAGEOBJ_IMAGE, Page, sys};
use sha2::{Digest, Sha256};

use crate::bitmap::Pixels;
use crate::geom::{self, BBox, Frame, Matrix};
use crate::objects::{self, Member, Raw};
use crate::rasters;

#[derive(Clone, Debug, PartialEq)]
pub struct ImageInfo {
    pub bbox: BBox,
    /// Of the size and the data in the file.
    pub fingerprint: Option<[u8; 32]>,
    /// Covers the page with hardly any edges.
    pub smooth_background: bool,
    /// The part below an empty top.
    pub blank_top: Option<BBox>,
    /// Panels that this image is the frame or the shadow of.
    pub inner: Vec<BBox>,
    pub shadow_ink: Option<BBox>,
    /// A pale band behind several panels.
    pub quiet_backdrop: bool,
    /// Images below that this one covers completely.
    pub occluded: Vec<BBox>,
    /// Images below that this one mostly paints over.
    pub repainted: Vec<BBox>,
    /// A screen and the frame it is shown in.
    pub pair: Option<(BBox, BBox)>,
    /// The number of the image among those in forms.
    pub form_raster: Option<usize>,
}

const MAX_FINGERPRINT_BYTES: usize = 16 << 20;

pub fn metadata(page: &Page, raw: Raw) -> Option<sys::ImageMetadata> {
    let mut data = sys::ImageMetadata::default();
    // SAFETY: the image belongs to the page, which is open.
    (unsafe { (page.fns().FPDFImageObj_GetImageMetadata)(raw, page.raw(), &mut data) } != 0).then_some(data)
}

/// The number of pixels, if it is known and not zero.
pub fn pixel_count(page: &Page, raw: Raw) -> Option<u64> {
    metadata(page, raw).map(|m| u64::from(m.width) * u64::from(m.height)).filter(|n| *n > 0)
}

pub fn decoded(page: &Page, raw: Raw) -> Option<Pixels> {
    // SAFETY: the image belongs to the page, which is open.
    Pixels::take(page, unsafe { (page.fns().FPDFImageObj_GetBitmap)(raw) })
}

fn fingerprint(page: &Page, raw: Raw) -> Option<[u8; 32]> {
    let data = metadata(page, raw).filter(|m| m.width > 0 && m.height > 0)?;
    let get = page.fns().FPDFImageObj_GetImageDataRaw;
    // SAFETY: the image belongs to the page, which is open, and the buffer has the
    // size that is given.
    let size = unsafe { get(raw, std::ptr::null_mut(), 0) } as usize;
    if size == 0 || size > MAX_FINGERPRINT_BYTES {
        return None;
    }
    let mut buffer = vec![0u8; size];
    // SAFETY: the image belongs to the page, which is open, and the buffer has the
    // size that is given.
    let read = unsafe { get(raw, buffer.as_mut_ptr().cast(), size as _) } as usize;
    if read == 0 || read > size {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(format!("{}:{}:", data.width, data.height));
    hash.update(&buffer[..read]);
    Some(hash.finalize().into())
}

/// Hardly any neighbours differ in a small copy of the image.
fn is_smooth(pixels: &Pixels) -> bool {
    let small = resize(&pixels.rgb(), 64, 64, Filter::Bicubic).data;
    let differs = |a: usize, b: usize| small[a].iter().zip(&small[b]).any(|(x, y)| x.abs_diff(*y) > 12);
    let mut edges = 0;
    for y in 0..63 {
        for x in 0..63 {
            let at = y * 64 + x;
            edges += usize::from(differs(at, at + 1)) + usize::from(differs(at, at + 64));
        }
    }
    edges as f64 / (63.0 * 63.0 * 2.0) <= 0.015
}

fn look(page: &Page, raw: Raw, matrix: &Matrix, bbox: BBox, frame: &Frame) -> (bool, Option<BBox>) {
    let page_area = geom::area(frame.bbox);
    let Some(count) = pixel_count(page, raw) else { return (false, None) };
    let covers = page_area > 0.0 && geom::area(bbox) >= 0.95 * page_area && count <= 16_000_000;
    let [a, b, c, d, ..] = *matrix;
    let upright = frame.rotation == 0 && a > 0.0 && d > 0.0 && b.abs() + c.abs() <= 1e-6 && count <= 4_000_000;
    let full = objects::image_box(matrix, frame).filter(|full| upright && (full[1] - bbox[1]).abs() <= 0.5);
    if !covers && full.is_none() {
        return (false, None);
    }
    let Some(pixels) = decoded(page, raw) else { return (false, None) };
    let blank_top = full.and_then(|full| {
        let share = pixels.blank_top();
        let top = full[1] + share * (full[3] - full[1]);
        (share != 0.0 && top < bbox[3]).then_some([bbox[0], top, bbox[2], bbox[3]])
    });
    (covers && is_smooth(&pixels), blank_top)
}

/// Where a page has images, from the top.
pub fn boxes(page: &Page, frame: &Frame) -> Vec<BBox> {
    let members = objects::members(page, PAGEOBJ_IMAGE).into_iter();
    let mut out: Vec<BBox> = members.filter_map(|member| visible_box(&member, frame)).collect();
    out.sort_by(geom::reading_order);
    out
}

fn visible_box(member: &Member, frame: &Frame) -> Option<BBox> {
    objects::image_box(&member.matrix, frame).and_then(|b| objects::clipped(b, member.clip, frame))
}

pub fn read(page: &Page, frame: &Frame, form_rasters: &HashMap<usize, usize>) -> Vec<ImageInfo> {
    let mut infos = Vec::new();
    let mut members: Vec<Member> = Vec::new();
    for member in objects::members(page, PAGEOBJ_IMAGE) {
        let Some(bbox) = visible_box(&member, frame) else { continue };
        let (smooth_background, blank_top) = look(page, member.raw, &member.matrix, bbox, frame);
        infos.push(ImageInfo {
            bbox,
            fingerprint: fingerprint(page, member.raw),
            smooth_background,
            blank_top,
            inner: Vec::new(),
            shadow_ink: None,
            quiet_backdrop: false,
            occluded: Vec::new(),
            repainted: Vec::new(),
            pair: None,
            form_raster: form_rasters.get(&(member.raw as usize)).copied(),
        });
        members.push(member);
    }
    if infos.len() > 1 && frame.rotation == 0 {
        rasters::relate(page, frame, &members, &mut infos);
    }
    infos.sort_by(|a, b| geom::reading_order(&a.bbox, &b.bbox));
    infos
}
