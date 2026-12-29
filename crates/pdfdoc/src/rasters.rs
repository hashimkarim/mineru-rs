//! How the images of a page belong together: frames and shadows around
//! panels, backdrops, and images that later ones paint over. Whatever the
//! geometry suggests is checked with the pixels.

use std::collections::{HashMap, HashSet};

use imgops::{Filter, Gray, Image, Rgb, resize};
use pdfium::{PAGEOBJ_IMAGE, Page};

use crate::bitmap::{self, Pixels};
use crate::geom::{self, BBox, Frame};
use crate::images::{ImageInfo, decoded, pixel_count};
use crate::objects::{self, Member};

const MAX_RENDER_EDGE: f64 = 1600.0;
const SAMPLE: usize = 64;
const MAX_PROOFS: usize = 4;
const MAX_CROP_PIXELS: f64 = 1_300_000.0;

pub fn relate(page: &Page, frame: &Frame, members: &[Member], infos: &mut [ImageInfo]) {
    composites(page, frame, members, infos);
    backdrops(page, frame, members, infos);
    occlusions(page, frame, members, infos);
}

/// A box that can be compared and counted.
type Key = [u64; 4];

fn key(b: BBox) -> Key {
    b.map(|v| (v + 0.0).to_bits())
}

fn dimensions(b: BBox) -> (f64, f64) {
    (b[2] - b[0], b[3] - b[1])
}

fn share<T: Copy>(values: &[T], test: impl Fn(T) -> bool) -> f64 {
    values.iter().filter(|v| test(**v)).count() as f64 / values.len() as f64
}

fn spread(p: [u8; 3]) -> u8 {
    p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2])
}

// ---- samples ----

fn sample_alpha(pixels: &Pixels) -> Option<Gray> {
    let alpha = pixels.alpha()?;
    let image = Image::from_vec(alpha.w, alpha.h, alpha.data.iter().map(|v| [*v]).collect());
    let small = resize(&image, SAMPLE, SAMPLE, Filter::Box);
    Some(Image::from_vec(SAMPLE, SAMPLE, small.data.into_iter().map(|[v]| v).collect()))
}

fn rendered(page: &Page, member: &Member) -> Option<Pixels> {
    let fns = page.fns();
    // SAFETY: the image belongs to the page, which is open.
    Pixels::take(page, unsafe { (fns.FPDFImageObj_GetRenderedBitmap)(page.document().raw(), page.raw(), member.raw) })
}

/// A small copy of the image without what the page has around it.
fn intrinsic(page: &Page, member: &Member) -> Option<Rgb> {
    pixel_count(page, member.raw).filter(|n| *n <= 500_000)?;
    Some(resize(&decoded(page, member.raw)?.rgb(), 24, 24, Filter::Box))
}

/// The opacity of the visible part of an image, up to 64 by 64 values.
fn isolated_alpha(page: &Page, member: &Member, bbox: BBox, frame: &Frame) -> Option<Gray> {
    let [a, _, _, d, e, f] = member.matrix;
    let (left, top) = (e.min(e + a) - frame.bbox[0], frame.bbox[3] - f.max(f + d));
    let part =
        [(bbox[0] - left) / a.abs(), (bbox[1] - top) / d.abs(), (bbox[2] - left) / a.abs(), (bbox[3] - top) / d.abs()];
    let alpha = sample_alpha(&rendered(page, member)?)?;
    let [x1, y1, x2, y2] = part.map(|v| pyext::round0(v * SAMPLE as f64).clamp(0.0, SAMPLE as f64) as usize);
    (x2 >= x1 + 16 && y2 >= y1 + 16).then(|| alpha.crop(x1, y1, x2, y2))
}

fn middle(alpha: &Gray) -> Gray {
    alpha.crop(alpha.w / 4, alpha.h / 4, alpha.w - alpha.w.div_ceil(4), alpha.h - alpha.h.div_ceil(4))
}

fn within(page: &Page, member: &Member, limit: u64) -> bool {
    pixel_count(page, member.raw).is_some_and(|n| n <= limit)
}

fn is_opaque(page: &Page, member: &Member, bbox: BBox, frame: &Frame) -> bool {
    within(page, member, 2_000_000)
        && isolated_alpha(page, member, bbox, frame).is_some_and(|a| share(&middle(&a).data, |v| v >= 245) >= 0.95)
}

/// A subject cut out of its surroundings.
fn is_masked(page: &Page, member: &Member, bbox: BBox, frame: &Frame) -> bool {
    within(page, member, 2_000_000)
        && isolated_alpha(page, member, bbox, frame).is_some_and(|a| {
            share(&middle(&a).data, |v| v >= 245) >= 0.6
                && share(&a.data, |v| v >= 245) >= 0.3
                && share(&a.data, |v| v <= 8) >= 0.2
        })
}

// ---- frames, shadows and their panels ----

