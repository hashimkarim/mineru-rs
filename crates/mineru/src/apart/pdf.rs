//! Small tasks with a PDF, done in a process of their own like conversions.

use blocks::block::BBox;
use blocks::document::Properties;
use imgops::Rgb;
use pdfdoc::Document;

use super::{Task, ask, is_possible};
use crate::error::{Error, Result};
use crate::pdf::Stop;
use crate::{properties, visuals};

/// The same in this process.
pub(super) mod here {
    use super::*;

    fn open(data: &[u8]) -> Result<Document> {
        Ok(Document::open(data.into())?)
    }

    pub fn count(data: &[u8]) -> Result<usize> {
        Ok(open(data)?.page_count())
    }

    pub fn properties(data: &[u8]) -> Result<Properties> {
        Ok(properties::read(&open(data)?))
    }

    pub fn divide(data: &[u8], long: &paginate::Options) -> Result<Option<(Vec<u8>, String)>> {
        let division = paginate::divide_long_pages(&open(data)?, None, long)?;
        Ok(division.map(|division| (division.pdf, division.plan.to_string())))
    }

    pub fn draw(data: &[u8], page: usize, place: Option<BBox>) -> Result<Option<Rgb>> {
        let document = open(data)?;
        if page >= document.page_count() {
            return Ok(None);
        }
        let (image, _) = document.draw(page, Default::default())?;
        let Some([x0, y0, x1, y1]) = place else { return Ok(Some(image)) };
        let (w, h) = (image.w as f64, image.h as f64);
        let cut = visuals::cut(&image, [x0 * w, y0 * h, x1 * w, y1 * h]);
        cut.map(Some).ok_or_else(|| Error::failed("bbox does not intersect the rendered page"))
    }
}

/// The number of pages.
pub fn count(data: &[u8]) -> Result<usize> {
    if is_possible() { ask(&Task::Count, data, None, &Stop::default()) } else { here::count(data) }
}

/// What the file says about itself.
pub fn properties(data: &[u8]) -> Result<Properties> {
    if is_possible() { ask(&Task::Properties, data, None, &Stop::default()) } else { here::properties(data) }
}

/// The file with its long pages divided, and the plan of that. `None` if there
/// are no such pages.
pub fn divide(data: &[u8], long: &paginate::Options) -> Result<Option<(Vec<u8>, String)>> {
    if is_possible() {
        ask(&Task::Divide(long.clone()), data, None, &Stop::default())
    } else {
        here::divide(data, long)
    }
}

/// Draws a page, or a place on it in shares of the page. `None` if there is no
/// such page.
pub fn draw(data: &[u8], page: usize, place: Option<BBox>) -> Result<Option<Rgb>> {
    if is_possible() {
        ask(&Task::Draw { page, place }, data, None, &Stop::default())
    } else {
        here::draw(data, page, place)
    }
}
