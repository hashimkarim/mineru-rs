//! Links to the outside and signature fields.

use std::ffi::c_int;

use pdfium::{Page, sys};
use unicode_normalization::UnicodeNormalization;

use crate::geom::{self, BBox, Frame, Point};
use crate::objects::Raw;

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub target: String,
    pub bboxes: Vec<BBox>,
    /// Its number among all links of the page.
    pub source_index: usize,
}

/// Invisible, hidden or not shown on screen.
const HIDDEN: c_int = 1 | 2 | 32;
const WIDGET: c_int = 20;
const SIGNATURE: c_int = 7;
const URI: std::ffi::c_ulong = 3;

/// Which targets are kept besides the allowed schemes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Allow {
    pub ftp: bool,
    pub relative: bool,
    pub fragment: bool,
    pub root_relative: bool,
}

/// The network location of a URL that starts with `//`; an error if Python's
/// `urlsplit` rejects it.
fn location(rest: &str) -> Result<(&str, &str), ()> {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, rest) = rest.split_at(end);
    let port = host.rsplit_once('@').map_or(host, |(_, h)| h);
    if host.contains('[') != host.contains(']') {
        return Err(());
    }
    if let Some((before, bracketed)) = port.split_once('[') {
        let (name, after) = bracketed.split_once(']').unwrap_or((bracketed, ""));
        let future = name.strip_prefix('v').and_then(|n| n.split_once('.')).is_some_and(|(version, address)| {
            !version.is_empty() && version.bytes().all(|b| b.is_ascii_hexdigit()) && !address.is_empty()
        });
        let address = name.split('%').next().unwrap_or("");
        if !before.is_empty()
            || !(after.is_empty() || after.starts_with(':'))
            || !(future || address.parse::<std::net::Ipv6Addr>().is_ok())
        {
            return Err(());
        }
    }
    if !host.is_ascii() {
        let plain: String = host.chars().filter(|c| !"@:#?".contains(*c)).collect();
        let normal: String = plain.nfkc().collect();
        if normal != plain && normal.contains(['/', '?', '#', '@', ':']) {
            return Err(());
        }
    }
    Ok((host, rest))
}

fn has_host(location: &str) -> bool {
    let host = location.rsplit_once('@').map_or(location, |(_, h)| h);
    let name = match host.split_once('[') {
        Some((_, bracketed)) => bracketed.split(']').next(),
        None => host.split(':').next(),
    };
    name.is_some_and(|n| !n.is_empty())
}

/// The target without spaces around it, if it is a safe one.
pub fn sanitize(value: &str, allow: Allow) -> Option<String> {
    let target = pyext::strip(value);
    if target.is_empty()
        || target == "."
        || target.chars().any(|c| (c as u32) < 32 || c as u32 == 127 || matches!(c, '<' | '>' | '\\'))
        || target.starts_with("//")
    {
        return None;
    }
    let scheme = target.split_once(':').filter(|(s, _)| {
        s.starts_with(|c: char| c.is_ascii_alphabetic())
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    });
    let (scheme, rest) = scheme.map_or((String::new(), target), |(s, rest)| (s.to_ascii_lowercase(), rest));
    let (host, rest) = match rest.strip_prefix("//") {
        Some(rest) => location(rest).ok()?,
        None => ("", rest),
    };
    let accepted = match scheme.as_str() {
        "http" | "https" => has_host(host),
        "ftp" => allow.ftp && has_host(host),
        "mailto" | "tel" => !rest.split(['?', '#']).next().unwrap_or("").is_empty(),
        "" if !host.is_empty() => false,
        "" if target.starts_with('#') => allow.fragment && !pyext::strip(&target[1..]).is_empty(),
        "" if target.starts_with('/') => allow.root_relative && allow.relative,
        "" => allow.relative,
        _ => false,
    };
    accepted.then(|| target.to_string())
}

fn uri(page: &Page, action: Raw) -> Option<String> {
    let (get, document) = (page.fns().FPDFAction_GetURIPath, page.document().raw());
    // SAFETY: the document of the action is open, and the buffer has the size that is
    // given.
    let length = unsafe { get(document, action, std::ptr::null_mut(), 0) };
    if length <= 1 {
        return None;
    }
    let mut buffer = vec![0u8; length as usize];
    // SAFETY: the document of the action is open, and the buffer has the size that is
    // given.
    let written = unsafe { get(document, action, buffer.as_mut_ptr().cast(), length) };
    if written <= 1 || written > length {
        return None;
    }
    buffer.truncate(written as usize - 1);
    String::from_utf8(buffer).ok()
}

fn seen(points: &[Point], frame: &Frame) -> Option<BBox> {
    if points.is_empty() || !geom::finite(points) {
        return None;
    }
    frame.clamp(geom::bounds(points.iter().map(|p| frame.point(*p))))
}

fn rect_points(r: &sys::RectF) -> [Point; 4] {
    let [left, bottom, right, top] = [r.left, r.bottom, r.right, r.top].map(f64::from);
    [(left, bottom), (left, top), (right, bottom), (right, top)]
}

