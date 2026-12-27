//! Reads very large PNG files some rows at a time, and plans their pages in
//! windows that overlap: the port of `document/_streaming_png.py`.

use std::io::Read;

use docvortex_core::png_stream::unfilter_to_rgb;
use flate2::read::ZlibDecoder;
use sha2::{Digest, Sha256};

use crate::image::{PageImage, Pages, Prepared, compressed, note_intent};
use crate::plan::{Encoding, MOST_IN_MEMORY, Options, Plan, Protected, Regions, Rows, Status, Summary, hex, sha256};
use crate::plan::{describe, search};
use crate::{Error, Result, invalid, limit};

/// Files with more pixels are read this way.
pub const MANY_PIXELS: usize = 50_000_000;
const MOST_WIDTH: usize = 8192;
/// How much is taken out of the file at a time.
const BATCH: usize = 1 << 20;

/// The number of pixels that the start of a PNG file gives.
pub fn pixel_count(data: &[u8]) -> Option<usize> {
    let header = data.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR")?;
    let &[w0, w1, w2, w3, h0, h1, h2, h3] = header.get(..17)?.first_chunk::<8>()?;
    let side = |bytes| u32::from_be_bytes(bytes) as usize;
    Some(side([w0, w1, w2, w3]).saturating_mul(side([h0, h1, h2, h3])))
}

pub struct File<'a> {
    data: &'a [u8],
    width: usize,
    height: usize,
    depth: u8,
    color: u8,
    /// Compression, filter and interlacing; all 0 in most files.
    methods: [u8; 3],
    palette: Option<&'a [u8]>,
    transparent: Option<&'a [u8]>,
    profile: Option<Vec<u8>>,
    is_upright: bool,
    /// The parts of the pixels' data.
    parts: Vec<&'a [u8]>,
}

impl<'a> File<'a> {
    pub fn read(data: &'a [u8]) -> Result<Self> {
        let mut rest = data.get(8..).unwrap_or_default();
        let mut next = || -> Result<(&'a [u8], &'a [u8])> {
            let len = rest.first_chunk().map(|len| u32::from_be_bytes(*len) as usize);
            let part = len.and_then(|len| rest.get(..len.checked_add(12)?));
            let Some(part) = part else { return invalid("Truncated PNG or missing IEND") };
            rest = &rest[part.len()..];
            let (body, sum) = part[4..].split_at(part.len() - 8);
            let mut crc = flate2::Crc::new();
            crc.update(body);
            if crc.sum().to_be_bytes() != sum {
                return invalid("Invalid PNG chunk length or checksum");
            }
            Ok(body.split_at(4))
        };
        let (kind, header) = next()?;
        let (b"IHDR", &[_, _, _, _, _, _, _, _, depth, color, a, b, c]) = (kind, header) else {
            return invalid("Invalid PNG header");
        };
        let side = |at: usize| header[at..at + 4].iter().fold(0, |n, b| n << 8 | usize::from(*b));
        if side(0) == 0 || side(4) == 0 || !matches!(color, 0 | 2 | 3 | 4 | 6) {
            return invalid("Invalid PNG dimensions or color type");
        }
        let mut out = File {
            data,
            width: side(0),
            height: side(4),
            depth,
            color,
            methods: [a, b, c],
            palette: None,
            transparent: None,
            profile: None,
            is_upright: true,
            parts: Vec::new(),
        };
        let mut is_closed = false;
        let mut has_frame = false;
        loop {
            let (kind, body) = next()?;
            let is_after = !out.parts.is_empty();
            is_closed |= is_after && kind != b"IDAT";
            match kind {
                b"IHDR" => return invalid("Duplicate PNG header"),
                b"IDAT" if is_closed => return invalid("Nonconsecutive PNG IDAT"),
                b"IDAT" => out.parts.push(body),
                b"IEND" if !body.is_empty() || !is_after => return invalid("Invalid PNG end or missing IDAT"),
                b"IEND" => return Ok(out),
                b"PLTE" => {
                    if is_after || out.palette.is_some() || !(1..=768).contains(&body.len()) || body.len() % 3 != 0 {
                        return invalid("Invalid PNG palette");
                    }
                    out.palette = Some(body);
                }
                b"tRNS" => {
                    if is_after || out.transparent.is_some() || body.len() > 256 {
                        return invalid("Invalid PNG transparency");
                    }
                    out.transparent = Some(body);
                }
                b"tEXt" | b"zTXt" | b"iTXt" => {
                    let marks = [&b"XML:com.adobe.xmp\0"[..], b"Raw profile type exif\0"];
                    out.is_upright &= !marks.iter().any(|mark| body.starts_with(mark));
                }
                b"eXIf" => out.is_upright &= orientation(body) == Some(1),
                b"iCCP" if matches!(color, 2 | 3 | 6) => out.profile = profile(body)?,
                b"acTL" => {
                    if body.len() != 8 || is_after {
                        return invalid("Invalid PNG animation control");
                    }
                    if body[..4] != [0, 0, 0, 1] {
                        out.is_upright = false;
                    }
                }
                b"fcTL" => {
                    if is_after || std::mem::replace(&mut has_frame, true) {
                        out.is_upright = false;
                    }
                }
                _ if kind[0].is_ascii_uppercase() => return invalid("Unsupported critical PNG chunk"),
                _ => {}
            }
        }
    }

