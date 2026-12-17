//! Telling what the ground is from the photo's local colour (T-241).
//!
//! The site photo is the land's base colour only. Over it the land's multilayer
//! material lays a fine detail texture picked by what the photo shows there: lawn
//! where it is green, dry dirt where it is brown, scrub where it is olive, gravel where
//! it is grey. [`class_mask`] turns the land's colour image into the material's mask:
//! each channel is how much of one [`LandClass`]'s detail shows, the four sum to one,
//! so the mix is as bright as one detail alone and blends smoothly across a change.

use crate::texture::{Image, LibraryTexture, flatten, neutral};

/// Bytes per pixel.
const RGBA: usize = 4;
/// Largest byte value as a float.
const MAX_BYTE: f32 = 255.0;
/// How far a colour's chromaticity may be from a class's before the class stops
/// counting (the width of the Gaussian that weighs the classes).
const CHROMA_SIGMA: f32 = 0.06;
/// Brightness (0 to 1) below which the colour is too dark to trust (a shadow keeps
/// the chromaticity noise of a few bits); the classes fade to [`DARK_CLASS`] there.
const DARK_BELOW: f32 = 0.12;
/// The class dark pixels are given: the neutral middle of the four.
const DARK_CLASS: LandClass = LandClass::Scrub;
/// How many times smaller than the export's texture side the extra detail layers are
/// made: the details tile every few metres, so half the pixels still give a sharp tile.
const DETAIL_DIVISOR: u32 = 2;
/// The smallest side of a detail or mask, pixels: one compression block.
const MIN_SIDE: u32 = 4;
/// How many times smaller than the land's colour image the class mask is made: a class
/// changes over metres, not centimetres, and the mask is filtered smooth when drawn.
const MASK_DIVISOR: u32 = 4;
/// Pixels of blur applied to the mask's weights, one each way, so a hard colour edge
/// still blends over a few pixels.
const SMOOTH_RADIUS: usize = 1;

/// One kind of ground the photo can show, and so one detail layer of the land.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandClass {
    /// Green: lawn.
    Grass,
    /// Brown: dry, stony dirt.
    DryDirt,
    /// Olive and straw: withered scrub.
    Scrub,
    /// Grey and pale: gravel.
    Gravel,
}

impl LandClass {
    /// Every class, in the order of the mask's channels (red, green, blue, alpha) and of
    /// the material's four detail layers.
    pub const ALL: [Self; 4] = [Self::Grass, Self::DryDirt, Self::Scrub, Self::Gravel];

    /// The class's channel in the mask, 0 (red) to 3 (alpha).
    #[must_use]
    pub fn channel(self) -> usize {
        match self {
            Self::Grass => 0,
            Self::DryDirt => 1,
            Self::Scrub => 2,
            Self::Gravel => 3,
        }
    }

    /// The library texture the class's detail is made from.
    #[must_use]
    pub fn library_texture(self) -> LibraryTexture {
        match self {
            Self::Grass => LibraryTexture::Grass,
            Self::DryDirt => LibraryTexture::DryDirt,
            Self::Scrub => LibraryTexture::Scrub,
            Self::Gravel => LibraryTexture::Gravel,
        }
    }

    /// The file the class's detail is written to: the grass is the land's own detail
    /// texture (`grass.dds`), the rest are the extra layers a site photo brings.
    #[must_use]
    pub fn detail_file(self) -> &'static str {
        match self {
            Self::Grass => "grass.dds",
            Self::DryDirt => "land_dirt.dds",
            Self::Scrub => "land_scrub.dds",
            Self::Gravel => "land_gravel.dds",
        }
    }

    /// The class's detail image, `side` pixels square: its library texture with the slow
    /// blotches taken out (T-235) and its colour taken away, so over the photo it adds
    /// texture and leaves the photo's colour alone.
    #[must_use]
    pub fn detail(self, side: u32) -> Image {
        neutral(&flatten(&self.library_texture().square(side)))
    }

    /// The class's typical colour, as sRGB bytes: what the photo's pixels are compared to.
    fn prototype(self) -> [f32; 3] {
        match self {
            Self::Grass => [70.0, 110.0, 50.0],
            Self::DryDirt => [150.0, 115.0, 80.0],
            Self::Scrub => [125.0, 120.0, 80.0],
            Self::Gravel => [140.0, 138.0, 132.0],
        }
    }
}

/// The side of the extra detail layers for an export of `side` pixels: half of it, in
/// whole compression blocks, at least one.
#[must_use]
pub fn detail_side(side: u32) -> u32 {
    (side / DETAIL_DIVISOR)
        .next_multiple_of(MIN_SIDE)
        .max(MIN_SIDE)
}

/// The side of the class mask over a colour image of `colour_side` pixels: a quarter of
/// it, in whole compression blocks, at least one.
#[must_use]
pub fn mask_side(colour_side: u32) -> u32 {
    (colour_side / MASK_DIVISOR)
        .next_multiple_of(MIN_SIDE)
        .max(MIN_SIDE)
}

