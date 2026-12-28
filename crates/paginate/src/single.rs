//! Pages of a PDF file that are one picture: the port of
//! `document/_single_image_pdf.py`. Such a picture is divided as it is.

use imgops::{Gray, Image, Rgb};
use pdfdoc::Document;
use pdfobj::{Dict, File, Object, Stream};
use pictures::{Pixels, Profile};

use crate::image::{PERCEPTUAL, Prepared, Upright, divide, prepare, rgb_profile};
use crate::plan::{MOST_IN_MEMORY, Options, Protected, sha256};
use crate::stop::{Step, Stop, invalid, limit, unsupported};
use crate::streams::{dict_of, inflate, is_name, read};
use crate::{Error, streams};

const MOST_BYTES: usize = 256 << 20;
const MOST_CONTENT: usize = 65536;
const MOST_OPERATIONS: usize = 4096;
const MOST_STREAMS: usize = 16;
const MOST_DEPTH: usize = 32;
/// Pictures in the middle of a page only count from this width.
const LEAST_WIDTH: i64 = 400;
const INTENTS: [&str; 4] = [PERCEPTUAL, "RelativeColorimetric", "AbsoluteColorimetric", "Saturation"];

/// Where a picture is on its page: width, height, left and bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub size: [f64; 2],
    pub at: [f64; 2],
}

pub struct Single {
    pub prepared: Prepared,
    pub place: Place,
}

/// `math.isclose`
fn is_close(a: f64, b: f64, relative: f64, absolute: f64) -> bool {
    a == b || (a - b).abs() <= (relative * a.abs().max(b.abs())).max(absolute)
}

fn are_same(a: &[f64], b: &[f64]) -> bool {
    a.iter().zip(b).all(|(a, b)| is_close(*a, *b, 1e-8, 1e-6))
}

/// Numbers of the geometry; what is none makes the page another case.
fn geometry<const N: usize>(values: &[Object]) -> Step<[f64; N]> {
    let numbers = streams::numbers::<N>(values).or_else(|_| unsupported("invalid_geometry"))?;
    if numbers.iter().all(|v| v.is_finite()) { Ok(numbers) } else { unsupported("invalid_geometry") }
}

/// The page's box if all of it is seen and nothing lies on it.
fn page_box(file: &File, page: &Dict) -> Step<[f64; 4]> {
    if ["Annots", "Group", "AA", "VP"].iter().any(|key| page.has(key)) {
        return unsupported("page_overlays_or_annotations");
    }
    let is_plain = |key: &str, allowed: &[f64], default: f64| {
        file.get(page, key).map_or(Some(default), |v| v.number()).is_some_and(|v| allowed.contains(&v))
    };
    if !is_plain("Rotate", &[0.0, 90.0, 180.0, 270.0], 0.0) || !is_plain("UserUnit", &[1.0], 1.0) {
        return unsupported("rotated_or_scaled_page");
    }
    let read = |key: &str| -> Step<Option<[f64; 4]>> {
        let Some(value) = file.get(page, key) else { return Ok(None) };
        let values: Vec<Object> = value.array().ok_or(Stop::Broken)?.iter().map(|v| file.resolve(v)).collect();
        geometry(&values).map(Some)
    };
    let media = read("MediaBox")?.ok_or(Stop::Broken)?;
    if media[2] <= media[0] || media[3] <= media[1] {
        return unsupported("unsupported_media_box");
    }
    match read("CropBox")? {
        Some(crop) if !are_same(&crop, &media) => unsupported("cropped_page"),
        _ => Ok(media),
    }
}

/// The intent after a graphics state that changes nothing else about a
/// picture.
fn intent_of_state(file: &File, resources: &Dict, operands: &[Object], intent: String) -> Step<String> {
    let states = dict_of(file, resources, "ExtGState");
    let state = match operands {
        [Object::Name(name)] => states.0.iter().find(|(key, _)| key == name).map(|(_, state)| file.resolve(state)),
        _ => None,
    };
    let Some(Object::Dict(state)) = state else { return unsupported("unsupported_extgstate") };
    let mut intent = intent;
    for (key, value) in &state.0 {
        let value = file.resolve(value);
        let is_fine = match &key[..] {
            b"ca" | b"CA" => value.number() == Some(1.0),
            b"BM" => value.is_name("Normal") || matches!(value.array(), Some([one]) if one.is_name("Normal")),
            b"AIS" | b"SA" => matches!(value, Object::Bool(_)),
            b"OP" | b"op" => value == Object::Bool(false),
            b"RI" => match INTENTS.iter().find(|intent| value.is_name(intent)) {
                Some(found) => {
                    intent = (*found).into();
                    true
                }
                None => false,
            },
            b"Type" => value.is_name("ExtGState"),
            b"SMask" => value.is_name("None"),
            b"OPM" => value.number() == Some(0.0),
            _ => false,
        };
        if !is_fine {
            return unsupported("unsupported_extgstate");
        }
    }
    Ok(intent)
}

