use std::io::Cursor;

use imgops::Image;

use crate::{Error, Picture, Pixels, Result, broken};

use crate::bytes::unpack;

pub fn open(data: &[u8]) -> Result<Picture> {
    let mut decoder = png::Decoder::new(Cursor::new(data));
    // Pillow does not check the checksums of what it does not need either.
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    let mut reader = decoder.read_info().map_err(|e| match e {
        png::DecodingError::IoError(_) => Error::Broken("Truncated File Read".into()),
        _ => Error::Unknown,
    })?;
    let info = reader.info();
    let (w, h) = (info.width as usize, info.height as usize);
    crate::check_size(w, h)?;
    let (color, depth) = (info.color_type, info.bit_depth as u32);
    let table: Vec<[u8; 3]> = info.palette.as_deref().unwrap_or(&[]).as_chunks().0.to_vec();
    // The default image is a frame of its own if the first one comes later.
    let frames =
        info.animation_control.map_or(1, |a| a.num_frames as usize + usize::from(info.frame_control.is_none()));
    let Some(size) = reader.output_buffer_size() else { return broken("broken PNG file") };
    let mut bytes = vec![0; size];
    let frame = match reader.next_frame(&mut bytes) {
        Ok(frame) => frame,
        Err(png::DecodingError::IoError(_)) => return broken("image file is truncated"),
        Err(_) => return broken("broken data stream when reading image file"),
    };
    let rows = |bits: u32| bytes.chunks(frame.line_size).flat_map(move |row| unpack(row, bits, w)).collect::<Vec<u8>>();
    // Every second byte is the low half of a 16-bit sample.
    let step = if depth == 16 { 2 } else { 1 };
    fn pixels<const N: usize>(bytes: &[u8], step: usize) -> Vec<[u8; N]> {
        bytes.chunks_exact(N * step).map(|p| std::array::from_fn(|i| p[i * step])).collect()
    }
    use png::ColorType::*;
    let pixels = match (color, depth) {
        (Grayscale, 1) => Pixels::Bits(Image::from_vec(w, h, rows(1).into_iter().map(|v| v * 255).collect())),
        (Grayscale, 16) => {
            let values = bytes.as_chunks().0.iter().map(|b| u16::from_be_bytes(*b)).collect();
            Pixels::Gray16(Image::from_vec(w, h, values))
        }
        (Grayscale, bits) => {
            let full = 255 / ((1u32 << bits) - 1) as u8;
            Pixels::Gray(Image::from_vec(w, h, rows(bits).into_iter().map(|v| v * full).collect()))
        }
        (Rgb, _) => Pixels::Rgb(Image::from_vec(w, h, pixels(&bytes, step))),
        (Indexed, bits) => Pixels::Indexed(Image::from_vec(w, h, rows(bits)), table),
        (GrayscaleAlpha, 8) => Pixels::GrayAlpha(Image::from_vec(w, h, pixels(&bytes, 1))),
        (GrayscaleAlpha, _) => {
            let gray: Vec<[u8; 2]> = pixels(&bytes, 2);
            Pixels::Rgba(Image::from_vec(w, h, gray.into_iter().map(|[v, a]| [v, v, v, a]).collect()))
        }
        (Rgba, _) => Pixels::Rgba(Image::from_vec(w, h, pixels(&bytes, step))),
    };
    Ok(Picture { pixels, frames })
}
