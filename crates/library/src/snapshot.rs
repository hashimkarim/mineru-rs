//! Pictures of pages and of places on them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use blocks::block::{BBox, Block, Content};
use blocks::document::Transform;
use blocks::post::Page;
use mineru::apart::Held;
use mineru::shots::{self, Drawn, Sheets, Shot, Spot};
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

/// The same before it is written.
pub struct Encoded(Shot);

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

/// A picture of the document in the format that was asked for.
pub fn encoded_again(data: &[u8], format: PictureFormat) -> Result<Encoded> {
    shots::encode(data, format).map(Encoded).map_err(Fault::internal)
}

impl Encoded {
    /// Writes it where the caller finds it, until temporary files are
    /// removed.
    pub fn write(&self, folder: &Path, name: &str) -> io::Result<Asset> {
        let folder = folder.join("temp").join("read-assets");
        fs::create_dir_all(&folder)?;
        let (mime_type, extension) = match self.0.format {
            PictureFormat::Jpeg => ("image/jpeg", "jpg"),
            PictureFormat::Png => ("image/png", "png"),
            PictureFormat::Webp => ("image/webp", "webp"),
        };
        let path = folder.join(format!("{name}-{}.{extension}", now()));
        fs::write(&path, &self.0.data)?;
        let [width, height] = self.0.size;
        let path = path.to_string_lossy().into_owned();
        Ok(Asset { path, mime_type, size_bytes: self.0.data.len(), width, height })
    }
}

fn stale(message: &str) -> Fault {
    Fault::new("stale_cache", message).at("locator")
}

impl Library {
    /// The file in which the pages of a result are, and what it is.
    fn pages_file(&self, source: &Source) -> Result<(PathBuf, Sheets)> {
        let batch = source.batch;
        if self.batches.plan_of(batch).ok().flatten().is_some() {
            let path = pdf_path(&self.batches.path_of(batch));
            return match path.try_exists() {
                Ok(false) => Err(stale("Frozen screenshot source is missing. Reparse the document.")),
                Ok(true) => Ok((path, Sheets::Pdf)),
                Err(e) => Err(Fault::internal(e)),
            };
        }
        let file = self.store.file_with(&batch.sha256)?.ok_or_else(|| {
            Fault::new("no_accessible_file", "No active source file found for this document.").at("locator")
        })?;
        let extension = if file.ext.is_empty() { kinds::extension(&file.path) } else { file.ext.to_lowercase() };
        let extension = extension.trim_start_matches('.');
        let sheets = match &source.plan {
            _ if extension == "pdf" => Sheets::Pdf,
            _ if !kinds::is_picture(extension) => {
                let message = "Page and bbox image output is only supported for PDF and image sources.";
                return Err(Fault::new("format_not_supported", message).at("format"));
            }
            Some(plan) => Sheets::Planned(plan.clone()),
            None => Sheets::Picture,
        };
        Ok((file.path.into(), sheets))
    }

    /// Draws a page or a place on it.
    pub fn draw(&self, source: &Source, page: i64, place: Option<BBox>, format: PictureFormat) -> Result<Encoded> {
        let (path, sheets) = self.pages_file(source)?;
        let spot = Spot { sheets, page: page as usize - 1, place, format };
        match shots::draw(Held::File(&path), spot).map_err(Fault::internal)? {
            Drawn::Shot(shot) => Ok(Encoded(shot)),
            Drawn::NoPage => Err(stale("Cached page is missing from the screenshot source. Reparse the document.")),
            Drawn::OtherPlan => Err(stale("Source image no longer matches its cached plan.")),
        }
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
