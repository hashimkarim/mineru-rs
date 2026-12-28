//! Drawings in Windows' WMF and EMF formats as SVG or PNG, the same as
//! metafile-render 0.4.2 makes them: it is what MinerU uses for the drawings in
//! office files.
//!
//! The records of a file are played to a list of shapes, texts and pictures
//! ([`draw`]), which is then written as SVG ([`svg`]) or drawn ([`raster`]).

mod draw;
mod fonts;
mod gdi;
mod header;
mod limits;
mod plus;
mod raster;
mod read;
mod shape;
mod svg;

use draw::Document;
pub use header::is_metafile;
use header::{Kind, Plus, header};
use raster::Drawer;
use read::{Reader, Records};

/// Dots in an inch of a drawing that says how large it is.
pub const DPI: f64 = 200.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Malformed(&'static str),
    /// It takes too much memory or time.
    Limit(&'static str),
    Unsupported(&'static str),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (Error::Malformed(why) | Error::Limit(why) | Error::Unsupported(why)) = self;
        f.write_str(why)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

fn malformed<T>(why: &'static str) -> Result<T> {
    Err(Error::Malformed(why))
}

/// Fonts are kept only while a drawing is made.
struct Fonts;

impl Drop for Fonts {
    fn drop(&mut self) {
        fonts::forget();
    }
}

/// Plays all records. `size` is what the drawing should have in pixels,
/// instead of what it says about itself.
fn play(data: &[u8], size: Option<(usize, usize)>) -> Result<Document> {
    let header = header(data, size)?;
    let mut player = gdi::Player::new(&header);
    let is_emf = header.kind != Kind::Wmf;
    let mut newer = match header.kind {
        Kind::Emf(Plus::Only) => Some(plus::Player::new(header.bounds, header.density)),
        _ => None,
    };
    for record in Records::new(data, header.start, header.end, is_emf)? {
        let record = record?;
        match &mut newer {
            Some(newer) if record.kind == 70 => newer.comment(record.data, &mut player)?,
            Some(newer) if !newer.is_gdi_active() || matches!(record.kind, 1 | 14) => {}
            _ if is_emf => gdi::play_emf(&mut player, record.kind, &record.data)?,
            _ => gdi::play_wmf(&mut player, record.kind, &Reader(&record.data.0[6..]))?,
        }
    }
    if let Some(newer) = newer {
        newer.finish(&player)?;
    }
    if player.drawing.is_partial {
        pyext::log::Logger("metafile").warning("Parts of a drawing cannot be shown as they should be");
    }
    Document::new(player.drawing, header.bounds, header.size)
}

/// Makes an SVG file, with a picture of the drawing in it for programs that
/// need one.
pub fn svg(data: &[u8], size: Option<(usize, usize)>) -> Result<Vec<u8>> {
    let _fonts = Fonts;
    svg::write(&play(data, size)?).map(String::into_bytes)
}

pub fn png(data: &[u8], size: Option<(usize, usize)>) -> Result<Vec<u8>> {
    let _fonts = Fonts;
    let document = play(data, size)?;
    raster::png(&raster::smooth(&document, &mut Drawer::default())?, Some(DPI as u32))
}