/// The content of the page, if it is short.
fn content(file: &File, page: &Dict) -> Step<Vec<u8>> {
    let parts = match file.get(page, "Contents") {
        None => return unsupported("missing_image_drawing"),
        Some(Object::Array(parts)) => parts,
        Some(one) => vec![one],
    };
    if parts.len() > MOST_STREAMS {
        return limit("Too many PDF content streams");
    }
    let mut out = Vec::new();
    for part in &parts {
        let Object::Stream(stream) = file.resolve(part) else { return Err(Stop::Broken) };
        out.extend(read(file, &stream, MOST_CONTENT - out.len())?);
        out.push(b'\n');
        if out.len() > MOST_CONTENT {
            return limit("PDF content exceeds adaptation budget");
        }
    }
    Ok(out)
}

/// A clip is a rectangle, then `W`, then `n`.
#[derive(PartialEq)]
enum Clip {
    None,
    Rectangle,
    Set,
}

struct Drawing {
    image: Stream,
    place: Place,
    intent: String,
}

/// The only picture of the page. With `is_inside` it may leave a margin.
fn drawing(file: &File, page: &Dict, [x0, y0, x1, y1]: [f64; 4], is_inside: bool) -> Step<Drawing> {
    let Some(resources) = file.get(page, "Resources") else { return unsupported("missing_image_resources") };
    let resources = resources.dict().ok_or(Stop::Broken)?;
    let is_known = |key: &[u8]| [&b"XObject"[..], b"ProcSet", b"ExtGState"].contains(&key);
    if !resources.0.iter().all(|(key, _)| is_known(key)) {
        return unsupported("additional_resources");
    }
    if !resources.has("XObject") {
        return unsupported("missing_image_resources");
    }
    let objects = file.get_dict(resources, "XObject").ok_or(Stop::Broken)?;
    let [(name, object)] = &objects.0[..] else { return unsupported("image_object_count") };
    let object = file.resolve(object);
    if !object.dict().ok_or(Stop::Broken)?.raw("Subtype").is_some_and(|v| v.is_name("Image")) {
        return unsupported("form_or_nonimage_object");
    }
    let Object::Stream(image) = object else { return Err(Stop::Broken) };
    let content = content(file, page)?;
    let whole = [x1 - x0, y1 - y0];
    let mut now = (Place { size: [1.0, 1.0], at: [0.0, 0.0] }, INTENTS[1].to_string());
    let mut stack = Vec::new();
    let mut drawn = None;
    let mut clip = Clip::None;
    let mut count = 0;
    pdfobj::operations_until(&content, |operator, operands, _| {
        count += 1;
        if count > MOST_OPERATIONS {
            return limit("Too many PDF drawing operations");
        }
        let (Place { size: [a, d], at: [e, f] }, intent) = now.clone();
        match (&clip, operator, &operands[..]) {
            (Clip::Rectangle, b"W" | b"W*", []) => clip = Clip::Set,
            (Clip::Set, b"n", []) => clip = Clip::None,
            (Clip::Rectangle | Clip::Set, ..) => return unsupported("unsupported_clip_path"),
            (_, b"q", []) => {
                if stack.len() >= MOST_DEPTH {
                    return limit("PDF graphics stack exceeds adaptation budget");
                }
                stack.push(now.clone());
            }
            (_, b"Q", []) => match stack.pop() {
                Some(before) => now = before,
                None => return unsupported("unbalanced_graphics_stack"),
            },
            (_, b"cm", _) => {
                let [ma, mb, mc, md, me, mf] = geometry(&operands)?;
                if mb != 0.0 || mc != 0.0 || ma <= 0.0 || md <= 0.0 {
                    return unsupported("rotated_or_reflected_image");
                }
                now.0 = Place { size: [a * ma, d * md], at: [a * me + e, d * mf + f] };
            }
            (_, b"gs", _) => now.1 = intent_of_state(file, resources, &operands, intent)?,
            (_, b"ri", [name]) if INTENTS.iter().any(|intent| name.is_name(intent)) => {
                now.1 = String::from_utf8_lossy(name.name().unwrap_or_default()).into();
            }
            (_, b"re", _) => {
                let [x, y, w, h] = geometry(&operands)?;
                if !are_same(&[a * x + e, d * y + f, a * w, d * h], &[x0, y0, whole[0], whole[1]]) {
                    return unsupported("partial_clip_or_path");
                }
                clip = Clip::Rectangle;
            }
            (_, b"Do", [Object::Name(used)]) if used == name => {
                let is_covered = if is_inside {
                    x0 - 1e-3 <= e && e + a <= x1 + 1e-3 && y0 - 1e-3 <= f && f + d <= y1 + 1e-3
                } else {
                    are_same(&[a, d, e, f], &[whole[0], whole[1], x0, y0])
                };
                if drawn.is_some() || !is_covered {
                    return unsupported("repeated_or_partial_image");
                }
                drawn = Some(now.clone());
            }
            _ => return unsupported("additional_drawing_or_unsupported_operator"),
        }
        Ok(())
    })?;
    match drawn {
        Some((place, intent)) if stack.is_empty() && clip == Clip::None => Ok(Drawing { image, place, intent }),
        _ => unsupported("incomplete_image_drawing"),
    }
}

