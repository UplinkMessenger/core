//! Pixels the face has cut out of a picture, made into JPEGs small enough to be sent: a profile picture at its three
//! sizes, a banner, a circle's face.
use super::within;
use crate::account::profile;
use crate::{calls, wire};
use image::imageops::{FilterType::Triangle, resize};
use image::{ImageBuffer, Rgb, RgbImage, Rgba};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};

/// The most each may be in bytes: lib/me/pictures.dart has them as letters of base64.
const SHARP: usize = 40_000 / 4 * 3;
const SMALL: usize = 14_000 / 4 * 3;
const FULL: usize = profile::MOST_LARGE / 4 * 3;
const SHARP_SIDE: u32 = 256;
const FULL_SIDE: u32 = 640;

wire! {
    pub struct ProfileLayout {
        pub most: u32,
        pub old_most: u32,
        pub sharp_most: u32,
        pub small_most: u32,
        pub full_most: u32,
        pub sharp_side: u32,
        pub full_side: u32,
        pub banner_widths: Vec<u32>,
        pub banner_shape: f64,
        pub banner_qualities: Vec<u8>,
        pub banner_most: u32,
    }
    pub struct MotionCropRequest {
        pub first: u8,
        pub width: u32,
        pub height: u32,
        pub across: f64,
        pub high: f64,
        pub shape: f64,
        pub most: u32,
        pub frames: u32,
    }
    pub struct MotionCrop { pub width:u32, pub height:u32, pub reuse:Option<String>, }
    /// A profile picture at its three sizes, each a square JPEG. Empty where none is small enough.
    pub struct ProfileSizes {
        pub sharp: Vec<u8>,
        pub small: Vec<u8>,
        pub full: Vec<u8>,
    }
}

wire! {
    pub struct PictureAttempt { pub width: u32, pub height: u32, }
    pub struct PictureEncoded { pub png: bool, pub jpeg: Option<Vec<u8>>, }
    pub struct PictureMotionLimits { pub bytes: u32, pub frames: u32, pub samples: u32, pub across: u32, }
}

/// A round logo with transparent corners still fits a JPEG if its whole
/// visible centre is opaque. Ignore the antialiased rim as in the renderer.
fn transparent(rgba: &[u8], width: u32, height: u32, round: bool) -> bool {
    let (cx, cy) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let radius = cx.min(cy) * 0.97;
    rgba.chunks_exact(4).enumerate().any(|(at, pixel)| {
        if pixel[3] >= 250 {
            return false;
        }
        if !round {
            return true;
        }
        let x = (at % width as usize) as f64 + 0.5 - cx;
        let y = (at / width as usize) as f64 + 0.5 - cy;
        x * x + y * y <= radius * radius
    })
}

