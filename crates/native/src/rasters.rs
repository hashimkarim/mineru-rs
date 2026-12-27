//! Which images of a page are part of its content: the port of
//! `raster_backdrops.py`, `raster_callouts.py`, `watermark_forms.py` and what
//! `pipeline.py` does with images before that.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use pdfdoc::images::ImageInfo;
use pyext::re;

use crate::captions::is_caption;
use crate::geom::{self, BBox, Size};
use crate::model::Line;
use crate::source::{BoxMap, Source};

type Fingerprint = [u8; 32];

/// Whether a filled panel in this place holds at least three rows of running
/// text, so that it is a box with text and not a figure.
pub(crate) fn carries_prose_panel(source: &Source, core: &BBox, lines: &[&Line], em: f64) -> bool {
    let is_place = |b: &&BBox| {
        geom::width(b) >= 13.0 * em
            && geom::height(b) >= 3.5 * em
            && (b[0] - core[0]).abs() <= em
            && (b[2] - core[2]).abs() <= em
            && geom::share_in(b, core) >= 0.9
    };
    let has_drawing = |b: &BBox| {
        source.paths.iter().any(|mark| {
            let is_outline = mark.stroked
                && !mark.filled
                && mark.segments == 5
                && mark.bbox.iter().zip(b).all(|(x, y)| (x - y).abs() <= 0.2 * em);
            mark.rectangles.is_empty()
                && mark.segments >= 2
                && geom::width(&mark.bbox).min(geom::height(&mark.bbox)) >= 2.0 * em
                && geom::share_in(&mark.bbox, b) >= 0.8
                && !is_outline
        })
    };
    let holds_prose = |b: &BBox| {
        let mut rows: Vec<&&Line> = lines
            .iter()
            .filter(|l| {
                l.angle == 0
                    && l.font.is_some()
                    && geom::width(&l.bbox) >= 0.72 * geom::width(b)
                    && geom::share_in(&l.bbox, b) >= 0.95
                    && re!(r"[A-Za-z]{2,}").count(&l.text) >= 5
            })
            .collect();
        rows.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
        let goes_on = |w: &[&&Line]| {
            let (a, b) = (&w[0].bbox, &w[1].bbox);
            let step = b[1] - a[1];
            w[0].font == w[1].font
                && (a[0] - b[0]).abs() <= 0.3 * em
                && (a[2] - b[2]).abs() <= 0.55 * em
                && 0.85 * em <= step
                && step <= 1.65 * em
        };
        let steps: Vec<bool> = rows.windows(2).map(goes_on).collect();
        steps.windows(2).any(|s| s[0] && s[1])
    };
    let panels = source.paths.iter().filter(|p| p.filled && p.form_depth == 0).flat_map(|p| &p.rectangles);
    panels.filter(is_place).any(|b| !has_drawing(b) && holds_prose(b))
}

/// The share of the page from which on a repeated image may be a watermark.
const LARGE: f64 = 0.08;
/// On how many pages it has to be.
const REPEATS: usize = 3;

fn is_large(image: &ImageInfo, size: Size) -> bool {
    let page = size[0].max(0.0) * size[1].max(0.0);
    geom::coerce(image.bbox).is_some_and(|b| page > 0.0 && geom::area(&b) / page >= LARGE)
}

fn repeated(images: &[Vec<ImageInfo>], sources: &[Source]) -> HashSet<Fingerprint> {
    let mut pages: HashMap<Fingerprint, usize> = HashMap::new();
    for (images, source) in images.iter().zip(sources) {
        let large = images.iter().filter(|image| is_large(image, source.size));
        let found: HashSet<Fingerprint> = large.filter_map(|image| image.fingerprint).collect();
        found.into_iter().for_each(|f| *pages.entry(f).or_default() += 1);
    }
    pages.into_iter().filter(|(_, count)| *count >= REPEATS).map(|(f, _)| f).collect()
}