/// Undoes the filters of PNG files, which PDF files have too.
fn unpredicted(file: &File, image: &Stream, [w, h]: [usize; 2], colors: usize) -> Step<Vec<u8>> {
    let raw = |key: &str| file.get(&image.dict, key);
    let parameters = match (raw("Filter"), raw("DecodeParms")) {
        (Some(Object::Array(_)), Some(Object::Array(items))) if items.len() == 1 => file.resolve(&items[0]),
        (Some(Object::Array(_)), Some(Object::Array(_))) => return unsupported("unsupported_image_predictor"),
        (Some(Object::Array(_)), _) | (_, Some(Object::Array(_))) => {
            return unsupported("mismatched_filter_parameters");
        }
        (_, value) => value.ok_or(Stop::Broken)?,
    };
    let Object::Dict(parameters) = parameters else { return unsupported("unsupported_image_predictor") };
    let known = [("Predictor", 1), ("Colors", 1), ("Columns", 1), ("BitsPerComponent", 8)];
    let is_known = |key: &[u8]| known.iter().any(|(name, _)| name.as_bytes() == key);
    let values = known.map(|(key, default)| file.get(&parameters, key).map_or(Some(default), |v| v.int()));
    let expected = [colors as i64, w as i64, 8].map(Some);
    let is_usual = parameters.0.iter().all(|(key, _)| is_known(key))
        && values[0].is_some_and(|predictor| (10..16).contains(&predictor))
        && values[1..] == expected;
    if !is_usual {
        return unsupported("unsupported_image_predictor");
    }
    let row = w * colors;
    let packed = inflate(&image.raw, (row + 1) * h)?;
    if packed.len() != (row + 1) * h {
        return invalid("Incorrect predicted PDF image length");
    }
    let mut out = vec![0; row * h];
    let mut above = vec![0; row];
    for (line, to) in packed.chunks_exact(row + 1).zip(out.chunks_exact_mut(row)) {
        to.copy_from_slice(&line[1..]);
        for i in 0..row {
            let left = if i >= colors { to[i - colors] } else { 0 };
            let corner = if i >= colors { above[i - colors] } else { 0 };
            let guess = match line[0] {
                0 => break,
                1 => left,
                2 => above[i],
                3 => ((u16::from(left) + u16::from(above[i])) / 2) as u8,
                4 => {
                    let [l, u, c] = [left, above[i], corner].map(i32::from);
                    let (a, b, c) = ((u - c).abs(), (l - c).abs(), (l + u - 2 * c).abs());
                    if a <= b && a <= c {
                        left
                    } else if b <= c {
                        above[i]
                    } else {
                        corner
                    }
                }
                _ => return invalid("Invalid PNG row filter in PDF image"),
            };
            to[i] = to[i].wrapping_add(guess);
        }
        above.copy_from_slice(to);
    }
    Ok(out)
}

enum Samples {
    /// A JPEG file.
    Jpeg(Vec<u8>),
    Raw(Pixels),
}