fn is_margin(outer: BBox, inner: BBox) -> bool {
    let (width, height) = dimensions(outer);
    let gaps = [inner[0] - outer[0], inner[1] - outer[1], outer[2] - inner[2], outer[3] - inner[3]];
    gaps[0] + gaps[1] + gaps[2] + gaps[3] >= 1.0
        && gaps.iter().zip([width, height, width, height]).all(|(gap, span)| 0.0 <= *gap && *gap <= 0.18 * span)
        && gaps[0] + gaps[2] <= 0.23 * width
        && gaps[1] + gaps[3] <= 0.23 * height
}

fn is_eligible(member: &Member, bbox: BBox, frame: &Frame) -> bool {
    let [a, b, c, d, e, f] = member.matrix;
    let [width, height] = frame.size();
    let page = frame.bbox;
    member.depth == 0
        && b.abs() + c.abs() <= 1e-6
        && a.abs().min(d.abs()) >= 16.0
        && a.abs().max(d.abs()) <= MAX_RENDER_EDGE
        && page[0] <= e.min(e + a)
        && e.max(e + a) <= page[2]
        && page[1] <= f.min(f + d)
        && f.max(f + d) <= page[3]
        && geom::area(bbox) < 0.6 * width * height
}

enum Outer {
    Frame,
    Shadow(BBox),
}

fn classify_outer(page: &Page, member: &Member, bbox: BBox, frame: &Frame, colors: Option<&Rgb>) -> Option<Outer> {
    let colors = colors.filter(|c| share(&c.data, |p| spread(p) > 24) <= 0.05)?;
    let alpha = isolated_alpha(page, member, bbox, frame)?;
    let center = middle(&alpha);
    if member.clip.is_some() {
        let hollow = share(&center.data, |v| v > 8) <= 0.05 && share(&alpha.data, |v| v >= 64) >= 0.1;
        return hollow.then_some(Outer::Frame);
    }
    let shade = center.data.iter().map(|v| u64::from(*v)).sum::<u64>() as f64 / center.data.len() as f64;
    let dark = share(&colors.data, |p| p[0].max(p[1]).max(p[2]) > 85) <= 0.05;
    if !dark
        || !(45.0..=200.0).contains(&shade)
        || share(&center.data, |v| (f64::from(v) - shade).abs() > 20.0) > 0.05
        || share(&alpha.data, |v| v <= 12) < 0.05
    {
        return None;
    }
    let ink = tight(&alpha, 32)?;
    let (width, height) = dimensions(bbox);
    let (rows, columns) = (alpha.h as f64, alpha.w as f64);
    Some(Outer::Shadow([
        bbox[0] + ink[0] as f64 / columns * width,
        bbox[1] + ink[1] as f64 / rows * height,
        bbox[0] + ink[2] as f64 / columns * width,
        bbox[1] + ink[3] as f64 / rows * height,
    ]))
}

/// The box around the values from `limit` on.
fn tight(alpha: &Gray, limit: u8) -> Option<[usize; 4]> {
    let mut b = [usize::MAX, usize::MAX, 0, 0];
    for y in 0..alpha.h {
        for (x, _) in alpha.row(y).iter().enumerate().filter(|(_, v)| **v >= limit) {
            b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
        }
    }
    (b[2] > 0).then_some(b)
}

/// How far the wall at the start of the rows reaches in, if it is even.
fn wall(rows: usize, columns: usize, ink: impl Fn(usize, usize) -> bool, notch: bool) -> Option<f64> {
    let last = |row: usize| (0..columns).rev().find(|c| ink(row, *c)).map(|c| (c + 1) as f64);
    let extents: Vec<f64> = (0..rows).filter_map(last).collect();
    if (extents.len() as f64) / (rows as f64) < 0.78 {
        return None;
    }
    let variation = if notch { 0.5 } else { 0.3 };
    let at = |q: f64| pyext::percentile(&extents, q);
    if at(90.0) - at(10.0) > f64::max(2.0, variation * columns as f64) {
        return None;
    }
    Some(at(if notch { 25.0 } else { 50.0 }))
}