    pub fn can_stream(&self) -> bool {
        self.width * self.height > MANY_PIXELS
            && self.width <= MOST_WIDTH
            && self.height > self.width
            && self.depth == 8
            && self.methods == [0; 3]
            && self.is_upright
    }

    fn mode(&self) -> &'static str {
        match self.color {
            0 => "L",
            2 => "RGB",
            3 => "P",
            4 => "LA",
            _ => "RGBA",
        }
    }
}

/// The orientation in Exif data; `None` if they are damaged.
fn orientation(exif: &[u8]) -> Option<u16> {
    let is_big = match exif.get(..2)? {
        b"MM" => true,
        b"II" => false,
        _ => return None,
    };
    let short = |at: usize| {
        let bytes = *exif.get(at..)?.first_chunk()?;
        Some(if is_big { u16::from_be_bytes(bytes) } else { u16::from_le_bytes(bytes) })
    };
    let long = |at: usize| {
        let bytes = *exif.get(at..)?.first_chunk()?;
        Some(if is_big { u32::from_be_bytes(bytes) } else { u32::from_le_bytes(bytes) } as usize)
    };
    let start = long(4)?;
    if short(2)? != 42 || start < 8 {
        return None;
    }
    let count = usize::from(short(start)?);
    if start + 2 + 12 * count + 4 > exif.len() {
        return None;
    }
    for at in (0..count).map(|i| start + 2 + 12 * i) {
        if short(at)? == 274 {
            let is_one = short(at + 2)? == 3 && long(at + 4)? == 1;
            return short(at + 8).filter(|v| is_one && (1..=8).contains(v));
        }
    }
    Some(1)
}

fn profile(body: &[u8]) -> Result<Option<Vec<u8>>> {
    let end = body.iter().take(80).position(|b| *b == 0).filter(|end| *end > 0 && body.get(end + 1) == Some(&0));
    let Some(end) = end else { return invalid("Malformed PNG iCCP") };
    let mut out = Vec::new();
    let mut packed = ZlibDecoder::new(&body[end + 2..]).take((4 << 20) + 1);
    if packed.read_to_end(&mut out).is_err() {
        return invalid("Malformed PNG iCCP");
    }
    crate::image::rgb_profile(out)
}

/// The data of all parts, one after the other.
struct Joined<'a>(std::vec::IntoIter<&'a [u8]>, &'a [u8]);

impl Read for Joined<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        while self.1.is_empty() {
            let Some(part) = self.0.next() else { return Ok(0) };
            self.1 = part;
        }
        self.1.read(out)
    }
}

struct RowReader<'a> {
    file: &'a File<'a>,
    decoder: ZlibDecoder<Joined<'a>>,
    /// The last row, on which the next one builds.
    before: Vec<u8>,
    done: usize,
    digest: Sha256,
}

impl<'a> RowReader<'a> {
    fn new(file: &'a File<'a>) -> Self {
        let channels = [1, 0, 3, 1, 2, 0, 4][usize::from(file.color)];
        Self {
            file,
            decoder: ZlibDecoder::new(Joined(file.parts.clone().into_iter(), &[])),
            before: vec![0; file.width * channels],
            done: 0,
            digest: Sha256::new(),
        }
    }