calls! {
    now {
        pub fn profile_layout() -> ProfileLayout {
            ProfileLayout {
                most: profile::MOST_PICTURE as u32,
                old_most: profile::MOST_SMALL as u32,
                sharp_most: (SHARP / 3 * 4) as u32,
                small_most: (SMALL / 3 * 4) as u32,
                full_most: profile::MOST_LARGE as u32,
                sharp_side: SHARP_SIDE,
                full_side: FULL_SIDE,
                banner_widths: vec![480, 420, 360, 300, 240, 192],
                banner_shape: 3.0,
                banner_qualities: vec![80, 68, 56],
                banner_most: profile::MOST_BANNER as u32,
            }
        }

        pub fn picture_attempts(across: f64, shape: f64, widths: Vec<u32>) -> Vec<PictureAttempt> {
            let Some(first) = widths.first().copied().filter(|n| *n > 0) else {return vec![]};
            if !shape.is_finite() || shape <= 0.0 || !across.is_finite() || across < 1.0 {return vec![]}
            let own = (across.round() as u32).clamp(1, first);
            std::iter::once(own).chain(widths.into_iter().filter(|&width|width > 0 && width < own))
                .map(|width|PictureAttempt {width, height:((f64::from(width)/shape).round() as u32).clamp(1,width)}).collect()
        }
        pub fn picture_motion_limits() -> PictureMotionLimits {
            PictureMotionLimits {bytes:32 * 1024 * 1024,frames:600,samples:100_000_000,across:1200}
        }
        /// Preserve the original frames when there is no crop. Otherwise cap the
        /// pixel count before allocating the first frame of the new animation.
        pub fn picture_motion_crop(request: MotionCropRequest) -> Option<MotionCrop> {
            let MotionCropRequest { first, width, height, across, high, shape, most, frames } = request;
            let limits = picture_motion_limits();
            if !high.is_finite() || high < 1.0 || frames == 0 || frames > limits.frames {return None}
            let kind = match first {0x89=>Some("apng"),0x47=>Some("gif"),0x52=>Some("webp"),_=>None};
            if width <= most && f64::from(width) - across < 0.001 && f64::from(height) - high < 0.001
                && let Some(kind) = kind {
                return Some(MotionCrop {width,height,reuse:Some(kind.into())});
            }
            let attempt = picture_attempts(across, shape, vec![most.clamp(1, limits.across)]).pop()?;
            let pixels = attempt.width.checked_mul(attempt.height)?.checked_mul(frames)?;
            (pixels <= limits.samples).then_some(MotionCrop {width:attempt.width,height:attempt.height,reuse:None})
        }
    }
    aside {
        /// Probe alpha and encode JPEG in a single transfer of the pixel buffer.
        /// The platform encodes PNG itself if the visible region is transparent.
        pub fn picture_encoding(rgba: &[u8], width:u32, height:u32, round:bool, qualities:&[u8], most:Option<u32>) -> Option<PictureEncoded> {
            if width == 0 || height == 0 || (width as usize).checked_mul(height as usize)?.checked_mul(4)? != rgba.len() {return None}
            if transparent(rgba,width,height,round) {return Some(PictureEncoded {png:true,jpeg:None})}
            let jpeg = match most {
                Some(n) => jpeg_within(rgba,width,height,qualities,n/4*3),
                None => jpeg_whole(rgba,width,height,*qualities.first()?),
            }?;
            Some(PictureEncoded {png:false,jpeg:Some(jpeg)})
        }
        /// A profile picture of a square of pixels (RGBA), `side` each way. None where not even the sharp one fits.
        pub fn profile_sizes(rgba: &[u8], side: u32) -> Option<ProfileSizes> {
            // On white before it is made smaller: the colour of clear pixels is no part of the picture, and must not
            // run into its edges.
            let square = on_white(rgba, side, side);
            Some(ProfileSizes {
                sharp: fitted(&square, &[SHARP_SIDE, 224, 192, 160, 128], &[84, 74, 64], SHARP)?,
                small: fitted(&square, &[128, 112, 96, 80, 64], &[72, 60], SMALL).unwrap_or_default(),
                full: fitted(&square, &[FULL_SIDE, 512, 384], &[90, 82], FULL).unwrap_or_default(),
            })
        }

        /// Pixels (RGBA) as a JPEG of the first of `qualities` that takes no more than `most` bytes. None where none
        /// does.
        pub fn jpeg_within(rgba: &[u8], width: u32, height: u32, qualities: &[u8], most: u32) -> Option<Vec<u8>> {
            let picture = on_white(rgba, width, height);
            steps(qualities).find_map(|quality| jpeg(&picture, quality, SamplingFactor::R_4_2_0, most as usize))
        }

        /// Pixels (RGBA) as a JPEG with every pixel's colour kept.
        pub fn jpeg_whole(rgba: &[u8], width: u32, height: u32, quality: u8) -> Option<Vec<u8>> {
            jpeg(&on_white(rgba, width, height), quality, SamplingFactor::R_4_4_4, usize::MAX)
        }
    }
}

/// A JPEG has no clear pixels: a picture is put on a white page.
fn on_white(rgba: &[u8], width: u32, height: u32) -> RgbImage {
    let picture: ImageBuffer<Rgba<u8>, _> = ImageBuffer::from_raw(width, height, rgba).expect("four bytes a pixel");
    RgbImage::from_fn(width, height, |x, y| {
        let Rgba([r, g, b, a]) = *picture.get_pixel(x, y);
        let alpha = u16::from(a);
        Rgb([r, g, b].map(|c| ((u16::from(c) * alpha + 127) / 255 + (255 - alpha)) as u8))
    })
}

fn jpeg(picture: &RgbImage, quality: u8, sampling: SamplingFactor, most: usize) -> Option<Vec<u8>> {
    let (width, height) = (picture.width().try_into().ok()?, picture.height().try_into().ok()?);
    within(most, |to| {
        let mut encoder = Encoder::new(to, quality);
        encoder.set_sampling_factor(sampling);
        encoder.encode(picture, width, height, ColorType::Rgb)
    })
}

/// These JPEGs come out 1 to 3% larger than those of the encoder the limits were first set with. A little under each
/// quality is tried too, so that this never costs a whole step of quality or size. (Not the encoder's optimized
/// tables: with those it writes a scan for each colour, which the decoder in apps already out there misreads.)
fn steps(qualities: &[u8]) -> impl Iterator<Item = u8> {
    qualities.iter().enumerate().flat_map(move |(i, &quality)| {
        let next = qualities.get(i + 1).copied().unwrap_or(0);
        let under = quality.checked_sub(3).filter(|&under| under > next);
        [Some(quality), under].into_iter().flatten()
    })
}

