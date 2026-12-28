//! WebP files as Pillow writes them, with the same library.

use std::mem::MaybeUninit;

use libwebp_sys as sys;

use crate::{Image, Rgb};

/// `Image.save(…, "WEBP", quality=…, method=…)`, lossy. `None` for an image
/// that is empty or too large for the format.
pub fn encode_webp(image: &Rgb, quality: f32, method: i32) -> Option<Vec<u8>> {
    encode(image, sys::WebPPictureImportRGB, quality, method)
}

/// The same for an image with transparent places.
pub fn encode_webp_alpha(image: &Image<[u8; 4]>, quality: f32, method: i32) -> Option<Vec<u8>> {
    encode(image, sys::WebPPictureImportRGBA, quality, method)
}

type Import = unsafe extern "C" fn(*mut sys::WebPPicture, *const u8, i32) -> i32;

/// `import` takes rows of pixels with `N` bytes.
fn encode<const N: usize>(image: &Image<[u8; N]>, import: Import, quality: f32, method: i32) -> Option<Vec<u8>> {
    let (w, h) = (i32::try_from(image.w).ok()?, i32::try_from(image.h).ok()?);
    // SAFETY: every structure is initialised by the library before it is
    // used, the pixels are `h` rows of `N * w` bytes, and the writer's memory
    // is freed once after it was copied.
    unsafe {
        let mut config = MaybeUninit::<sys::WebPConfig>::uninit();
        if !sys::WebPInitConfig(config.as_mut_ptr()) {
            return None;
        }
        let mut config = config.assume_init();
        config.quality = quality;
        config.method = method;
        config.alpha_quality = 100;
        let mut picture = MaybeUninit::<sys::WebPPicture>::uninit();
        if !sys::WebPPictureInit(picture.as_mut_ptr()) {
            return None;
        }
        let mut picture = picture.assume_init();
        let mut writer = MaybeUninit::<sys::WebPMemoryWriter>::uninit();
        sys::WebPMemoryWriterInit(writer.as_mut_ptr());
        let mut writer = writer.assume_init();
        (picture.width, picture.height) = (w, h);
        picture.writer = Some(sys::WebPMemoryWrite);
        picture.custom_ptr = (&raw mut writer).cast();
        let pixels = image.data.as_flattened();
        let is_written = w > 0
            && h > 0
            && import(&mut picture, pixels.as_ptr(), N as i32 * w) != 0
            && sys::WebPEncode(&config, &mut picture) != 0;
        let out = is_written.then(|| std::slice::from_raw_parts(writer.mem, writer.size).to_vec());
        sys::WebPPictureFree(&mut picture);
        sys::WebPMemoryWriterClear(&mut writer);
        out
    }
}
