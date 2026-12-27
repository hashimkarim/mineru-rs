use std::mem;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use imgops::Image;
use mozjpeg_sys as sys;
use sys::{J_COLOR_SPACE, boolean, jpeg_common_struct, jpeg_decompress_struct};

use crate::bytes::Reader;
use crate::{Error, Picture, Pixels, Result, broken};

/// How the colours are stored in the file.
#[derive(Clone, Copy, PartialEq)]
pub enum Colors {
    /// As the file says.
    Marked,
    YCbCr,
    /// As they are to be returned.
    Plain,
}

/// Decoded samples, `parts` in each pixel.
pub struct Samples {
    pub w: usize,
    pub h: usize,
    pub parts: usize,
    pub data: Vec<u8>,
}

pub fn open(data: &[u8]) -> Result<Picture> {
    open_reduced(data, 1)
}

/// With each side divided by 1, 2, 4 or 8, which takes less time and memory
/// than making the whole picture smaller.
pub fn open_reduced(data: &[u8], divisor: u32) -> Result<Picture> {
    let header = Header::read(data)?;
    let samples = decode_reduced(&[data], Colors::Marked, divisor)?;
    let (w, h) = (samples.w, samples.h);
    let pixels = match samples.parts {
        1 => Pixels::Gray(Image::from_vec(w, h, samples.data)),
        3 => Pixels::Rgb(Image::from_vec(w, h, samples.data.as_chunks().0.to_vec())),
        // Adobe stores ink the other way round, and Pillow takes all files for Adobe's.
        _ => Pixels::Cmyk(Image::from_vec(
            w,
            h,
            samples.data.as_chunks().0.iter().map(|p: &[u8; 4]| p.map(|v| 255 - v)).collect(),
        )),
    };
    Ok(Picture { pixels, frames: header.frames })
}

struct Header {
    /// More than one in files with several pictures (MPO).
    frames: usize,
}

impl Header {
    /// Reads up to the first scan and refuses what Pillow refuses.
    fn read(data: &[u8]) -> Result<Self> {
        let mut reader = Reader::big(data);
        reader.at = 2;
        let mut has_frame = false;
        let mut frames = 1;
        loop {
            // What is between the segments is skipped.
            while reader.u8()? != 0xff {}
            let mut code = reader.u8()?;
            while code == 0xff {
                code = reader.u8()?;
            }
            match code {
                0 | 0xc8 | 0xd0..=0xd9 | 0xf0..=0xfd => continue,
                1..0xc0 => return Err(Error::Unknown),
                _ => {}
            }
            let len = usize::from(reader.u16()?);
            let len = len.checked_sub(2).ok_or(Error::Unknown)?;
            let Ok(body) = reader.take(len) else { return broken("Truncated File Read") };
            match code {
                0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf | 0xde => {
                    let &[bits, h0, h1, w0, w1, layers, ..] = body else { return Err(Error::Unknown) };
                    let is_empty = [h0, h1] == [0, 0] || [w0, w1] == [0, 0];
                    if bits != 8 || ![1, 3, 4].contains(&layers) || is_empty {
                        return Err(Error::Unknown);
                    }
                    has_frame = true;
                }
                0xe2 if body.starts_with(b"MPF\0") => frames = pictures(&body[4..]).unwrap_or(1),
                0xda if has_frame => return Ok(Header { frames }),
                0xda => return Err(Error::Unknown),
                _ => {}
            }
        }
    }
}

/// The number of pictures in a multi-picture index, a small TIFF directory.
fn pictures(index: &[u8]) -> Option<usize> {
    let mut reader = Reader { data: index, at: 4, is_big: index.starts_with(b"MM") };
    reader.at = reader.u32().ok()? as usize;
    let count = reader.u16().ok()?;
    for _ in 0..count {
        let (tag, _kind, _count) = (reader.u16().ok()?, reader.u16().ok()?, reader.u32().ok()?);
        let value = reader.u32().ok()?;
        if tag == 0xb001 {
            return Some(value as usize);
        }
    }
    None
}

/// What libjpeg could not read, carried out of it by unwinding.
struct Failed;

unsafe extern "C-unwind" fn fail(_: &mut jpeg_common_struct) {
    resume_unwind(Box::new(Failed));
}

unsafe extern "C-unwind" fn ignore(_: &mut jpeg_common_struct, _level: i32) {}

unsafe extern "C-unwind" fn nothing(_: &mut jpeg_decompress_struct) {}

/// No more data: libjpeg stops, and its caller sees that rows are missing.
unsafe extern "C-unwind" fn no_more(_: &mut jpeg_decompress_struct) -> boolean {
    0
}