/// The hole in a picture frame.
fn opening(alpha: &Gray, bbox: BBox, cut_top: bool, cut_bottom: bool) -> Option<BBox> {
    if alpha.w.min(alpha.h) < 16 || (cut_top && cut_bottom) {
        return None;
    }
    let [left, top, right, bottom] = tight(alpha, 32)?;
    let (rows, columns) = (bottom - top, right - left);
    let ink = |y: usize, x: usize| alpha.data[(top + y) * alpha.w + left + x] >= 32;
    let count = |ys: std::ops::Range<usize>, xs: std::ops::Range<usize>| {
        ys.map(|y| xs.clone().filter(|x| ink(y, *x)).count()).sum::<usize>() as f64
    };
    let filled = count(0..rows, 0..columns) / (rows * columns) as f64;
    if rows.min(columns) < 16 || !(0.02..=0.36).contains(&filled) {
        return None;
    }
    let by = (rows as f64 * 0.2).ceil() as usize;
    let bx = (columns as f64 * 0.2).ceil() as usize;
    let (ys, xs) = (by..rows - by, bx..columns - bx);
    let (inner_rows, inner_columns) = (ys.len() as f64, xs.len() as f64);
    if count(ys.clone(), xs.clone()) / (inner_rows * inner_columns) > 0.02
        || xs.clone().any(|x| count(ys.clone(), x..x + 1) / inner_rows > 0.26)
        || ys.clone().any(|y| count(y..y + 1, xs.clone()) / inner_columns > 0.26)
    {
        return None;
    }
    let left_wall = wall(ys.len(), bx, |r, c| ink(by + r, c), false)?;
    let right_wall = wall(ys.len(), bx, |r, c| ink(by + r, columns - 1 - c), false)?;
    let top_wall = wall(xs.len(), by, |r, c| ink(c, bx + r), true);
    let bottom_wall = wall(xs.len(), by, |r, c| ink(rows - 1 - c, bx + r), true);
    let sides = |ys: std::ops::Range<usize>| count(ys.clone(), 0..bx) > 0.0 && count(ys, columns - bx..columns) > 0.0;
    let top_wall = top_wall.or((cut_top && top <= 1 && sides(0..2)).then_some(0.0))?;
    let bottom_wall = bottom_wall.or((cut_bottom && bottom + 1 >= alpha.h && sides(rows - 2..rows)).then_some(0.0))?;
    let (dx, dy) = ((bbox[2] - bbox[0]) / alpha.w as f64, (bbox[3] - bbox[1]) / alpha.h as f64);
    Some([
        bbox[0] + (left as f64 + left_wall) * dx,
        bbox[1] + (top as f64 + top_wall) * dy,
        bbox[0] + (right as f64 - right_wall) * dx,
        bbox[1] + (bottom as f64 - bottom_wall) * dy,
    ])
}

pub fn fits_opening(opening: BBox, screen: BBox) -> bool {
    let ((width, height), (sw, sh)) = (dimensions(opening), dimensions(screen));
    if width <= 0.0 || height <= 0.0 || sw < 0.83 * width || sh < 0.77 * height {
        return false;
    }
    [
        (screen[0] - opening[0], width, 0.09),
        (screen[1] - opening[1], height, 0.14),
        (opening[2] - screen[2], width, 0.09),
        (opening[3] - screen[3], height, 0.14),
    ]
    .iter()
    .all(|(margin, span, inset)| -0.05 * span <= *margin && *margin <= inset * span)
}

/// The hole of the frame that this image is.
pub fn frame_opening(page: &Page, member: &Member, bbox: BBox, frame: &Frame) -> Option<BBox> {
    let [a, b, c, d, _, f] = member.matrix;
    if frame.rotation != 0
        || member.depth != 0
        || b.abs() + c.abs() > 1e-6
        || a.abs().min(d.abs()) < 16.0
        || a.abs().max(d.abs()) > MAX_RENDER_EDGE
        || !within(page, member, 2_000_000)
    {
        return None;
    }
    let alpha = isolated_alpha(page, member, bbox, frame)?;
    let height = frame.bbox[3] - frame.bbox[1];
    let cut_top = bbox[1] <= 0.1 && f.max(f + d) > frame.bbox[3] + 0.1;
    let cut_bottom = bbox[3] >= height - 0.1 && f.min(f + d) < frame.bbox[1] - 0.1;
    opening(&alpha, bbox, cut_top, cut_bottom)
}

/// A column of colour that continues above the picture on it.
fn is_extension(outer: BBox, inner: BBox, [width, height]: [f64; 2]) -> bool {
    let (w, h) = dimensions(outer);
    (0.25 * width..=0.58 * width).contains(&w)
        && h >= 0.88 * height
        && outer[0].min(width - outer[2]) <= 0.04 * width
        && (0.12 * h..=0.35 * h).contains(&(inner[1] - outer[1]))
        && (outer[0] - inner[0]).abs() <= 0.03 * w
        && (outer[2] - inner[2]).abs() <= 0.03 * w
        && (outer[3] - inner[3]).abs() <= 0.03 * h
}

/// The largest difference between pixels `step` apart, down or across.
fn change(image: &Rgb, area: [usize; 4], step: usize, down: bool) -> u8 {
    let [x0, y0, x1, y1] = area;
    let (dx, dy) = if down { (0, step) } else { (step, 0) };
    let mut most = 0;
    for y in y0..y1.saturating_sub(dy) {
        for x in x0..x1.saturating_sub(dx) {
            let (a, b) = (image.data[y * image.w + x], image.data[(y + dy) * image.w + x + dx]);
            most = (0..3).fold(most, |m, i| m.max(a[i].abs_diff(b[i])));
        }
    }
    most
}

