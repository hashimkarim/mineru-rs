//! Pictures of pages and of places on them.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use blocks::block::{BBox, Block, Content};
use blocks::document::Transform;
use blocks::post::Page;
use imgops::{Rgb, encode_webp, encode_webp_alpha};

use mineru::visuals;
use paginate::image::{Prepared, single_page};
use pdfdoc::Document;
use pdfdoc::render::Options;
use pictures::{Picture, Pixels};
use serde::Serialize;
use serde_json::Value;

use crate::Library;
use crate::batches::pdf_path;
use crate::fault::{Fault, Result};
use crate::kinds;
use crate::names::PictureFormat;
use crate::rows::Batch;
use crate::store::now;

/// A picture that was written for a reader.
#[derive(Debug, Serialize)]
pub struct Asset {
    path: String,
    mime_type: &'static str,
    size_bytes: usize,
    width: usize,
    height: usize,
}

pub struct Encoded {
    data: Vec<u8>,
    format: PictureFormat,
    size: (usize, usize),
}

/// Where the pages of a result can be seen.
pub struct Source<'a> {
    pub batch: &'a Batch,
    /// By which a picture became a page.
    pub plan: Option<Value>,
}

/// The place of a block on its page, without its captions and notes.
pub fn place_of(block: &Block) -> Option<BBox> {
    let place = block.body().unwrap_or(block).bbox?;
    let is_place = place.iter().all(|v| v.is_finite()) && place[0] < place[2] && place[1] < place[3];
    is_place.then_some(place)
}

/// The place in the file that became a place on a straightened page.
fn projected(place: BBox, [[a, b, c], [d, e, f], [g, h, i]]: [[f64; 3]; 3]) -> Option<BBox> {
    let [mut left, mut top, mut right, mut bottom] = [1.0f64, 1.0, 0.0, 0.0];
    for x in [place[0], place[2]] {
        for y in [place[1], place[3]] {
            let z = g * x + h * y + i;
            if z <= 1e-6 {
                return None;
            }
            let (u, v) = ((a * x + b * y + c) / z, (d * x + e * y + f) / z);
            if !u.is_finite() || !v.is_finite() {
                return None;
            }
            (left, top, right, bottom) = (left.min(u), top.min(v), right.max(u), bottom.max(v));
        }
    }
    let place = [left.max(0.0), top.max(0.0), right.min(1.0), bottom.min(1.0)];
    (place[0] < place[2] && place[1] < place[3]).then_some(place)
}

/// The page with the places as they are in the file.
pub fn on_file(mut page: Page, transforms: &[Transform]) -> Page {
    fn project(block: &mut Block, matrix: [[f64; 3]; 3]) {
        if let Content::Blocks(children) = &mut block.content {
            children.iter_mut().for_each(|child| project(child, matrix));
        }
        let has_body = block.body().is_some();
        block.bbox = if has_body { block.enclosing() } else { block.bbox.and_then(|place| projected(place, matrix)) };
    }
    if let Some((_, matrix)) = transforms.iter().find(|(index, _)| *index == page.index) {
        page.blocks.iter_mut().for_each(|block| project(block, *matrix));
    }
    page
}

fn encoded(picture: Picture, format: PictureFormat) -> Result<Encoded> {
    let size = picture.size();
    let data = match format {
        PictureFormat::Jpeg => Some(imgops::encode_jpeg(&picture.pixels.to_rgb())),
        PictureFormat::Png => Some(media::encode_png(&picture).map_err(Fault::internal)?),
        PictureFormat::Webp => match &picture.pixels {
            Pixels::Rgba(image) => encode_webp_alpha(image, 90.0, 0),
            pixels => encode_webp(&pixels.to_rgb(), 90.0, 0),
        },
    };
    let data = data.ok_or_else(|| Fault::internal("the picture is too large for its format"))?;
    Ok(Encoded { data, format, size })
}

/// A picture of the document in the format that was asked for.
pub fn encoded_again(data: &[u8], format: PictureFormat) -> Result<Encoded> {
    let picture = pictures::open(data).map_err(Fault::internal)?;
    if let Some(image) = pictures::transparent(data, &picture.pixels).filter(|_| format == PictureFormat::Webp) {
        return encoded(Picture { pixels: Pixels::Rgba(image), frames: 1 }, format);
    }
    encoded(picture, format)
}