unsafe extern "C-unwind" fn skip(info: &mut jpeg_decompress_struct, count: std::ffi::c_long) {
    // SAFETY: the source manager is ours and stays valid while decoding.
    unsafe {
        let source = &mut *info.src;
        let count = usize::try_from(count).unwrap_or(0).min(source.bytes_in_buffer);
        source.next_input_byte = source.next_input_byte.add(count);
        source.bytes_in_buffer -= count;
    }
}

/// Decodes the last of `streams`, after the tables in those before it.
pub fn decode(streams: &[&[u8]], colors: Colors) -> Result<Samples> {
    decode_reduced(streams, colors, 1)
}

fn decode_reduced(streams: &[&[u8]], colors: Colors, divisor: u32) -> Result<Samples> {
    // SAFETY: both structures are plain C data for which zeros are valid, and
    // stay in place until `jpeg_destroy_decompress`. The source points into
    // `streams`. Errors unwind through libjpeg, which is built for it, and are
    // caught here before anything is dropped.
    unsafe {
        let mut errors: sys::jpeg_error_mgr = mem::zeroed();
        let mut info: jpeg_decompress_struct = mem::zeroed();
        info.common.err = sys::jpeg_std_error(&mut errors);
        (*info.common.err).error_exit = Some(fail);
        (*info.common.err).emit_message = Some(ignore);
        let mut source: sys::jpeg_source_mgr = mem::zeroed();
        source.init_source = Some(nothing);
        source.fill_input_buffer = Some(no_more);
        source.skip_input_data = Some(skip);
        source.resync_to_restart = Some(sys::jpeg_resync_to_restart);
        source.term_source = Some(nothing);
        let mut too_large = None;
        let out = catch_unwind(AssertUnwindSafe(|| {
            sys::jpeg_create_decompress(&mut info);
            info.src = &mut source;
            read(&mut info, streams, colors, divisor, &mut too_large)
        }));
        let left = source.bytes_in_buffer;
        sys::jpeg_destroy_decompress(&mut info);
        match out {
            Ok(Some(samples)) => Ok(samples),
            Ok(None) if too_large.is_some() => Err(too_large.unwrap_or(crate::Error::Unknown)),
            Ok(None) => broken(format!("image file is truncated ({left} bytes not processed)")),
            Err(_) => broken("broken data stream when reading image file"),
        }
    }
}

/// `None` if the data ends too early.
unsafe fn read(
    info: &mut jpeg_decompress_struct,
    streams: &[&[u8]],
    colors: Colors,
    divisor: u32,
    too_large: &mut Option<crate::Error>,
) -> Option<Samples> {
    const HEADER_OK: i32 = 1;
    let (last, tables) = streams.split_last()?;
    // SAFETY: see `decode`; each row pointer is into `data`, which has room for
    // `output_height` rows of `output_width * out_color_components` bytes.
    unsafe {
        for stream in tables {
            ((*info.src).next_input_byte, (*info.src).bytes_in_buffer) = (stream.as_ptr(), stream.len());
            sys::jpeg_read_header(info, 0);
        }
        ((*info.src).next_input_byte, (*info.src).bytes_in_buffer) = (last.as_ptr(), last.len());
        if sys::jpeg_read_header(info, 1) != HEADER_OK {
            return None;
        }
        info.scale_denom = divisor;
        let side = |n: u32| n.div_ceil(divisor) as usize;
        if let Err(e) = crate::check_size(side(info.image_width), side(info.image_height)) {
            *too_large = Some(e);
            return None;
        }
        match colors {
            Colors::Marked => {}
            Colors::YCbCr if info.num_components == 3 => {
                info.jpeg_color_space = J_COLOR_SPACE::JCS_YCbCr;
                info.out_color_space = J_COLOR_SPACE::JCS_RGB;
            }
            _ => {
                info.jpeg_color_space = J_COLOR_SPACE::JCS_UNKNOWN;
                info.out_color_space = J_COLOR_SPACE::JCS_UNKNOWN;
            }
        }
        if info.num_components == 4 && colors == Colors::Marked {
            info.out_color_space = J_COLOR_SPACE::JCS_CMYK;
        }
        if sys::jpeg_start_decompress(info) == 0 {
            return None;
        }
        let (w, h) = (info.output_width as usize, info.output_height as usize);
        let parts = info.out_color_components as usize;
        let mut data = vec![0u8; w * h * parts];
        while (info.output_scanline as usize) < h {
            let mut row = data.as_mut_ptr().add(info.output_scanline as usize * w * parts);
            if sys::jpeg_read_scanlines(info, &mut row, 1) == 0 {
                return None;
            }
        }
        sys::jpeg_finish_decompress(info);
        Some(Samples { w, h, parts, data })
    }
}
