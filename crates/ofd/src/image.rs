//! Pictures on pages: the port of `images.py`.

use std::collections::HashMap;

use blocks::block::Picture;
use pictures::Pixels;
use pyext::log::Logger;
use xml::Element;

use crate::geometry::{Affine, BBox, common, full_angle, parse_box, transformed};
use crate::package::{Package, is_false, number};
use crate::resources::{Resources, Style};
use crate::scene::Context;
use crate::{Error, Result, wrong};

const LOG: Logger = Logger("ofd");
const JBIG2: &[u8] = b"\x97JB2\r\n\x1a\n";
const MAX_SIDE: usize = 8192;
const MAX_PIXELS: usize = 16_000_000;

#[derive(Clone)]
pub struct Image {
    pub bbox: BBox,
    /// `None` if it cannot be shown.
    pub picture: Option<Picture>,
    pub order: usize,
}

type Rgba = imgops::Image<[u8; 4]>;

/// Pictures by their part, how far they cover, and their quarter turns.
type Known = HashMap<(String, u8, u8), Option<Picture>>;

pub struct Images<'a> {
    package: &'a Package<'a>,
    known: Known,
}

fn png(image: &Rgba) -> Option<Picture> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.w as u32, image.h as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().ok()?.write_image_data(image.data.as_flattened()).ok()?;
    Some(Picture { format: "png".into(), data: out.into() })
}

/// `image.convert("RGBA")`
fn rgba(data: &[u8], pixels: &Pixels) -> Rgba {
    match pixels {
        Pixels::Rgba(image) => image.clone(),
        Pixels::GrayAlpha(image) => {
            imgops::Image::from_vec(image.w, image.h, image.data.iter().map(|&[v, a]| [v, v, v, a]).collect())
        }
        _ => pictures::transparent(data, pixels).unwrap_or_else(|| {
            let image = pixels.to_rgb();
            imgops::Image::from_vec(image.w, image.h, image.data.iter().map(|&[r, g, b]| [r, g, b, 255]).collect())
        }),
    }
}

/// The picture as JPEG, or as PNG if parts of it are transparent.
fn convert(data: &[u8], alpha: u8, turns: u8) -> Result<Option<Picture>> {
    let picture = match pictures::open(data) {
        Ok(picture) => picture,
        Err(e @ pictures::Error::Unforeseen(_)) => return wrong(e.to_string()),
        Err(_) => return Ok(None),
    };
    let (w, h) = picture.size();
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE || w * h > MAX_PIXELS {
        return Ok(None);
    }
    // Those numbers are what Exif has for quarter turns to the right.
    let turn = |pixels: Pixels| if turns == 0 { pixels } else { pixels.turned([1, 6, 3, 8][usize::from(turns)]) };
    let is_clear = match &picture.pixels {
        Pixels::Rgba(_) | Pixels::GrayAlpha(_) => true,
        pixels @ Pixels::Indexed(..) => pictures::transparent(data, pixels).is_some(),
        _ => false,
    };
    if alpha == 255 && !is_clear {
        let file = imgops::encode_jpeg(&turn(picture.pixels).to_rgb());
        let file = match pictures::comment(data) {
            Some(comment) => imgops::with_comment(file, &comment),
            None => file,
        };
        return Ok(Some(Picture { format: "jpeg".into(), data: file.into() }));
    }
    let mut image = rgba(data, &picture.pixels);
    if alpha < 255 {
        let table: Vec<u8> =
            (0..256).map(|value| pyext::round0(f64::from(value * i32::from(alpha)) / 255.0) as u8).collect();
        image.data.iter_mut().for_each(|pixel| pixel[3] = table[usize::from(pixel[3])]);
    }
    Ok(match turn(Pixels::Rgba(image)) {
        Pixels::Rgba(image) => png(&image),
        _ => None,
    })
}

impl<'a> Images<'a> {
    pub fn new(package: &'a Package<'a>) -> Self {
        Self { package, known: HashMap::new() }
    }

    /// The picture of an object. `None` if it cannot be seen.
    pub fn read(
        &mut self,
        object: &Element,
        context: &Context,
        resources: &Resources,
        style: &Style,
        order: usize,
    ) -> Result<Option<Image>> {
        if is_false(style.visible.as_deref().unwrap_or("true")) {
            return Ok(None);
        }
        let bbox = object.attr("Boundary").and_then(parse_box);
        let bbox = bbox.and_then(|bbox| common(transformed(bbox, &context.transform)?, context.clip));
        let Some(bbox) = bbox else { return Ok(None) };
        let id = object.attr("ResourceID").filter(|id| !id.is_empty()).or_else(|| object.attr("ResouceID"));
        let Some(part) = resources.media(number(id)) else {
            // Python sees a difference between no number and an empty one.
            return match id {
                Some(_) => wrong("a picture is missing"),
                None => Ok(Some(Image { bbox, picture: None, order })),
            };
        };
        let own = Affine::parse(object.attr("CTM")).unwrap_or(Affine::NONE);
        let angle = full_angle(context.transform.compose(&own).angle());
        let alpha = style.alpha.as_deref().filter(|alpha| !alpha.is_empty()).map_or(Some(255.0), pyext::parse_float);
        let alpha = match alpha {
            Some(alpha) if alpha.is_infinite() => return wrong("a picture covers without end"),
            Some(alpha) if !alpha.is_nan() => alpha.clamp(0.0, 255.0) as u8,
            _ => 255,
        };
        let key = (part.to_string(), alpha, (angle / 90) as u8);
        if angle % 90 != 0 {
            self.package.asset(part).map_err(missing)?;
            LOG.warning("a slanted picture is left out");
            return Ok(Some(Image { bbox, picture: None, order }));
        }
        if !self.known.contains_key(&key) {
            let data = self.package.asset(part).map_err(missing)?;
            let picture = if data.starts_with(JBIG2) { None } else { convert(&data, alpha, key.2)? };
            if picture.is_none() {
                LOG.warning(&format!("the picture {part:?} cannot be shown"));
            }
            self.known.insert(key.clone(), picture);
        }
        Ok(Some(Image { bbox, picture: self.known[&key].clone(), order }))
    }
}

fn missing(e: Error) -> Error {
    Error::Unusable(format!("a picture cannot be read: {e}"))
}
