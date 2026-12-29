//! Pictures of pages and of places on them, for who wants to see them.

use blocks::block::BBox;
use cores::Content;
use imgops::{encode_webp, encode_webp_alpha};
use paginate::image::{Prepared, single_page};
use pdfdoc::Document;
use pdfdoc::render::Options;
use pictures::{Picture, Pixels};
use serde::Serialize;
use serde_json::Value;
use wire::{Broken, Bytes, Wire};

use crate::apart::{self, Held, Task};
use crate::error::{Error, Result};
use crate::pdf::Stop;
use crate::visuals;

/// How a picture is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Jpeg,
    Png,
    Webp,
}

wire::choice! { Format { Jpeg, Png, Webp } }

impl Format {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "jpeg" => Self::Jpeg,
            "png" => Self::Png,
            "webp" => Self::Webp,
            _ => return None,
        })
    }
}

/// A picture as a file.
pub struct Shot {
    pub data: Vec<u8>,
    pub format: Format,
    pub size: [usize; 2],
}

wire::record! { Shot { data, format, size } }

/// What a file is whose pages are drawn.
pub enum Sheets {
    Pdf,
    /// A picture, which is one page.
    Picture,
    /// A picture that became a page by this plan before.
    Planned(Value),
}

/// A page of a file, or a place on it in shares of the page.
pub struct Spot {
    pub sheets: Sheets,
    pub page: usize,
    pub place: Option<BBox>,
    pub format: Format,
}

pub enum Drawn {
    Shot(Shot),
    /// The file has fewer pages.
    NoPage,
    /// The picture does not become the same page any more.
    OtherPlan,
}

impl Wire for Spot {
    fn put(&self, out: &mut Vec<u8>) {
        let (kind, plan) = match &self.sheets {
            Sheets::Pdf => (0u8, String::new()),
            Sheets::Picture => (1, String::new()),
            Sheets::Planned(plan) => (2, plan.to_string()),
        };
        (kind, plan).put(out);
        (self.page, self.place, self.format).put(out);
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        let (kind, plan): (u8, String) = from.get()?;
        let sheets = match kind {
            0 => Sheets::Pdf,
            1 => Sheets::Picture,
            _ => Sheets::Planned(serde_json::from_str(&plan).map_err(|_| Broken)?),
        };
        let (page, place, format) = from.get()?;
        Ok(Self { sheets, page, place, format })
    }
}

impl Wire for Drawn {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::NoPage => out.push(0),
            Self::OtherPlan => out.push(1),
            Self::Shot(shot) => {
                out.push(2);
                shot.put(out);
            }
        }
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        Ok(match from.get::<u8>()? {
            0 => Self::NoPage,
            1 => Self::OtherPlan,
            _ => Self::Shot(from.get()?),
        })
    }
}

fn encoded(picture: Picture, format: Format) -> Result<Shot> {
    let size = picture.size().into();
    let data = match format {
        Format::Jpeg => Some(imgops::encode_jpeg(&picture.pixels.to_rgb())),
        Format::Png => Some(media::encode_png(&picture).map_err(Error::failed)?),
        Format::Webp => match &picture.pixels {
            Pixels::Rgba(image) => encode_webp_alpha(image, 90.0, 0),
            pixels => encode_webp(&pixels.to_rgb(), 90.0, 0),
        },
    };
    let data = data.ok_or_else(|| Error::failed("the picture is too large for its format"))?;
    Ok(Shot { data, format, size })
}

/// The page that a picture became before.
fn page_again(data: &[u8], plan: &Value) -> Option<Vec<u8>> {
    let options = paginate::Options::from_json(plan.get("options")?)?;
    let Prepared { pages, plan: again } = paginate::prepare_image(data, &options).ok()?;
    let again = again.filter(|again| again.page_count() == 1)?.to_json();
    let is_same = ["source_sha256", "width_px", "height_px", "normalized_sha256"].iter().all(|k| again[k] == plan[k]);
    is_same.then(|| pages.to_pdf())
}

pub(crate) fn draw_here(data: Content, spot: &Spot) -> Result<Drawn> {
    let data = match &spot.sheets {
        Sheets::Pdf => data,
        Sheets::Picture => single_page(&data)?.pages.to_pdf().into(),
        Sheets::Planned(plan) => match page_again(&data, plan) {
            Some(pdf) => pdf.into(),
            None => return Ok(Drawn::OtherPlan),
        },
    };
    let document = Document::open(data)?;
    if spot.page >= document.page_count() {
        return Ok(Drawn::NoPage);
    }
    // Not larger for small pages, as they are when a file is converted.
    let mut image = document.draw_with_forms(spot.page, Options { upscale: false, ..Options::default() })?;
    if let Some([x0, y0, x1, y1]) = spot.place {
        let (w, h) = (image.w as f64, image.h as f64);
        let cut = visuals::cut(&image, [x0 * w, y0 * h, x1 * w, y1 * h]);
        image = cut.ok_or_else(|| Error::failed("bbox does not intersect the rendered page"))?;
    }
    encoded(Picture { pixels: Pixels::Rgb(image), frames: 1 }, spot.format).map(Drawn::Shot)
}

pub(crate) fn encode_here(data: &[u8], format: Format) -> Result<Shot> {
    let picture = pictures::open(data).map_err(Error::failed)?;
    if let Some(image) = pictures::transparent(data, &picture.pixels).filter(|_| format == Format::Webp) {
        return encoded(Picture { pixels: Pixels::Rgba(image), frames: 1 }, format);
    }
    encoded(picture, format)
}

/// Draws a page or a place on it.
pub fn draw(file: Held, spot: Spot) -> Result<Drawn> {
    if apart::is_possible() {
        return apart::ask(&Task::Draw(spot), file, None, &Stop::default());
    }
    draw_here(file.content()?, &spot)
}

/// A picture in another format.
pub fn encode(data: &[u8], format: Format) -> Result<Shot> {
    if apart::is_possible() {
        return apart::ask(&Task::Encode(format), Held::Bytes(data), None, &Stop::default());
    }
    encode_here(data, format)
}