/// Pale and without edges wherever the inner image leaves it open.
fn is_diffuse(page: &Page, member: &Member, frame: &Frame, outer: BBox, inner: BBox) -> bool {
    let Some(pixels) = within(page, member, 3_000_000).then(|| decoded(page, member.raw)).flatten() else {
        return false;
    };
    let mut image = pixels.rgb();
    let [a, _, _, d, e, f] = member.matrix;
    let (left, top) = (e.min(e + a) - frame.bbox[0], frame.bbox[3] - f.max(f + d));
    if a < 0.0 {
        image = image.flip_horizontal();
    }
    if d < 0.0 {
        let rows: Vec<[u8; 3]> = (0..image.h).rev().flat_map(|y| image.row(y).to_vec()).collect();
        image = Image::from_vec(image.w, image.h, rows);
    }
    let [x0, y0, x1, y1] = outer;
    let strips = [
        [x0, y0, x1, inner[1]],
        [x0, inner[1], inner[0], inner[3]],
        [inner[2], inner[1], x1, inner[3]],
        [x0, inner[3], x1, y1],
    ];
    strips.iter().filter(|s| s[0] < s[2] && s[1] < s[3]).all(|s| {
        let across = |v: f64| (v - left) * image.w as f64 / a.abs();
        let down = |v: f64| (v - top) * image.h as f64 / d.abs();
        // An end before the start counts from the other side in Python; it
        // cannot happen for a box that the image reaches.
        let area = [
            across(s[0]).floor().max(0.0) as usize,
            down(s[1]).floor().max(0.0) as usize,
            (across(s[2]).ceil().max(0.0) as usize).min(image.w),
            (down(s[3]).ceil().max(0.0) as usize).min(image.h),
        ];
        area[0] < area[2]
            && area[1] < area[3]
            && (area[1]..area[3]).all(|y| image.row(y)[area[0]..area[2]].iter().flatten().all(|v| *v >= 150))
            && [true, false]
                .iter()
                .all(|&down| change(&image, area, 1, down) <= 10 && change(&image, area, 3, down) <= 15)
    })
}

fn can_contain(outer: BBox, inner: BBox) -> bool {
    outer[0] <= inner[0]
        && inner[0] < inner[2]
        && inner[2] <= outer[2]
        && outer[1] <= inner[1]
        && inner[1] < inner[3]
        && inner[3] <= outer[3]
        && 0.3 * dimensions(outer).0 * dimensions(outer).1 <= geom::area(inner)
        && geom::area(inner) < geom::area(outer)
}

/// Pairs of images that lie on the same card.
fn card_pairs(infos: &[ImageInfo]) -> HashSet<(Key, Key)> {
    let mut pairs = HashSet::new();
    for info in infos.iter().filter(|i| !i.inner.is_empty() && i.shadow_ink.is_none()) {
        let boxes: Vec<Key> = std::iter::once(info.bbox).chain(info.inner.iter().copied()).map(key).collect();
        for a in &boxes {
            pairs.extend(boxes.iter().filter(|b| *b != a).map(|b| (*a, *b)));
        }
    }
    pairs
}

fn counted(infos: &[ImageInfo]) -> HashMap<Key, usize> {
    let mut counts = HashMap::new();
    for info in infos {
        *counts.entry(key(info.bbox)).or_default() += 1;
    }
    counts
}

fn composites(page: &Page, frame: &Frame, members: &[Member], infos: &mut [ImageInfo]) {
    let eligible: Vec<usize> = (0..infos.len()).filter(|i| is_eligible(&members[*i], infos[*i].bbox, frame)).collect();
    let counts = counted(infos);
    let once = |b: BBox| counts[&key(b)] == 1;
    let mut samples: HashMap<usize, Option<Rgb>> = HashMap::new();
    for (slot, &outer) in eligible.iter().enumerate() {
        let bbox = infos[outer].bbox;
        let later = &eligible[slot + 1..eligible.len().min(slot + 5)];
        let panels: Vec<usize> = later.iter().copied().filter(|i| is_margin(bbox, infos[*i].bbox)).collect();
        if panels.is_empty() || !once(bbox) || panels.iter().any(|i| !once(infos[*i].bbox)) {
            continue;
        }
        let colors = samples.entry(outer).or_insert_with(|| intrinsic(page, &members[outer]));
        let ink = match classify_outer(page, &members[outer], bbox, frame, colors.as_ref()) {
            None => continue,
            Some(Outer::Shadow(ink)) => {
                let panel = panels[0];
                if panels != [outer + 1] || !is_opaque(page, &members[panel], infos[panel].bbox, frame) {
                    continue;
                }
                Some(ink)
            }
            Some(Outer::Frame) => {
                let plain = |i: &usize| {
                    let sample = samples.entry(*i).or_insert_with(|| intrinsic(page, &members[*i]));
                    sample.as_ref().is_some_and(|s| {
                        (0..3).all(|c| {
                            let values = || s.data.iter().map(|p| p[c]);
                            values().max().unwrap_or(0) - values().min().unwrap_or(0) <= 16
                        })
                    })
                };
                if panels.iter().any(|i| members[*i].clip.is_none()) || !panels.iter().all(plain) {
                    continue;
                }
                None
            }
        };
        infos[outer].inner = panels.iter().map(|i| infos[*i].bbox).collect();
        infos[outer].shadow_ink = ink;
    }
    let pairs = card_pairs(infos);
    let size = frame.size();
    let flat = |m: &Member| m.depth == 0 && m.matrix[1].abs() + m.matrix[2].abs() <= 1e-6;
    for i in 0..infos.len() - 1 {
        let (first, second) = (&infos[i], &infos[i + 1]);
        let (a, b) = (&members[i], &members[i + 1]);
        let (low, high) = (first.bbox, second.bbox);
        if !first.inner.is_empty()
            || !second.inner.is_empty()
            || first.pair.is_some()
            || pairs.contains(&(key(low), key(high)))
            || !once(low)
            || !once(high)
        {
            continue;
        }
        if eligible.contains(&i) && eligible.contains(&(i + 1)) && can_contain(high, low) {
            if frame_opening(page, b, high, frame).is_some_and(|hole| fits_opening(hole, low))
                && is_opaque(page, a, low, frame)
            {
                infos[i + 1].pair = Some((low, high));
            }
        } else if is_extension(low, high, size)
            && flat(a)
            && flat(b)
            && a.matrix[0].abs().min(a.matrix[3].abs()) > 0.0
            && b.matrix[0].abs().max(b.matrix[3].abs()) <= MAX_RENDER_EDGE
            && is_masked(page, b, high, frame)
            && is_diffuse(page, a, frame, low, high)
        {
            infos[i].pair = Some((high, high));
        }
    }
}