impl Encoded {
    /// Writes it where the caller finds it, until temporary files are
    /// removed.
    pub fn write(&self, folder: &Path, name: &str) -> io::Result<Asset> {
        let folder = folder.join("temp").join("read-assets");
        fs::create_dir_all(&folder)?;
        let (mime_type, extension) = match self.format {
            PictureFormat::Jpeg => ("image/jpeg", "jpg"),
            PictureFormat::Png => ("image/png", "png"),
            PictureFormat::Webp => ("image/webp", "webp"),
        };
        let path = folder.join(format!("{name}-{}.{extension}", now()));
        fs::write(&path, &self.data)?;
        let (width, height) = self.size;
        let path = path.to_string_lossy().into_owned();
        Ok(Asset { path, mime_type, size_bytes: self.data.len(), width, height })
    }
}

/// The page that a picture became before.
fn page_again(data: &[u8], plan: &Value) -> Option<Vec<u8>> {
    let options = paginate::Options::from_json(plan.get("options")?)?;
    let Prepared { pages, plan: again } = paginate::prepare_image(data, &options).ok()?;
    let again = again.filter(|again| again.page_count() == 1)?.to_json();
    let is_same = ["source_sha256", "width_px", "height_px", "normalized_sha256"].iter().all(|k| again[k] == plan[k]);
    is_same.then(|| pages.to_pdf())
}

fn stale(message: &str) -> Fault {
    Fault::new("stale_cache", message).at("locator")
}

impl Library {
    /// The file in which the pages of a result are.
    fn pages_file(&self, source: &Source) -> Result<Vec<u8>> {
        let batch = source.batch;
        if self.batches.plan_of(batch).ok().flatten().is_some() {
            return fs::read(pdf_path(&self.batches.path_of(batch))).map_err(|e| match e.kind() {
                ErrorKind::NotFound => stale("Frozen screenshot source is missing. Reparse the document."),
                _ => Fault::internal(e),
            });
        }
        let file = self.store.file_with(&batch.sha256)?.ok_or_else(|| {
            Fault::new("no_accessible_file", "No active source file found for this document.").at("locator")
        })?;
        let extension = if file.ext.is_empty() { kinds::extension(&file.path) } else { file.ext.to_lowercase() };
        let extension = extension.trim_start_matches('.');
        let data = fs::read(&file.path).map_err(Fault::internal)?;
        match &source.plan {
            _ if extension == "pdf" => Ok(data),
            _ if !kinds::is_picture(extension) => {
                let message = "Page and bbox image output is only supported for PDF and image sources.";
                Err(Fault::new("format_not_supported", message).at("format"))
            }
            Some(plan) => {
                page_again(&data, plan).ok_or_else(|| stale("Source image no longer matches its cached plan."))
            }
            None => Ok(single_page(&data).map_err(|e| Fault::internal(format!("{e:?}")))?.pages.to_pdf()),
        }
    }

    /// Draws a page or a place on it.
    pub fn draw(&self, source: &Source, page: i64, place: Option<BBox>, format: PictureFormat) -> Result<Encoded> {
        let document = Document::open(self.pages_file(source)?.into()).map_err(Fault::internal)?;
        if page > document.page_count() as i64 {
            return Err(stale("Cached page is missing from the screenshot source. Reparse the document."));
        }
        let (mut image, _): (Rgb, f64) =
            document.draw(page as usize - 1, Options::default()).map_err(Fault::internal)?;
        if let Some([x0, y0, x1, y1]) = place {
            let (w, h) = (image.w as f64, image.h as f64);
            image = visuals::cut(&image, [x0 * w, y0 * h, x1 * w, y1 * h])
                .ok_or_else(|| Fault::internal("bbox does not intersect the rendered page"))?;
        }
        encoded(Picture { pixels: Pixels::Rgb(image), frames: 1 }, format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_in_the_file() {
        let same = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let place = [0.1, 0.2, 0.3, 0.4];
        assert_eq!(projected(place, same), Some(place));
        let turned = [[0.0, 1.0, 0.0], [-1.0, 0.0, 1.0], [0.0, 0.0, 1.0]];
        assert_eq!(projected(place, turned), Some([0.2, 0.7, 0.4, 0.9]));
        assert_eq!(projected(place, [[1.0, 0.0, 2.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]), None);
    }
}