/// Chooses the images of each page and what is known about them.
pub fn select(sources: &mut [Source], images: &[Vec<ImageInfo>], has_links: &[bool]) {
    let watermarks = repeated(images, sources);
    let placed = recover_placed(sources, images, &watermarks);
    let may_repeat = sources.len() >= REPEATS;
    for (((source, all), placements), has_links) in sources.iter_mut().zip(images).zip(placed).zip(has_links) {
        let backdrops = if *has_links { Vec::new() } else { idle_backdrops(source, all, &placements) };
        let mut kept: Vec<&ImageInfo> =
            all.iter().enumerate().filter(|(i, _)| !backdrops.contains(i)).map(|(_, image)| image).collect();
        source.captions.retain(|raster, _| placements.get(raster) == Some(raster));
        let lines = source.lines();
        let has_text = lines.len() >= 3 && lines.iter().map(|l| pyext::len(pyext::strip(&l.text))).sum::<usize>() >= 60;
        let mut smooth = BTreeSet::new();
        if has_text {
            if !source.forms.is_empty() {
                smooth = kept.iter().filter(|i| i.smooth_background).filter_map(|i| i.form_raster).collect();
            }
            kept.retain(|image| !image.smooth_background);
        }
        let known = kept.iter().filter_map(|image| Some((image.bbox, image.fingerprint?)));
        let fingerprints = may_repeat.then(|| known.collect());
        let mut repeats = BTreeSet::new();
        let is_content = |bbox: &BBox| placements.contains(bbox) && !source.captions.contains(bbox);
        let mut boxes = Vec::new();
        for image in &kept {
            let is_watermark = image.fingerprint.is_some_and(|f| watermarks.contains(&f));
            if !is_content(&image.bbox) && is_watermark && is_large(image, source.size) {
                repeats.extend(image.form_raster.filter(|_| has_text && !source.forms.is_empty()));
            } else {
                boxes.push(image.bbox);
            }
        }
        let discarded = if smooth.is_empty() && repeats.is_empty() {
            BTreeSet::new()
        } else {
            discarded_forms(source, all, &smooth, &repeats)
        };
        let callouts: BoxMap<BBox> =
            placements.iter().filter(|(raster, bbox)| raster != bbox).map(|(raster, bbox)| (*raster, *bbox)).collect();
        for bbox in &mut boxes {
            *bbox = callouts.get(bbox).copied().unwrap_or(*bbox);
        }
        trim_blank_tops(&lines, &mut boxes, &kept);
        source.fingerprints = fingerprints;
        let is_base = |image: &ImageInfo| {
            image.fingerprint.is_some()
                && !image.smooth_background
                && !image.quiet_backdrop
                && geom::area(&image.bbox) >= 0.5 * source.size[0] * source.size[1]
        };
        source.inset_bases = if boxes.len() >= 2 {
            kept.iter().filter(|image| is_base(image)).map(|image| image.bbox).collect()
        } else {
            Vec::new()
        };
        let is_composite = |image: &ImageInfo| {
            !image.inner.is_empty() || image.pair.is_some() || !image.occluded.is_empty() || !image.repainted.is_empty()
        };
        source.composites = kept.iter().filter(|i| is_composite(i)).map(|i| (*i).clone()).collect();
        source.discarded_forms = discarded;
        source.callouts = callouts;
        source.images = boxes;
    }
}

/// Takes the bands out that [`idle_backdrops`] finds.
pub fn drop_idle_backdrops(source: &Source, images: &mut Vec<ImageInfo>) {
    let idle = idle_backdrops(source, images, &BoxMap::default());
    let mut at = 0..;
    images.retain(|_| !idle.contains(&at.next().unwrap_or_default()));
}

/// Pale bands behind several panels, with hardly any text of their own.
fn idle_backdrops(source: &Source, images: &[ImageInfo], placements: &BoxMap<BBox>) -> Vec<usize> {
    let is_backdrop = |i: &ImageInfo| i.quiet_backdrop && !placements.contains(&i.bbox) && i.inner.is_empty();
    if !images.iter().any(is_backdrop) || !source.signatures.is_empty() || !source.trusted.is_empty() {
        return Vec::new();
    }
    let has_text = |line: &&&Line| line.is_upright() && !pyext::strip(&line.text).is_empty();
    let lines: Vec<BBox> = source.lines().iter().filter(has_text).map(|line| line.ink_or_box()).collect();
    let is_idle = |image: &ImageInfo| {
        let bbox = image.bbox;
        let is_panel = |other: &&ImageInfo| {
            !other.inner.is_empty()
                && geom::share_in(&other.bbox, &bbox) >= 0.99
                && lines.iter().any(|line| geom::share_in(line, &other.bbox) >= 0.95)
        };
        let panels: Vec<BBox> = images.iter().filter(is_panel).map(|other| other.bbox).collect();
        let Some(hull) = geom::hull(&panels).filter(|_| panels.len() >= 3) else { return false };
        let is_own = |line: &&BBox| {
            let y = geom::center_y(line);
            geom::share_in(line, &bbox) >= 0.95
                && geom::width(line) >= 0.22 * source.size[0]
                && hull[1] < y
                && y < hull[3]
        };
        let beside = |test: &dyn Fn(&BBox) -> bool| lines.iter().filter(is_own).filter(|line| test(line)).count();
        beside(&|line| line[2] < hull[0]).max(beside(&|line| line[0] > hull[2])) >= 4
    };
    (0..images.len()).filter(|i| is_backdrop(&images[*i]) && is_idle(&images[*i])).collect()
}