// ---- backdrops ----

fn is_pale_gradient(page: &Page, member: &Member) -> bool {
    let usable = crate::images::metadata(page, member.raw).is_some_and(|m| {
        let count = u64::from(m.width) * u64::from(m.height);
        count > 1 && count <= 500_000 && m.width.min(m.height) > 1
    });
    let Some(image) = usable.then(|| decoded(page, member.raw)).flatten().map(|p| p.rgb()) else { return false };
    let spacing = (image.w.min(image.h) / 32).max(1);
    let all = [0, 0, image.w, image.h];
    image.data.iter().flatten().all(|v| *v >= 192)
        && [true, false]
            .iter()
            .all(|&down| change(&image, all, 1, down) <= 12 && change(&image, all, spacing, down) <= 14)
}

fn is_open_field_opaque(page: &Page, member: &Member, bbox: BBox, frame: &Frame, later: &[BBox]) -> bool {
    let Some(alpha) = isolated_alpha(page, member, bbox, frame) else { return false };
    let (dx, dy) = ((bbox[2] - bbox[0]) / alpha.w as f64, (bbox[3] - bbox[1]) / alpha.h as f64);
    let mut open = 0;
    for y in 1..alpha.h - 1 {
        for x in 1..alpha.w - 1 {
            let (px, py) = (bbox[0] + dx * (x as f64 + 0.5), bbox[1] + dy * (y as f64 + 0.5));
            let covered =
                later.iter().any(|b| b[0] - dx <= px && px <= b[2] + dx && b[1] - dy <= py && py <= b[3] + dy);
            if covered {
                continue;
            }
            if alpha.row(y)[x] != 255 {
                return false;
            }
            open += 1;
        }
    }
    open as f64 >= 0.4 * (alpha.w * alpha.h) as f64
}

fn backdrops(page: &Page, frame: &Frame, members: &[Member], infos: &mut [ImageInfo]) {
    if infos.iter().filter(|i| !i.inner.is_empty()).count() < 3 {
        return;
    }
    let [width, height] = frame.size();
    for i in 0..infos.len() {
        let [left, top, right, bottom] = infos[i].bbox;
        let [a, b, c, d, ..] = members[i].matrix;
        let spans = members[i].depth == 0
            && b.abs() + c.abs() <= 1e-6
            && a.abs().min(d.abs()) > 0.0
            && a.abs().max(d.abs()) <= MAX_RENDER_EDGE
            && left <= 0.02 * width
            && right >= 0.98 * width
            && (0.15 * height..=0.5 * height).contains(&(bottom - top));
        if !spans {
            continue;
        }
        let later = &infos[i + 1..];
        let panels = later
            .iter()
            .filter(|p| !p.inner.is_empty() && top <= p.bbox[1] && p.bbox[1] < p.bbox[3] && p.bbox[3] <= bottom);
        if panels.count() < 3 || !is_pale_gradient(page, &members[i]) {
            continue;
        }
        let over: Vec<BBox> = later.iter().map(|p| p.bbox).filter(|b| b[1] < bottom && b[3] > top).collect();
        if is_open_field_opaque(page, &members[i], infos[i].bbox, frame, &over) {
            infos[i].quiet_backdrop = true;
        }
    }
}

// ---- images that later ones hide ----