    /// Adds rows to `out`, but not more than a batch.
    fn read(&mut self, most: usize, out: &mut Vec<u8>) -> Result<()> {
        let file = self.file;
        let row = self.before.len() + 1;
        let batch = (BATCH / row.max(3 * file.width)).max(1);
        let count = most.min(batch).min(file.height - self.done);
        let mut packed = vec![0; count * row];
        if self.decoder.read_exact(&mut packed).is_err() {
            return invalid("Truncated PNG scanlines");
        }
        let (rgb, before) =
            unfilter_to_rgb(&packed, &self.before, file.width, file.color, file.palette, file.transparent)
                .map_err(|e| Error::Invalid(e.into()))?;
        self.before = before;
        self.done += count;
        self.digest.update(&rgb);
        out.extend(rgb);
        if self.done == file.height && !matches!(self.decoder.read(&mut [0]), Ok(0)) {
            return invalid("Incorrect PNG scanline length or truncated zlib stream");
        }
        Ok(())
    }
}

/// The height to aim for, and the least and the greatest one: as DocVortex's
/// Rust code works them out.
fn heights(width: usize, options: &Options) -> [usize; 3] {
    let raw = ((width as f64 * options.target_ratio + 0.5).floor() as usize).max(1);
    let (mut target, mut most) = (raw, (raw * 3 / 2).max(1));
    if let Some(cap) = options.max_page_height.filter(|cap| most > *cap) {
        most = cap.max(1);
        target = raw.min((most * 5 / 6).max(1));
    }
    [target, most.min((target * 3 / 5).max(1)), most]
}

/// How many rows are looked at together, and how many of them the next
/// window sees again.
fn window(file: &File, options: &Options) -> [usize; 2] {
    let [target, _, most] = heights(file.width, options);
    let shrink = file.width.div_ceil(768);
    let small = file.width.div_ceil(shrink);
    let in_memory = 36_000_000.min(MOST_IN_MEMORY) / file.width;
    let in_search = (options.max_analysis_pixels / small).max(1) * shrink;
    let wanted = (6 * target.max(most)).max(12_000).min(in_search).max(2 * most + 1).max(256);
    let rows = file.height.min(in_memory).min(wanted);
    [rows, (rows / 2).min(2 * most.max(target))]
}

/// The pages as they are found.
struct Pager<'a> {
    file: &'a File<'a>,
    options: &'a Options,
    cuts: Vec<usize>,
    images: Vec<PageImage>,
    regions: Regions,
    summary: Summary,
    edges_left: usize,
}