fn regions(page: &Page, link: Raw, frame: &Frame) -> Vec<BBox> {
    let fns = page.fns();
    let mut boxes: Vec<BBox> = Vec::new();
    // SAFETY: the link and its action belong to a page that is open.
    for index in 0..unsafe { (fns.FPDFLink_CountQuadPoints)(link) } {
        let mut quad = sys::Quad::default();
        // SAFETY: the link and its action belong to a page that is open.
        if unsafe { (fns.FPDFLink_GetQuadPoints)(link, index, &mut quad) } == 0 {
            continue;
        }
        let points = quad.points.map(|[x, y]| (f64::from(x), f64::from(y)));
        if let Some(bbox) = seen(&points, frame)
            && !boxes.contains(&bbox)
        {
            boxes.push(bbox);
        }
    }
    if boxes.is_empty() {
        let mut rect = sys::RectF::default();
        // SAFETY: the link and its action belong to a page that is open.
        if unsafe { (fns.FPDFLink_GetAnnotRect)(link, &mut rect) } != 0 {
            boxes.extend(seen(&rect_points(&rect), frame));
        }
    }
    boxes.sort_by(geom::reading_order);
    boxes
}

pub fn links(page: &Page, frame: &Frame) -> Vec<Link> {
    let fns = page.fns();
    let mut found = Vec::new();
    let mut position: c_int = 0;
    for source_index in 0.. {
        let (previous, mut link) = (position, std::ptr::null_mut());
        // SAFETY: the page is open, and both places are there to be filled.
        let more = unsafe { (fns.FPDFLink_Enumerate)(page.raw(), &mut position, &mut link) } != 0;
        if !more || position <= previous {
            break;
        }
        let visible = !link.is_null()
            // SAFETY: the page and its link are there, and the annotation is closed once.
            && unsafe {
                let annotation = (fns.FPDFLink_GetAnnot)(page.raw(), link);
                !annotation.is_null() && {
                    let flags = (fns.FPDFAnnot_GetFlags)(annotation);
                    (fns.FPDFPage_CloseAnnot)(annotation);
                    flags & HIDDEN == 0
                }
            };
        if !visible {
            continue;
        }
        // SAFETY: the link and its action belong to a page that is open.
        let action = unsafe { (fns.FPDFLink_GetAction)(link) };
        // SAFETY: the link and its action belong to a page that is open.
        if action.is_null() || unsafe { (fns.FPDFAction_GetType)(action) } != URI {
            continue;
        }
        let Some(target) = uri(page, action).and_then(|u| sanitize(&u, Allow::default())) else { continue };
        let bboxes = regions(page, link, frame);
        if !bboxes.is_empty() {
            found.push(Link { target, bboxes, source_index });
        }
    }
    found
}

fn signature(page: &Page, annotation: Raw, frame: &Frame) -> Option<BBox> {
    let fns = page.fns();
    // SAFETY: the caller has the annotation of this page open.
    unsafe {
        if (fns.FPDFAnnot_GetSubtype)(annotation) != WIDGET || (fns.FPDFAnnot_GetFlags)(annotation) & HIDDEN != 0 {
            return None;
        }
        let form = page.document().form();
        let kind = if form.is_null() { -1 } else { (fns.FPDFAnnot_GetFormFieldType)(form, annotation) };
        if kind > 0 && kind != SIGNATURE {
            return None;
        }
        if kind <= 0 {
            let mut buffer = [0u16; 8];
            let size = (fns.FPDFAnnot_GetStringValue)(annotation, c"FT".as_ptr(), buffer.as_mut_ptr(), 16);
            if size != 8 || String::from_utf16_lossy(&buffer[..3]) != "Sig" {
                return None;
            }
        }
        // Without an appearance there is nothing to see.
        if (fns.FPDFAnnot_GetAP)(annotation, 0, std::ptr::null_mut(), 0) <= 2 {
            return None;
        }
        let mut rect = sys::RectF::default();
        if (fns.FPDFAnnot_GetRect)(annotation, &mut rect) == 0 {
            return None;
        }
        seen(&rect_points(&rect), frame)
    }
}

/// Where signed fields are seen.
pub fn signatures(page: &Page, frame: &Frame) -> Vec<BBox> {
    let fns = page.fns();
    let mut boxes = Vec::new();
    // SAFETY: the page is open. An index that it does not have gives null.
    for index in 0..unsafe { (fns.FPDFPage_GetAnnotCount)(page.raw()) } {
        // SAFETY: the page is open. An index that it does not have gives null.
        let annotation = unsafe { (fns.FPDFPage_GetAnnot)(page.raw(), index) };
        if !annotation.is_null() {
            boxes.extend(signature(page, annotation, frame));
            // SAFETY: the annotation was got above, and is not used after this.
            unsafe { (fns.FPDFPage_CloseAnnot)(annotation) };
        }
    }
    boxes.sort_by(geom::reading_order);
    boxes
}