/// `inner` lies within `outer` and is smaller.
pub fn can_cover(inner: BBox, outer: BBox) -> bool {
    let gaps = [inner[0] - outer[0], inner[1] - outer[1], outer[2] - inner[2], outer[3] - inner[3]];
    gaps.iter().all(|g| *g >= -0.05) && gaps[0] + gaps[1] + gaps[2] + gaps[3] > 0.5
}

fn is_shifted(inner: BBox, outer: BBox) -> bool {
    let shared = geom::intersect(inner, outer);
    let shared = (shared[2] - shared[0]).max(0.0) * (shared[3] - shared[1]).max(0.0);
    let (a, b) = (geom::area(inner), geom::area(outer));
    shared >= 0.92 * a.max(b) && shared < a.min(b) - 0.5
}

/// The opacity of an opaque image as it is drawn, one value per point.
pub fn full_alpha(page: &Page, member: &Member) -> Option<Gray> {
    let fns = page.fns();
    let (mut width, mut height) = (0, 0);
    // SAFETY: the image belongs to the page, which is open.
    if unsafe { (fns.FPDFImageObj_GetImagePixelSize)(member.raw, &mut width, &mut height) } == 0 {
        return None;
    }
    let [a, _, _, d, ..] = member.matrix;
    if !(1..=4_000_000).contains(&(u64::from(width) * u64::from(height)))
        || a.ceil() * d.ceil() > 1_000_000.0
        || !objects::is_active(page, member.raw)
        // SAFETY: the object belongs to a page that is open.
        || unsafe { (fns.FPDFPageObj_HasTransparency)(member.raw) } != 0
    {
        return None;
    }
    rendered(page, member)?.alpha()
}

pub fn is_opaque_over(alpha: &Gray, upper: &Member, lower: BBox, frame: BBox) -> bool {
    let [_, _, _, d, e, f] = upper.matrix;
    let (x, y) = (e - frame[0], frame[3] - f - d);
    let (left, top) = ((lower[0] - x).floor().max(0.0), (lower[1] - y).floor().max(0.0));
    let right = (lower[2] - x).ceil().min(alpha.w as f64);
    let bottom = (lower[3] - y).ceil().min(alpha.h as f64);
    left < right
        && top < bottom
        && (top as usize..bottom as usize)
            .all(|y| alpha.row(y)[left as usize..right as usize].iter().all(|v| *v == 255))
}

/// The margins around a box with a point to spare.
fn margins(b: BBox, [width, height]: [f64; 2], spare: f64) -> [f64; 4] {
    [b[0], height - b[3], width - b[2], b[1]].map(|m| (m - spare).max(0.0))
}

fn crop_pixels(b: BBox, scale: f64) -> f64 {
    ((b[2] - b[0] + 2.0) * scale).ceil() * ((b[3] - b[1] + 2.0) * scale).ceil()
}

pub fn unchanged_without(page: &Page, inner: &Member, bbox: BBox, size: [f64; 2]) -> bool {
    let scales = [bitmap::image_scale(size), 6.0];
    if !objects::is_active(page, inner.raw) || scales.iter().any(|s| crop_pixels(bbox, *s) > MAX_CROP_PIXELS) {
        return false;
    }
    let crop = margins(bbox, size, 1.0);
    let draw = |scale: f64| bitmap::render(page, scale, crop, false).map(|p| p.data);
    let Some(original) = scales.iter().map(|s| draw(*s)).collect::<Option<Vec<_>>>() else { return false };
    let Some(_hidden) = objects::hide(page, [inner.raw]) else { return false };
    scales.iter().zip(&original).all(|(scale, before)| draw(*scale).as_ref() == Some(before))
}

/// Which pixels differ by more than 12 in a channel.
fn changed(a: &Pixels, b: &Pixels) -> Vec<bool> {
    let differs = |(a, b): (&[u8], &[u8])| a.iter().zip(b).any(|(x, y)| x.abs_diff(*y) > 12);
    a.data.chunks_exact(3).zip(b.data.chunks_exact(3)).map(differs).collect()
}

fn is_mostly_repainted(page: &Page, low: &Member, high: &Member, bbox: BBox, size: [f64; 2]) -> Option<bool> {
    let scale = bitmap::image_scale(size);
    // SAFETY: the object belongs to a page that is open.
    let marked = |m: &Member| unsafe { (page.fns().FPDFPageObj_GetMarkedContentID)(m.raw) } >= 0;
    if crop_pixels(bbox, scale) > MAX_CROP_PIXELS
        || [low, high].iter().any(|m| !objects::is_active(page, m.raw) || marked(m))
    {
        return Some(false);
    }
    let crop = margins(bbox, size, 1.0);
    let without = |hidden: &[&Member]| {
        let _hidden = objects::hide(page, hidden.iter().map(|m| m.raw))?;
        bitmap::render(page, scale, crop, false)
    };
    let (paper, no_low, no_high, neither) =
        (without(&[])?, without(&[low])?, without(&[high])?, without(&[high, low])?);
    let (latent, later, surviving) = (changed(&no_high, &neither), changed(&paper, &no_high), changed(&paper, &no_low));
    let count = |test: &dyn Fn(usize) -> bool| (0..latent.len()).filter(|i| test(*i)).count() as f64;
    Some(
        count(&|i| latent[i] && later[i] && !surviving[i]) >= 0.08 * latent.len() as f64
            && count(&|i| surviving[i]) <= 0.05 * count(&|i| latent[i]),
    )
}