fn discarded_forms(
    source: &Source,
    images: &[ImageInfo],
    smooth: &BTreeSet<usize>,
    repeats: &BTreeSet<usize>,
) -> BTreeSet<usize> {
    let page = source.size[0] * source.size[1];
    let mut placements: HashMap<usize, usize> = HashMap::new();
    images.iter().filter_map(|i| i.form_raster).for_each(|id| *placements.entry(id).or_default() += 1);
    let roots: Vec<_> = source.forms.iter().enumerate().filter(|(_, form)| form.parent.is_none()).collect();
    let is_discarded = |form: &pdfdoc::forms::FormInfo| {
        let owned: Option<BTreeSet<usize>> = form.images.iter().map(|(_, id)| *id).collect();
        let Some(owned) = owned else { return false };
        form.structure_valid
            && form.characters.is_empty()
            && form.paths.is_empty()
            && !form.has_untracked
            && roots.iter().filter(|(_, other)| other.bbox == form.bbox).count() == 1
            && geom::area(&form.bbox) >= 0.8 * page
            && !owned.is_empty()
            && owned.len() == form.images.len()
            && owned.iter().all(|id| (smooth.contains(id) || repeats.contains(id)) && placements.get(id) == Some(&1))
            && (form.declared_watermark || (!owned.is_disjoint(repeats) && !owned.is_disjoint(smooth)))
    };
    roots.iter().filter(|(_, form)| is_discarded(form)).map(|(id, _)| *id).collect()
}

/// Leaves out the empty top of an image that a heading stands on.
fn trim_blank_tops(lines: &[&Line], boxes: &mut [BBox], images: &[&ImageInfo]) {
    let upright = || lines.iter().filter(|line| line.is_upright());
    let heights: Vec<f64> = upright().map(|line| line.height).filter(|h| *h > 0.0).collect();
    if heights.is_empty() {
        return;
    }
    let body = geom::median(heights);
    for bbox in boxes {
        let Some(part) = images.iter().rev().find(|i| i.bbox == *bbox).and_then(|i| i.blank_top) else { continue };
        let is_heading = |line: &&Line| {
            line.height >= 1.4 * body
                && line.weight.filter(|w| *w != 0.0).unwrap_or(400.0) >= 600.0
                && geom::overlap_x(&line.bbox, bbox) >= 0.5
                && line.bbox[1] < part[1]
                && bbox[1] + 0.1 * body < line.bbox[3]
                && line.bbox[3] <= part[1]
        };
        if upright().any(is_heading) {
            *bbox = part;
        }
    }
}

struct Placed {
    page: usize,
    bbox: BBox,
    center: [f64; 2],
    callout: Option<BBox>,
}

/// Repeated images that are content nevertheless: with a caption or labels,
/// or in different places.
fn recover_placed(
    sources: &mut [Source],
    images: &[Vec<ImageInfo>],
    repeated: &HashSet<Fingerprint>,
) -> Vec<BoxMap<BBox>> {
    let mut results: Vec<BoxMap<BBox>> = sources.iter().map(|_| BoxMap::default()).collect();
    if repeated.is_empty() {
        return results;
    }
    let mut groups: BTreeMap<Fingerprint, Vec<Placed>> = BTreeMap::new();
    for (page, (source, images)) in sources.iter_mut().zip(images).enumerate() {
        let [width, height] = source.size;
        let is_candidate = |image: &&ImageInfo| {
            image.fingerprint.is_some_and(|f| repeated.contains(&f))
                && !image.smooth_background
                && geom::area(&image.bbox) >= LARGE * width * height
        };
        let candidates: Vec<&ImageInfo> = images.iter().filter(is_candidate).collect();
        if candidates.is_empty() {
            continue;
        }
        let captions = captioned(source, images, &candidates);
        captions.iter().for_each(|(bbox, _)| results[page].insert(*bbox, *bbox));
        source.captions = captions;
        for image in candidates {
            let (Some(em), Some(fingerprint)) = (em_beside(source, &image.bbox), image.fingerprint) else { continue };
            let center = [geom::center_x(&image.bbox) / width, geom::center_y(&image.bbox) / height];
            let callout = callout(source, image, images, em);
            groups.entry(fingerprint).or_default().push(Placed { page, bbox: image.bbox, center, callout });
        }
    }
    let shift = |a: &Placed, b: &Placed| (a.center[0] - b.center[0]).abs().max((a.center[1] - b.center[1]).abs());
    for group in groups.values().filter(|group| group.iter().any(|item| item.callout.is_some())) {
        for item in group {
            let stays: HashSet<usize> = group.iter().filter(|o| shift(item, o) <= 0.02).map(|o| o.page).collect();
            if item.callout.is_none() && stays.len() >= REPEATS {
                continue;
            }
            let moves = |other: &Placed| {
                item.page != other.page
                    && shift(item, other) >= 0.07
                    && (item.callout.is_some() || other.callout.is_some())
            };
            if group.iter().any(moves) {
                results[item.page].insert(item.bbox, item.callout.unwrap_or(item.bbox));
            }
        }
    }
    results
}