impl Pager<'_> {
    fn search(&mut self, rgb: &[u8], height: usize, cap: Option<usize>) -> Result<(Vec<usize>, Summary, Regions)> {
        if self.edges_left == 0 {
            return limit("resource_limit: search edge budget exceeded");
        }
        let Some(pages) = (self.options.max_pages + 1).checked_sub(self.cuts.len()).filter(|n| *n > 0) else {
            return limit("resource_limit: output page budget exceeded");
        };
        let options = Options {
            max_search_edges: self.edges_left,
            max_pages: pages,
            max_page_height: cap,
            ..self.options.clone()
        };
        let out = search(rgb, [self.file.width, height], &options, Protected::default())?;
        self.edges_left = self.edges_left.saturating_sub(out.1.edges);
        Ok(out)
    }

    fn run(&mut self, reader: &mut RowReader) -> Result<()> {
        let (width, height) = (self.file.width, self.file.height);
        let [usual, again] = window(self.file, self.options);
        let most = MOST_IN_MEMORY / width;
        let row = width * 3;
        let mut rgb: Vec<u8> = Vec::new();
        let mut rows = usual;
        loop {
            let origin = self.cuts[self.cuts.len() - 1];
            let end = height.min(origin + rows);
            rgb.reserve_exact(((end - origin) * row).saturating_sub(rgb.len()));
            while reader.done < end {
                reader.read(end - reader.done, &mut rgb)?;
            }
            let have = reader.done - origin;
            let cap = self.options.max_page_height;
            let (mut cuts, mut summary, mut regions) = self.search(&rgb, have, cap)?;
            let is_last = reader.done == height;
            // cuts near the end could be better with what comes after them
            let inner = &cuts[1..cuts.len() - 1];
            let stop = if is_last { Some(have) } else { inner.iter().rev().find(|c| **c + again <= have).copied() };
            let stop = match stop {
                Some(stop) => stop,
                None if rows < most => {
                    rows = most.min(rows * 2);
                    continue;
                }
                None => {
                    if cuts.len() <= 2 && have > 64 && cap.is_none_or(|cap| cap >= have) {
                        let wanted = pyext::round0(width as f64 * self.options.target_ratio) as usize;
                        let cap = wanted.min(have * 3 / 4).max(64);
                        (cuts, summary, regions) = self.search(&rgb, have, Some(cap))?;
                    }
                    if cuts.len() <= 2 {
                        return limit("Single unpartitionable region exceeds streaming band pixel budget");
                    }
                    cuts[cuts.len() - 2]
                }
            };
            self.take(&rgb, origin, stop, &cuts, &summary, &regions);
            if stop == have {
                return Ok(());
            }
            rgb.drain(..stop * row);
            rows = usual;
        }
    }

    /// Makes pages of the rows before `stop`.
    fn take(&mut self, rgb: &[u8], origin: usize, stop: usize, cuts: &[usize], summary: &Summary, regions: &Regions) {
        let row = self.file.width * 3;
        for page in cuts.windows(2).take_while(|page| page[1] <= stop) {
            let size = [self.file.width, page[1] - page[0]];
            let points = size.map(|side| side as f64 * 72.0 / self.options.dpi);
            self.images.push(compressed(&rgb[page[0] * row..page[1] * row], size, points));
            self.cuts.push(origin + page[1]);
        }
        let moved = |[a, b]: &Rows| [origin + a, origin + b];
        self.regions.tables.extend(regions.tables.iter().filter(|[a, _]| *a > 0 && *a <= stop).map(moved));
        let is_cut = |[a, b]: &&Rows| cuts.iter().find(|cut| *cut > a).is_some_and(|cut| cut < b && *cut <= stop);
        self.regions.soft.extend(regions.soft.iter().filter(is_cut).map(moved));
        let all = &mut self.summary;
        let [width, _] = summary.analysis;
        all.analysis[0] = if all.analysis[0] == 0 { width } else { all.analysis[0].min(width) };
        all.analysis[1] += stop.div_ceil(self.file.width.div_ceil(width));
        all.components += summary.components;
        all.candidates += summary.candidates;
        all.rejected += summary.rejected;
    }
}

pub fn prepare(file: File, options: &Options, intent: &str) -> Result<Prepared> {
    let mut reader = RowReader::new(&file);
    let mut pager = Pager {
        file: &file,
        options,
        cuts: vec![0],
        images: Vec::new(),
        regions: Regions::default(),
        summary: Summary::default(),
        edges_left: options.max_search_edges,
    };
    let (mut status, mut notes) = (Status::NotNeeded, Vec::new());
    let algorithm = "image-pagination-v9";
    if options.is_long(file.width as f64, file.height as f64) {
        pager.run(&mut reader)?;
        pager.summary.edges = options.max_search_edges - pager.edges_left;
        let [_, least, most] = heights(file.width, options);
        let pages = || pager.cuts.windows(2).map(|c| [c[0], c[1]]);
        pager.regions.tall = pages().filter(|[a, b]| b - a > most).collect();
        pager.regions.short = pages().filter(|[a, b]| b - a < least).collect();
        (status, notes) = describe(&pager.cuts, &pager.summary, &pager.regions);
    } else {
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        while reader.done < file.height {
            let mut rows = Vec::new();
            reader.read(file.height, &mut rows)?;
            // writing to memory does not fail
            let _ = std::io::Write::write_all(&mut encoder, &rows);
        }
        let pixels = [file.width, file.height];
        let points = pixels.map(|side| side as f64 * 72.0 / options.dpi);
        let data = encoder.finish().unwrap_or_default();
        pager.images.push(PageImage { pixels, points, encoding: Encoding::Flate, data });
        pager.cuts.push(file.height);
    }
    let mut plan = Plan {
        source_sha256: sha256(file.data),
        pixels_sha256: hex(&reader.digest.finalize()),
        profile_sha256: file.profile.as_deref().map(sha256),
        width: file.width,
        height: file.height,
        cuts: pager.cuts,
        options: options.clone(),
        status,
        notes,
        source_mode: file.mode(),
        orientation: 1,
        has_folds: false,
        algorithm,
        encoding: Encoding::Flate,
    };
    note_intent(&mut plan, intent);
    let pages = Pages { images: pager.images, profile: file.profile.clone(), intent: intent.into(), are_folds: false };
    Ok(Prepared { pages, plan: Some(plan) })
}