fn occlusions(page: &Page, frame: &Frame, members: &[Member], infos: &mut [ImageInfo]) {
    let counts = counted(infos);
    let pairs = card_pairs(infos);
    let size = frame.size();
    let mut alphas: HashMap<usize, Option<Gray>> = HashMap::new();
    let mut attempts = [0; 2];
    let usable = |i: usize, b: BBox| counts[&key(b)] == 1 && members[i].is_plain();
    for low in 0..infos.len() - 1 {
        let inner = infos[low].bbox;
        if !usable(low, inner) {
            continue;
        }
        for high in low + 1..infos.len().min(low + 9) {
            let outer = infos[high].bbox;
            if !usable(high, outer) {
                continue;
            }
            let contained = can_cover(inner, outer);
            let clips = members[low].clip.is_some() && members[high].clip.is_some();
            if !contained && !(is_shifted(inner, outer) && clips) {
                continue;
            }
            if geom::area(inner) / geom::area(outer) < 0.55 || pairs.contains(&(key(inner), key(outer))) {
                continue;
            }
            let tried = &mut attempts[usize::from(contained)];
            if *tried >= MAX_PROOFS {
                continue;
            }
            *tried += 1;
            if !contained {
                if is_mostly_repainted(page, &members[low], &members[high], inner, size) == Some(true) {
                    infos[high].repainted.push(inner);
                }
                continue;
            }
            let alpha = alphas.entry(high).or_insert_with(|| full_alpha(page, &members[high]));
            if alpha.as_ref().is_some_and(|a| is_opaque_over(a, &members[high], inner, frame.bbox))
                && unchanged_without(page, &members[low], inner, size)
            {
                infos[high].occluded.push(inner);
            }
        }
    }
}

// ---- images under a box with text ----

/// What is seen of the image `base` around the box `note` that lies on it, on
/// white. `None` if the image shows through the box or hardly anywhere else.
/// `unit` is the place of the image in shares of the page.
pub fn visible_underlay(page: &Page, base: BBox, note: BBox, unit: BBox) -> Option<Rgb> {
    const MOST_PIXELS: f64 = 2_000_000.0;
    if page.rotation().ok()? != 0 {
        return None;
    }
    let size = [f64::from(page.width()), f64::from(page.height())];
    let scale = bitmap::image_scale(size);
    let [w, h] = size.map(|length| (length * scale).ceil());
    let [x0, y0] = [(unit[0] * w).floor().clamp(0.0, w), (unit[1] * h).floor().clamp(0.0, h)];
    let [x1, y1] = [(unit[2] * w).ceil().clamp(0.0, w), (unit[3] * h).ceil().clamp(0.0, h)];
    if x1 <= x0 || y1 <= y0 || (x1 - x0) * (y1 - y0) > MOST_PIXELS {
        return None;
    }
    let crop = [x0, h - y1, w - x1, y0].map(|margin| (margin - 0.5).max(0.0) / scale);
    let frame = Frame::new(page.bbox().ok()?, 0);
    let members = objects::members(page, PAGEOBJ_IMAGE);
    let seen = |m: &&Member| {
        objects::image_box(&m.matrix, &frame).and_then(|b| objects::clipped(b, m.clip, &frame)) == Some(base)
    };
    let mut found = members.iter().filter(seen);
    let (Some(image), None) = (found.next(), found.next()) else { return None };
    // SAFETY: the page is open, and with it its objects.
    let is_marked = unsafe { (page.fns().FPDFPageObj_GetMarkedContentID)(image.raw) } >= 0;
    if image.depth > 0 || is_marked {
        return None;
    }
    let mut paper = bitmap::render(page, scale, crop, false)?.rgb();
    let without = {
        let _hidden = objects::hide(page, [image.raw])?;
        bitmap::render(page, scale, crop, false)?.rgb()
    };
    let is_in = |first: f64, at: usize, length: f64, pixels: f64, from: f64, to: f64| {
        let v = ((first * scale).ceil() + at as f64 + 0.5) * length / pixels;
        v >= from && v < to
    };
    let across: Vec<bool> = (0..paper.w).map(|i| is_in(crop[0], i, size[0], w, note[0], note[2])).collect();
    let mut outside = 0;
    for y in 0..paper.h {
        let is_beside = is_in(crop[3], y, size[1], h, note[1], note[3]);
        for (x, is_below) in across.iter().enumerate() {
            let at = y * paper.w + x;
            let pixel = &mut paper.data[at];
            let delta = pixel.iter().zip(&without.data[at]).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
            let is_note = is_beside && *is_below;
            if is_note && delta > 4 {
                return None;
            }
            outside += usize::from(!is_note && delta > 16);
            if is_note || delta == 0 {
                *pixel = [255; 3];
            }
        }
    }
    (outside as f64 >= f64::max(32.0, 0.035 * paper.data.len() as f64)).then_some(paper)
}