fn samples(file: &File, drawing: &Drawing, options: &Options, is_inside: bool) -> Step<(Samples, Option<Vec<u8>>)> {
    let Drawing { image, place, intent } = drawing;
    let entry = |key: &str| file.get(&image.dict, key);
    if ["Mask", "SMask", "SMaskInData", "Decode", "Alternates", "OPI", "OC"].iter().any(|key| image.dict.has(key)) {
        return unsupported("image_mask_or_interpretation");
    }
    let filter = streams::filter(file, image).or_else(|_| unsupported("unsupported_image_filter"))?;
    let is_jpeg = is_name(&filter, "DCTDecode");
    if filter.is_some() && !is_jpeg && !is_name(&filter, "FlateDecode") {
        return unsupported("unsupported_image_filter");
    }
    for (key, why) in [("ImageMask", "unsupported_image_samples"), ("Interpolate", "interpolated_image")] {
        if entry(key).is_some_and(|value| value != Object::Bool(false)) {
            return unsupported(why);
        }
    }
    if entry("BitsPerComponent").and_then(|v| v.number()) != Some(8.0) {
        return unsupported("unsupported_image_samples");
    }
    let side = |key: &str| entry(key).and_then(|v| v.int()).and_then(|v| usize::try_from(v).ok()).filter(|v| *v > 0);
    let (Some(w), Some(h)) = (side("Width"), side("Height")) else {
        return invalid("Invalid PDF image dimensions");
    };
    let count = w.saturating_mul(h);
    if count > options.max_source_pixels {
        return limit("PDF image exceeds max_source_pixels");
    }
    if count > MOST_IN_MEMORY {
        return unsupported("image_exceeds_in_memory_pixel_budget");
    }
    let [width, height] = place.size;
    if !is_close(width, height * w as f64 / h as f64, 1e-6, if is_inside { 1e-3 } else { 0.0 }) {
        return unsupported("nonuniform_image_scale");
    }
    let mut color = entry("ColorSpace").ok_or(Stop::Broken)?;
    let mut profile = None;
    if let Object::Array(items) = &color
        && let [kind, icc] = &items[..]
        && file.resolve(kind).is_name("ICCBased")
    {
        let Object::Stream(icc) = file.resolve(icc) else { return Err(Stop::Broken) };
        let alternate = file.get(&icc.dict, "Alternate");
        let is_rgb = file.get(&icc.dict, "N").and_then(|v| v.number()) == Some(3.0)
            && (alternate.is_none() || is_name(&alternate, "DeviceRGB"))
            && !icc.dict.has("Range");
        if !is_rgb {
            return unsupported("unsupported_icc_space");
        }
        profile = Some(read(file, &icc, 4 << 20)?);
        let used = entry("Intent").unwrap_or_else(|| pdfobj::build::name(intent));
        let allowed = if is_inside { &INTENTS[..] } else { &INTENTS[..1] };
        if !allowed.iter().any(|intent| used.is_name(intent)) {
            return unsupported("unsupported_icc_rendering_intent");
        }
        color = pdfobj::build::name("DeviceRGB");
    }
    let is_gray = color.is_name("DeviceGray");
    if !is_gray && !color.is_name("DeviceRGB") {
        return unsupported("unsupported_image_color_space");
    }
    let has_parameters = image.dict.has("DecodeParms");
    if has_parameters && !is_name(&filter, "FlateDecode") {
        return unsupported("stream_decode_parameters");
    }
    if is_jpeg {
        let data = &image.raw;
        let picture = pictures::open(data).map_err(|e| Error::Invalid(e.to_string()))?;
        let mode = if is_gray { "L" } else { "RGB" };
        if pictures::format(data) != Some("JPEG") || picture.size() != (w, h) || picture.pixels.mode() != mode {
            return unsupported("jpeg_sample_mismatch");
        }
        if pictures::exif_orientation(data).unwrap_or(1) != 1 {
            return unsupported("jpeg_exif_orientation");
        }
        let own = match pictures::profile(data) {
            Profile::Icc(own) => Some(own),
            Profile::None | Profile::Damaged => None,
        };
        if own != profile {
            return unsupported("jpeg_pdf_color_profile_mismatch");
        }
        if let Some(profile) = &profile {
            rgb_profile(profile.clone())?;
        }
        return Ok((Samples::Jpeg(data.clone()), profile));
    }
    let colors = if is_gray { 1 } else { 3 };
    let data =
        if has_parameters { unpredicted(file, image, [w, h], colors)? } else { read(file, image, count * colors)? };
    if data.len() != count * colors {
        return invalid("PDF image length does not match declared dimensions");
    }
    let pixels = if is_gray {
        Pixels::Gray(Gray::from_vec(w, h, data))
    } else {
        Pixels::Rgb(Rgb::from_vec(w, h, data.as_chunks().0.to_vec()))
    };
    Ok((Samples::Raw(pixels), profile))
}

