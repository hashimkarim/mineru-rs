//! Uncompressed files as Pillow writes them.

use crate::Rgb;

/// `Image.save(…, "BMP")`
pub fn encode_bmp(image: &Rgb) -> Vec<u8> {
    let stride = (image.w * 3).next_multiple_of(4);
    let size = stride * image.h;
    let mut out = b"BM".to_vec();
    // 96 dots per inch
    let head = [54 + size, 0, 54, 40, image.w, image.h, 1 | 24 << 16, 0, size, 3780, 3780, 0, 0];
    out.extend(head.iter().flat_map(|v| (*v as u32).to_le_bytes()));
    for y in (0..image.h).rev() {
        out.extend(image.row(y).iter().flat_map(|[r, g, b]| [*b, *g, *r]));
        out.resize(out.len() + stride - image.w * 3, 0);
    }
    out
}

/// `Image.save(…, "TIFF")`
pub fn encode_tiff(image: &Rgb) -> Vec<u8> {
    const SHORT: u16 = 3;
    const LONG: u16 = 4;
    // The entries end at byte 134; the three sample sizes are before the pixels.
    let entries = [
        (256, LONG, 1, image.w),
        (257, LONG, 1, image.h),
        (258, SHORT, 3, 134),
        (259, SHORT, 1, 1),
        (262, SHORT, 1, 2),
        (273, LONG, 1, 140),
        (277, SHORT, 1, 3),
        (278, LONG, 1, image.h),
        (279, LONG, 1, image.w * image.h * 3),
        (284, SHORT, 1, 1),
    ];
    let mut out = b"II*\0\x08\0\0\0".to_vec();
    out.extend((entries.len() as u16).to_le_bytes());
    for (tag, kind, count, value) in entries {
        out.extend(u16::to_le_bytes(tag));
        out.extend(kind.to_le_bytes());
        out.extend(u32::to_le_bytes(count));
        out.extend((value as u32).to_le_bytes());
    }
    out.extend([0, 0, 0, 0, 8, 0, 8, 0, 8, 0]);
    out.extend(image.data.as_flattened());
    out
}