// ---- drawings over a repainted image ----

/// Whether `overlay` really paints over `base` where `vector` is drawn.
pub fn verify_repaint(page: &Page, base: BBox, overlay: BBox, vector: BBox) -> bool {
    try_verify_repaint(page, base, overlay, vector).unwrap_or(false)
}

fn repaint_objects(page: &Page, base: BBox, overlay: BBox) -> Option<(objects::Raw, objects::Raw)> {
    let frame = Frame::new(page.bbox().ok()?, 0);
    let (mut low, mut high) = (None, None);
    for (order, member) in objects::members(page, PAGEOBJ_IMAGE).iter().enumerate() {
        let seen = objects::image_box(&member.matrix, &frame).and_then(|b| objects::clipped(b, member.clip, &frame));
        let slot = match seen {
            Some(b) if b == base => &mut low,
            Some(b) if b == overlay => &mut high,
            _ => continue,
        };
        // SAFETY: the object belongs to a page that is open.
        let marked = unsafe { (page.fns().FPDFPageObj_GetMarkedContentID)(member.raw) } >= 0;
        if slot.is_some() || !member.is_plain() || marked {
            return None;
        }
        *slot = Some((order, member.raw));
    }
    let (low, high) = (low?, high?);
    (low.0 < high.0).then_some((low.1, high.1))
}

fn try_verify_repaint(page: &Page, base: BBox, overlay: BBox, vector: BBox) -> Option<bool> {
    if page.rotation().ok()? != 0 {
        return None;
    }
    let (low, high) = repaint_objects(page, base, overlay)?;
    let size = [f64::from(page.width()), f64::from(page.height())];
    let scale = bitmap::image_scale(size);
    let union = |a: BBox, b: BBox| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
    let frame = union(base, overlay);
    let whole = union(frame, vector);
    let fringe = 1.0 / scale;
    let crop = margins(whole, size, fringe);
    let edge = |length: f64| ((length + 2.0 * fringe) * scale).ceil();
    if edge(whole[2] - whole[0]) * edge(whole[3] - whole[1]) > MAX_CROP_PIXELS {
        return None;
    }
    let paper = bitmap::render(page, scale, crop, false)?;
    let place = |first: f64, i: usize, length: f64| {
        ((first * scale).ceil() + i as f64 + 0.5) * length / (length * scale).ceil()
    };
    let xs: Vec<f64> = (0..paper.w).map(|i| place(crop[0], i, size[0])).collect();
    let ys: Vec<f64> = (0..paper.h).map(|i| place(crop[3], i, size[1])).collect();
    let region = |b: BBox, padding: f64| -> Vec<bool> {
        let across: Vec<bool> = xs.iter().map(|x| *x >= b[0] - padding && *x < b[2] + padding).collect();
        ys.iter()
            .flat_map(|y| {
                let down = *y >= b[1] - padding && *y < b[3] + padding;
                across.iter().map(move |a| *a && down)
            })
            .collect()
    };
    let delta = |other: &Pixels| -> Vec<u8> {
        let most = |(a, b): (&[u8], &[u8])| a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
        paper.data.chunks_exact(3).zip(other.data.chunks_exact(3)).map(most).collect()
    };
    let all = 0..paper.w * paper.h;
    let vector_region = region(vector, 0.0);
    let around = region(frame, fringe);
    if all.clone().any(|i| vector_region[i] && !around[i] && paper.data[i * 3..i * 3 + 3] != [255; 3]) {
        return None;
    }
    let (in_base, in_overlay) = (region(base, -4.0 * fringe), region(overlay, -4.0 * fringe));
    let covered: Vec<bool> = all.clone().map(|i| in_base[i] && in_overlay[i]).collect();
    let (near_base, near_overlay) = (region(base, -fringe), region(overlay, fringe));
    let exposed: Vec<bool> = all.clone().map(|i| near_base[i] && !near_overlay[i]).collect();
    let drawn: Vec<bool> = all.clone().map(|i| covered[i] && vector_region[i]).collect();
    let shows = |delta: &[u8], region: &[bool]| {
        let count = |test: &dyn Fn(usize) -> bool| all.clone().filter(|i| test(*i)).count() as f64;
        count(&|i| delta[i] > 12 && region[i]) >= f64::max(16.0, 0.01 * count(&|i| region[i]))
    };
    let without = |raw| {
        let _hidden = objects::hide(page, [raw])?;
        bitmap::render(page, scale, crop, false).map(|p| delta(&p))
    };
    let lower = without(low)?;
    if all.clone().any(|i| covered[i] && lower[i] != 0) || !shows(&lower, &exposed) {
        return None;
    }
    let upper = without(high)?;
    Some(shows(&upper, &covered) && shows(&upper, &drawn))
}