/// Whether a picture, as it is seen on its page, is wide enough and too long
/// for one page.
pub fn is_long_image(file: &File, image: &Dict, rotation: f64, options: &Options) -> bool {
    let side = |key: &str| file.get(image, key).and_then(|v| v.int());
    let (Some(mut w), Some(mut h)) = (side("Width"), side("Height")) else { return false };
    if rotation == 90.0 || rotation == 270.0 {
        std::mem::swap(&mut w, &mut h);
    }
    w >= LEAST_WIDTH && h as f64 > w as f64 * options.target_ratio * 1.5
}

/// The pixels of the picture that a file is, if they are just what is seen on
/// its only page, in colour, not turned, and at least `least_width` wide.
pub fn read_single_picture(document: &Document, least_width: usize, most_pixels: usize) -> Option<Rgb> {
    if document.data().len() > MOST_BYTES || document.pdf.is_encrypted() {
        return None;
    }
    let file = document.file().filter(|file| !file.is_flawed())?;
    let [page] = &file.pages[..] else { return None };
    let root = dict_of(file, &file.trailer, "Root");
    let rotation = file.get(&page.dict, "Rotate").map_or(Some(0.0), |v| v.number());
    if root.has("AcroForm") || root.has("OCProperties") || rotation != Some(0.0) {
        return None;
    }
    let drawing = drawing(file, &page.dict, page_box(file, &page.dict).ok()?, false).ok()?;
    let entry = |key: &str| file.get(&drawing.image.dict, key);
    let is_wide = entry("Width").and_then(|v| v.int()).is_some_and(|width| width >= least_width as i64);
    if !is_wide || !is_name(&entry("ColorSpace"), "DeviceRGB") {
        return None;
    }
    let options = Options { max_source_pixels: most_pixels, ..Options::default() };
    let pixels = match samples(file, &drawing, &options, false).ok()?.0 {
        Samples::Jpeg(data) => pictures::open(&data).ok()?.pixels,
        Samples::Raw(pixels) => pixels,
    };
    if let Pixels::Rgb(image) = pixels { Some(image) } else { None }
}

/// Divides the picture that a page is. With `is_inside` it may leave a margin,
/// but then has to be a long one. [`Stop::Unsupported`] if the page is more
/// than a picture.
pub fn read_page(file: &File, page: &Dict, options: &Options, is_inside: bool) -> Step<Single> {
    let within = page_box(file, page)?;
    let drawing = match drawing(file, page, within, is_inside) {
        // Pages with more content are more than a picture.
        Err(Stop::Fatal(Error::Limit(_))) => return unsupported("drawing_probe_limit"),
        drawing => drawing?,
    };
    let rotation = file.get(page, "Rotate").and_then(|v| v.number()).unwrap_or(0.0);
    if is_inside && !is_long_image(file, &drawing.image.dict, rotation, options) {
        return unsupported("embedded_image_not_long");
    }
    let (samples, profile) = samples(file, &drawing, options, is_inside)?;
    let intent = match file.get(&drawing.image.dict, "Intent") {
        _ if !is_inside => PERCEPTUAL.to_string(),
        Some(own) => String::from_utf8_lossy(own.name().ok_or(Stop::Broken)?).into(),
        None => drawing.intent.clone(),
    };
    // Clockwise, as orientations of Exif.
    let turn = match rotation as i64 {
        90 => 6,
        180 => 3,
        270 => 8,
        _ => 1,
    };
    let place = drawing.place;
    let pixels = match samples {
        Samples::Jpeg(data) if turn == 1 => {
            let prepared = prepare(&data, options, Protected::default(), &intent, false)?;
            return Ok(Single { prepared, place });
        }
        Samples::Jpeg(data) => pictures::open(&data).map_err(|e| Error::Invalid(e.to_string()))?.pixels,
        Samples::Raw(pixels) => pixels,
    };
    let pixels = if turn == 1 { pixels } else { pixels.turned(turn) };
    let mode = pixels.mode();
    let image = match pixels {
        Pixels::Rgb(image) => image,
        pixels => pixels.to_rgb(),
    };
    let profile = match profile {
        Some(profile) if mode == "RGB" => rgb_profile(profile)?,
        _ => None,
    };
    let source = Upright {
        original_size: [image.w, image.h],
        sha256: sha256(image.data.as_flattened()),
        image: Image { w: image.w, h: image.h, data: image.data },
        mode,
        orientation: 1,
        profile,
        jpeg: None,
        can_have_folds: false,
    };
    let mut prepared = divide(source, options, Protected::default(), "image-pagination-v9")?;
    prepared.set_intent(&intent);
    Ok(Single { prepared, place })
}