/// The height of the text above or below an image that has none on it.
fn em_beside(source: &Source, bbox: &BBox) -> Option<f64> {
    let lines: Vec<&Line> = source.lines().into_iter().filter(|l| !pyext::strip(&l.text).is_empty()).collect();
    let upright: Vec<&&Line> = lines.iter().filter(|line| line.is_upright() && line.height > 0.0).collect();
    if upright.is_empty() || lines.iter().any(|line| geom::share_in(&line.ink_or_box(), bbox) > 0.1) {
        return None;
    }
    let em = geom::median(upright.iter().map(|line| line.height));
    let is_near = |line: &&&Line| {
        let ink = line.ink_or_box();
        let gap = (bbox[1] - ink[3]).max(ink[1] - bbox[3]);
        0.0 <= gap && gap <= 3.0 * em && ink[2].min(bbox[2]) - ink[0].max(bbox[0]) >= 0.55 * geom::width(bbox)
    };
    upright.iter().any(is_near).then_some(em)
}

/// Whether a line that ends here goes on to the label, with one bend at most.
fn reaches_label(end: (f64, f64), panel: &BBox, verticals: &[BBox], tolerance: f64, longest: f64) -> bool {
    let (x, y) = end;
    let near = |a: f64, b: f64| (a - b).abs() <= tolerance;
    geom::contains(&geom::expand(panel, tolerance), x, y)
        || verticals.iter().any(|segment| {
            let at = geom::center_x(segment);
            panel[0] <= at
                && at <= panel[2]
                && near(at, x)
                && geom::height(segment) <= longest
                && ((near(segment[1], y) && near(segment[3], panel[1]))
                    || (near(segment[3], y) && near(segment[1], panel[3])))
        })
}

