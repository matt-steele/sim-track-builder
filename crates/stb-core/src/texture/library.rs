//! The bundled CC0 texture library (T-200): photographic asphalt, grass, gravel, sand,
//! dry dirt and scrub (T-216) that the export uses as its detail textures in place of the procedural noise.
//!
//! The files live in `assets/textures/` with a `manifest.json` that records each one's
//! source and licence; the tests refuse a file without a CC0 record.

use super::image::{Image, MAX_SIDE};
use super::png::decode_png;

/// One texture of the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryTexture {
    /// Worn asphalt, for the road.
    Asphalt,
    /// Short grass, for the land and grass areas.
    Grass,
    /// Gravel, for the traps.
    Gravel,
    /// Sand, for sand areas.
    Sand,
    /// Dry, stony dirt, for an arid track's land (T-216).
    DryDirt,
    /// Withered, sparse grass, for a scrubland track's land (T-216).
    Scrub,
}

/// The mean colour the grass is tinted to: the scan is a dry, brown path, and a track's
/// land should read as a living lawn (the old procedural grass had this colour).
const GRASS_TARGET_MEAN: [f32; 3] = [60.0, 100.0, 40.0];
/// The licence every library file must be recorded under.
pub const REQUIRED_LICENCE: &str = "CC0-1.0";
/// The licence records of the library's files.
pub const MANIFEST_JSON: &str = include_str!("../../assets/textures/manifest.json");

impl LibraryTexture {
    /// Every texture of the library.
    pub const ALL: [Self; 6] = [
        Self::Asphalt,
        Self::Grass,
        Self::Gravel,
        Self::Sand,
        Self::DryDirt,
        Self::Scrub,
    ];

    /// The file's name in `assets/textures/`, which the manifest also uses.
    #[must_use]
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Asphalt => "asphalt.png",
            Self::Grass => "grass.png",
            Self::Gravel => "gravel.png",
            Self::Sand => "sand.png",
            Self::DryDirt => "dry_dirt.png",
            Self::Scrub => "scrub.png",
        }
    }

    /// The file's bytes, built into the program.
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Asphalt => include_bytes!("../../assets/textures/asphalt.png"),
            Self::Grass => include_bytes!("../../assets/textures/grass.png"),
            Self::Gravel => include_bytes!("../../assets/textures/gravel.png"),
            Self::Sand => include_bytes!("../../assets/textures/sand.png"),
            Self::DryDirt => include_bytes!("../../assets/textures/dry_dirt.png"),
            Self::Scrub => include_bytes!("../../assets/textures/scrub.png"),
        }
    }

    /// The colour the texture's average is moved to, when the scan's own is wrong for
    /// its use; `None` keeps the scan's colour.
    fn target_mean(self) -> Option<[f32; 3]> {
        match self {
            Self::Grass => Some(GRASS_TARGET_MEAN),
            _ => None,
        }
    }

    /// The texture at its full size, tinted if it has a target colour.
    ///
    /// # Panics
    ///
    /// Never for the shipped files: a test decodes each one.
    #[must_use]
    pub fn full(self) -> Image {
        let image = decode_png(self.bytes()).expect("library textures are valid PNG");
        match self.target_mean() {
            Some(target) => tint_to(&image, target),
            None => image,
        }
    }

    /// The texture as a square of `side` pixels (clamped to 1 to [`MAX_SIDE`]), each
    /// pixel the average of the source pixels it covers. The library tiles, and
    /// averaging whole blocks keeps it tiling at any side.
    #[must_use]
    pub fn square(self, side: u32) -> Image {
        resize_square(&self.full(), side.clamp(1, MAX_SIDE))
    }
}

/// `image` with each colour channel scaled so its average is `target`; the scan's
/// variation (blades, soil, light and dark) stays, only the overall colour moves.
pub(super) fn tint_to(image: &Image, target: [f32; 3]) -> Image {
    // Step 1: the average of each colour channel.
    let pixels = (image.rgba().len() / 4) as f64;
    let mut sums = [0f64; 3];
    for pixel in image.rgba().chunks_exact(4) {
        for (sum, byte) in sums.iter_mut().zip(pixel) {
            *sum += f64::from(*byte);
        }
    }
    // Step 2: one gain per channel, then scale every pixel (alpha untouched).
    let gains: Vec<f32> = (0..3)
        .map(|c| target[c] / ((sums[c] / pixels) as f32).max(1.0))
        .collect();
    let mut rgba = image.rgba().to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        for (byte, gain) in pixel.iter_mut().zip(&gains) {
            *byte = (f32::from(*byte) * gain).round().min(255.0) as u8;
        }
    }
    Image::new(image.width(), image.height(), rgba).expect("same size as the source")
}

/// `image` as a square of `side` pixels: block averages when smaller, repeated
/// pixels when larger.
fn resize_square(image: &Image, side: u32) -> Image {
    // Step 1: each output pixel covers a block of the source, at least one pixel.
    let (sw, sh) = (u64::from(image.width()), u64::from(image.height()));
    let span = |i: u32, source: u64| {
        let start = u64::from(i) * source / u64::from(side);
        let end = (u64::from(i + 1) * source / u64::from(side)).max(start + 1);
        (start, end.min(source))
    };
    let mut rgba = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        let (y0, y1) = span(y, sh);
        for x in 0..side {
            // Step 2: average the block, channel by channel.
            let (x0, x1) = span(x, sw);
            let mut sums = [0u64; 4];
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let at = ((sy * sw + sx) * 4) as usize;
                    for (sum, byte) in sums.iter_mut().zip(&image.rgba()[at..at + 4]) {
                        *sum += u64::from(*byte);
                    }
                }
            }
            let count = (y1 - y0) * (x1 - x0);
            rgba.extend(sums.map(|s| ((s + count / 2) / count) as u8));
        }
    }
    Image::new(side, side, rgba).expect("side is clamped to a valid size")
}

#[cfg(test)]
mod tests;
