use std::mem::MaybeUninit;
use std::ptr;

use imgops::Image;
use libwebp_sys as sys;

use crate::{Picture, Pixels, Result, broken};

/// Like Pillow through the animation decoder, for still pictures too.
pub fn open(data: &[u8]) -> Result<Picture> {
    let source = sys::WebPData { bytes: data.as_ptr(), size: data.len() };
    // SAFETY: `data` outlives the decoder, which is freed once, after the last
    // use of the frame it owns. The frame has `h` rows of `4 * w` bytes.
    unsafe {
        let mut features = MaybeUninit::<sys::WebPBitstreamFeatures>::uninit();
        if sys::WebPGetFeatures(data.as_ptr(), data.len(), features.as_mut_ptr()) != sys::VP8StatusCode::VP8_STATUS_OK {
            return broken("could not create decoder object");
        }
        let features = features.assume_init();
        crate::check_size(features.width.max(0) as usize, features.height.max(0) as usize)?;
        let has_alpha = features.has_alpha != 0;
        let mut options = MaybeUninit::<sys::WebPAnimDecoderOptions>::uninit();
        if sys::WebPAnimDecoderOptionsInit(options.as_mut_ptr()) == 0 {
            return broken("could not create decoder object");
        }
        let decoder = sys::WebPAnimDecoderNew(&source, options.as_ptr());
        if decoder.is_null() {
            return broken("could not create decoder object");
        }
        let mut info = sys::WebPAnimInfo::default();
        let mut frame = ptr::null_mut();
        let mut time = 0;
        let is_read = sys::WebPAnimDecoderGetInfo(decoder, &mut info) != 0
            && sys::WebPAnimDecoderGetNext(decoder, &mut frame, &mut time) != 0;
        let (w, h) = (info.canvas_width as usize, info.canvas_height as usize);
        let pixels: Option<Vec<[u8; 4]>> =
            is_read.then(|| std::slice::from_raw_parts(frame, w * h * 4).as_chunks::<4>().0.to_vec());
        sys::WebPAnimDecoderDelete(decoder);
        let Some(pixels) = pixels else { return broken("failed to decode next frame in WebP file") };
        let image = Image::from_vec(w, h, pixels);
        let pixels =
            if has_alpha { Pixels::Rgba(image) } else { Pixels::Rgb(crate::map(&image, |[r, g, b, _]| [r, g, b])) };
        Ok(Picture { pixels, frames: info.frame_count as usize })
    }
}
