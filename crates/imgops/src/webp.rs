//! WebP files as Pillow writes them, with the same library.

use std::mem::MaybeUninit;

use libwebp_sys as sys;

use crate::Rgb;

/// `Image.save(…, "WEBP")` with Pillow's defaults: lossy, quality 80,
/// method 4. `None` for an image that is empty or too large for the format.
pub fn encode_webp(image: &Rgb) -> Option<Vec<u8>> {
    let (w, h) = (i32::try_from(image.w).ok()?, i32::try_from(image.h).ok()?);
    // SAFETY: every structure is initialised by the library before it is
    // used, the pixels are `h` rows of `3 * w` bytes, and the writer's memory
    // is freed once after it was copied.
    unsafe {
        let mut config = MaybeUninit::<sys::WebPConfig>::uninit();
        if !sys::WebPInitConfig(config.as_mut_ptr()) {
            return None;
        }
        let mut config = config.assume_init();
        config.quality = 80.0;
        config.method = 4;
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
            && sys::WebPPictureImportRGB(&mut picture, pixels.as_ptr(), 3 * w) != 0
            && sys::WebPEncode(&config, &mut picture) != 0;
        let out = is_written.then(|| std::slice::from_raw_parts(writer.mem, writer.size).to_vec());
        sys::WebPPictureFree(&mut picture);
        sys::WebPMemoryWriterClear(&mut writer);
        out
    }
}