/// The box around an image and the labels that lines lead to from it.
fn callout(source: &Source, image: &ImageInfo, images: &[ImageInfo], em: f64) -> Option<BBox> {
    let bbox = image.bbox;
    let (width, height) = (geom::width(&bbox), geom::height(&bbox));
    let tolerance = 0.22 * em;
    let within = |v: f64, low: f64, high: f64| low <= v && v <= high;
    let near = |a: f64, b: f64| (a - b).abs() <= tolerance;
    let rules = |horizontal: bool| -> Vec<BBox> {
        source.rules.iter().filter(|r| r.is_horizontal == horizontal).map(|r| r.bbox).collect()
    };
    let (horizontals, verticals) = (rules(true), rules(false));
    let strokes: Vec<BBox> = source.paths.iter().filter(|p| p.stroked).map(|p| p.bbox).collect();
    let is_frame = |frame: &&BBox| {
        let wide = geom::width(frame);
        geom::share_in(frame, &bbox) >= 0.8
            && within(wide, 0.4 * width, 1.15 * width)
            && within(geom::height(frame), 0.035 * height, 0.45 * height)
            && [frame[1], frame[3]].iter().all(|edge| {
                horizontals.iter().any(|rule| {
                    near(geom::center_y(rule), *edge) && rule[2].min(frame[2]) - rule[0].max(frame[0]) >= 0.85 * wide
                })
            })
    };
    let frames: Vec<BBox> = strokes.iter().filter(is_frame).copied().collect();
    if frames.is_empty() {
        return None;
    }
    let lines: Vec<&Line> = source.lines().into_iter().filter(|l| !pyext::strip(&l.text).is_empty()).collect();
    let mut parts = vec![bbox];
    let mut owned = HashSet::new();
    for path in source.paths.iter().filter(|path| path.filled) {
        let panel = path.bbox;
        if !within(geom::width(&panel), 2.0 * em, 0.45 * width)
            || !within(geom::height(&panel), 2.0 * em, 0.45 * height)
            || !(bbox[1] - em <= panel[1] && panel[1] <= panel[3] && panel[3] <= bbox[3] + em)
        {
            continue;
        }
        let is_left = panel[2] <= bbox[0] + tolerance;
        if !is_left && panel[0] < bbox[2] - tolerance {
            continue;
        }
        let outlines: Vec<&BBox> = strokes.iter().filter(|s| (0..4).all(|i| near(panel[i], s[i]))).collect();
        let Some(outline) = geom::hull(outlines) else { continue };
        let panel = geom::union(&panel, &outline);
        let members: Vec<&&Line> = (lines.iter())
            .filter(|line| line.is_upright() && geom::share_in(&line.ink_or_box(), &panel) >= 0.95)
            .collect();
        let centers = || members.iter().map(|line| geom::center_y(&line.bbox));
        let spread = geom::largest(centers()).unwrap_or(0.0) - geom::smallest(centers()).unwrap_or(0.0);
        if members.len() < 2 || spread < 0.75 * em {
            continue;
        }
        for frame in &frames {
            let edge = if is_left { frame[0] } else { frame[2] };
            for leader in &horizontals {
                let (inner, outer) = if is_left { (leader[2], leader[0]) } else { (leader[0], leader[2]) };
                let y = geom::center_y(leader);
                if within(geom::width(leader), 0.7 * em, 0.55 * width)
                    && near(inner, edge)
                    && frame[1] + tolerance < y
                    && y < frame[3] - tolerance
                    && reaches_label((outer, y), &panel, &verticals, tolerance, 0.25 * height)
                {
                    parts.extend([panel, *leader, *frame]);
                    owned.extend(members.iter().map(|line| line.source));
                }
            }
        }
    }
    let combined = geom::hull(&parts).filter(|_| parts.len() > 1)?;
    let intrudes = |line: &&Line| !owned.contains(&line.source) && geom::share_in(&line.ink_or_box(), &combined) > 0.1;
    let collides = |other: &ImageInfo| {
        !std::ptr::eq(other, image)
            && geom::area(&other.bbox) >= 0.02 * geom::area(&bbox)
            && geom::share_in(&other.bbox, &combined) >= 0.1
    };
    (!lines.iter().any(intrudes) && !images.iter().any(collides)).then_some(combined)
}

/// The images with exactly one caption right below.
fn captioned(source: &Source, images: &[ImageInfo], candidates: &[&ImageInfo]) -> BoxMap<(BBox, String)> {
    let mut rows: Vec<(BBox, Vec<(BBox, String)>)> = Vec::new();
    let lines = source.lines();
    for line in lines.iter().filter(|line| line.is_upright()) {
        let start = pyext::casefold(pyext::lstrip(&line.text));
        if !["fig", "图", "chart", "diagram", "scheme"].iter().any(|s| start.starts_with(s)) || !is_caption(&line.text)
        {
            continue;
        }
        let em = geom::height(&line.bbox).max(1.0);
        let is_near = |image: &&ImageInfo| {
            let gap = line.bbox[1] - image.bbox[3];
            0.0 <= gap && gap <= 2.0 * em && geom::overlap_x(&image.bbox, &line.bbox) >= 0.75
        };
        let mut near = images.iter().filter(is_near);
        let (Some(image), None) = (near.next(), near.next()) else { continue };
        let covers = |other: &BBox| geom::share_in(other, &image.bbox) > 0.1;
        if !candidates.contains(&image)
            || lines.iter().any(|l| !pyext::strip(&l.text).is_empty() && covers(&l.ink_or_box()))
            || images.iter().any(|other| !std::ptr::eq(other, image) && covers(&other.bbox))
        {
            continue;
        }
        let row = (line.bbox, line.text.clone());
        match rows.iter_mut().find(|(bbox, _)| *bbox == image.bbox) {
            Some((_, found)) => found.push(row),
            None => rows.push((image.bbox, vec![row])),
        }
    }
    rows.into_iter().filter(|(_, found)| found.len() == 1).map(|(bbox, mut found)| (bbox, found.remove(0))).collect()
}