/// The first of `sizes`, none of them more than the square is, that fits at one of `qualities`.
fn fitted(square: &RgbImage, sizes: &[u32], qualities: &[u8], most: usize) -> Option<Vec<u8>> {
    sizes.iter().filter(|&&side| side <= square.width()).find_map(|&side| {
        let smaller = (side < square.width()).then(|| resize(square, side, side, Triangle));
        let picture = smaller.as_ref().unwrap_or(square);
        steps(qualities).find_map(|quality| jpeg(picture, quality, SamplingFactor::R_4_2_0, most))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture no encoder can do much with.
    fn busy(width: u32, height: u32) -> Vec<u8> {
        (0..width * height).flat_map(|i| [(i * 71) as u8, (i * 39 / 7) as u8, (i / 5) as u8, 255]).collect()
    }

    #[test]
    fn a_logo_is_never_made_larger_and_clear_corners_do_not_cost_a_round_face_its_jpeg() {
        let sizes = picture_attempts(113.4, 3.0, vec![256, 128, 96, 64]);
        assert_eq!(sizes.iter().map(|s| (s.width, s.height)).collect::<Vec<_>>(), [(113, 38), (96, 32), (64, 21)]);
        let mut rgba = busy(10, 10);
        rgba[3] = 0;
        assert!(transparent(&rgba, 10, 10, false));
        assert!(!transparent(&rgba, 10, 10, true));
        rgba[55 * 4 + 3] = 249;
        assert!(transparent(&rgba, 10, 10, true));
        assert!(picture_encoding(&rgba, 10, 10, true, &[80], Some(1024)).unwrap().png);
    }

    #[test]
    fn preserve_the_animation_only_without_a_crop() {
        let image = MotionCropRequest { first: 0x89, width: 120, height: 40, across: 120.0, high: 40.0, shape: 3.0, most: 120, frames: 2 };
        let half = MotionCropRequest { across: 60.0, high: 20.0, ..image };
        let whole = picture_motion_crop(image).unwrap();
        assert_eq!(whole.reuse.as_deref(), Some("apng"));
        let crop = picture_motion_crop(half).unwrap();
        assert_eq!((crop.width, crop.height, crop.reuse), (60, 20, None));
        let large = MotionCropRequest { first: 0x47, width: 1280, height: 1280, across: 1200.0, high: 1200.0, shape: 1.0, most: 1200, frames: 100 };
        assert!(picture_motion_crop(large).is_none());
    }

    #[test]
    fn what_can_be_seen_through_is_put_on_white() {
        let one = |rgba: [u8; 4]| on_white(&rgba, 1, 1).get_pixel(0, 0).0;
        assert_eq!(one([255, 0, 0, 128]), [255, 127, 127]);
        assert_eq!(one([0; 4]), [255; 3]);
        assert_eq!(one([1, 2, 3, 255]), [1, 2, 3]);
    }

    #[test]
    fn one_that_is_too_large_gives_way_to_the_next_and_none_is_cut_short() {
        let rgba = busy(128, 64);
        let low = jpeg_within(&rgba, 128, 64, &[45], 1 << 20).unwrap();
        let most = low.len() as u32;
        assert_eq!(jpeg_within(&rgba, 128, 64, &[96], most), None);
        assert_eq!(jpeg_within(&rgba, 128, 64, &[96, 45], most), Some(low));
        assert!(jpeg_whole(&rgba, 128, 64, 45).unwrap().len() > most as usize);
    }

    #[test]
    fn a_little_under_each_quality_is_tried_before_the_next() {
        assert_eq!(steps(&[84, 74, 72, 2]).collect::<Vec<_>>(), [84, 81, 74, 72, 69, 2]);
        let rgba = busy(160, 64);
        let at = |quality, most| jpeg_within(&rgba, 160, 64, &[quality, 64], most).unwrap().len() as u32;
        let (asked, under) = (at(84, 1 << 15), at(81, 1 << 15));
        // As much too large as this encoder's files are: not down to 64.
        assert!(under < asked * 97 / 100);
        assert_eq!(at(84, asked * 97 / 100), under);
    }

    #[test]
    fn never_made_larger_and_smaller_where_it_has_to_be() {
        let square = on_white(&busy(256, 256), 256, 256);
        assert_eq!(fitted(&square, &[384], &[90], FULL), None);
        let small = fitted(&square, &[128], &[84], SHARP).unwrap();
        let fits = fitted(&square, &[256, 128], &[84], small.len()).unwrap();
        assert_eq!(image::load_from_memory(&fits).unwrap().width(), 128);
        assert_eq!(fitted(&square, &[128], &[84], 1), None);
        let all = profile_sizes(&busy(300, 300), 300).unwrap();
        assert!(all.sharp.len() <= SHARP && all.small.len() <= SMALL && all.full.is_empty());
        let sides = [all.sharp, all.small].map(|jpeg| image::load_from_memory(&jpeg).unwrap().width());
        assert_eq!(sides, [256, 128]);
    }
}