/// The colour's chromaticity: red minus green and green minus blue over the sum, which
/// does not change with brightness, so a shaded green is still green.
fn chroma(rgb: [f32; 3]) -> [f32; 2] {
    let sum = (rgb[0] + rgb[1] + rgb[2]).max(1.0);
    [(rgb[0] - rgb[1]) / sum, (rgb[1] - rgb[2]) / sum]
}

/// How much of each class the colour `rgb` (bytes) is, summing to one, in the order of
/// [`LandClass::ALL`]: a Gaussian of the chromaticity's distance to each class's, shared
/// out, with colours too dark to read going to [`DARK_CLASS`].
#[must_use]
pub fn class_weights(rgb: [f32; 3]) -> [f32; 4] {
    // Step 1: each class counts by how near its chromaticity is.
    let at = chroma(rgb);
    let mut weights = LandClass::ALL.map(|class| {
        let p = chroma(class.prototype());
        let d2 = (at[0] - p[0]).powi(2) + (at[1] - p[1]).powi(2);
        (-d2 / (2.0 * CHROMA_SIGMA * CHROMA_SIGMA)).exp()
    });
    // Step 2: a colour far from all four still has to go somewhere, so share out
    // what there is (the nearest wins by a wide margin then).
    let total: f32 = weights.iter().sum();
    if total > f32::MIN_POSITIVE {
        weights = weights.map(|w| w / total);
    } else {
        weights = nearest_only(at);
    }
    // Step 3: dark colours fade to the neutral class.
    let brightness = rgb.iter().copied().fold(0.0, f32::max) / MAX_BYTE;
    let trust = (brightness / DARK_BELOW).clamp(0.0, 1.0);
    let mut out = [0.0; 4];
    out[DARK_CLASS.channel()] = 1.0 - trust;
    for (o, w) in out.iter_mut().zip(weights) {
        *o += trust * w;
    }
    out
}

/// All the weight on the class whose chromaticity is nearest `at`, for a colour so far
/// from every class that the Gaussians all underflow.
fn nearest_only(at: [f32; 2]) -> [f32; 4] {
    let distance = |class: LandClass| {
        let p = chroma(class.prototype());
        (at[0] - p[0]).powi(2) + (at[1] - p[1]).powi(2)
    };
    let nearest = LandClass::ALL
        .into_iter()
        .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
        .expect("there are classes");
    let mut out = [0.0; 4];
    out[nearest.channel()] = 1.0;
    out
}

/// The land's mask: `colour` (the land's macro image) brought down to `side` pixels by
/// block averages, so noise in the photo does not speckle the classes, then each pixel's
/// [`class_weights`], smoothed over [`SMOOTH_RADIUS`] pixels, as red, green, blue and
/// alpha. `side` should divide the colour image's by a power of two; it is never above it.
///
/// # Panics
///
/// Never: the result has the size of the averaged image.
#[must_use]
pub fn class_mask(colour: &Image, side: u32) -> Image {
    // Step 1: average down by halves until the image is the mask's size.
    let mut small = colour.clone();
    while small.width() > side.max(1) && small.width() > 1 {
        small = small.half();
    }
    // Step 2: the weights of each pixel's colour.
    let (w, h) = (small.width() as usize, small.height() as usize);
    let weights: Vec<[f32; 4]> = small
        .rgba()
        .chunks_exact(RGBA)
        .map(|p| class_weights([f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]))
        .collect();
    // Step 3: smooth them, then pack as bytes (the weights sum to one, so the bytes
    // sum to about 255).
    let mut data = Vec::with_capacity(w * h * RGBA);
    for y in 0..h {
        for x in 0..w {
            let blended = smoothed(&weights, (w, h), (x, y));
            data.extend(blended.map(|v| (v * MAX_BYTE).round() as u8));
        }
    }
    Image::new(small.width(), small.height(), data).expect("same size as the averaged image")
}

/// The mean of the weights in the square of [`SMOOTH_RADIUS`] round (`x`, `y`), at the
/// edges using only the pixels that exist.
fn smoothed(weights: &[[f32; 4]], (w, h): (usize, usize), (x, y): (usize, usize)) -> [f32; 4] {
    let mut sum = [0.0; 4];
    let mut count = 0.0;
    for sy in y.saturating_sub(SMOOTH_RADIUS)..=(y + SMOOTH_RADIUS).min(h - 1) {
        for sx in x.saturating_sub(SMOOTH_RADIUS)..=(x + SMOOTH_RADIUS).min(w - 1) {
            for (total, v) in sum.iter_mut().zip(weights[sy * w + sx]) {
                *total += v;
            }
            count += 1.0;
        }
    }
    sum.map(|total| total / count)
}

#[cfg(test)]
mod tests;
