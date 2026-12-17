//! The site photo as the land's colour (T-218): the background photo the user traced
//! the track over, laid on the ground where it lies on the map.
//!
//! The land's macro image covers a square of the ground (a [`PlanFrame`]); the
//! multilayer material multiplies the ground detail by it. [`SitePhoto::macro_image`]
//! fills that square from the photo: each pixel looks up the photo at the same place on
//! the ground, so the photo lands exactly where the map shows it, turned and scaled as
//! placed. Ground the photo does not cover takes the photo's average colour, reached
//! by a fade inside its edge so there is no seam.
//!
//! Plan coordinates are `x` east and `y` north; the world's are `x` east and `z`
//! south, so a world point (`x`, `z`) is the plan point (`x`, `-z`).

use std::sync::Arc;

mod classes;
mod clear;

pub use classes::{LandClass, class_mask, class_weights, detail_side, mask_side};
pub use clear::{EDGE_MARGIN_M, fill_covered, road_footprint};

use crate::mesh::PlanFrame;
use crate::photo::Placement;
use crate::texture::Image;
use crate::track::Frame;

/// Metres inside the photo's edge over which it fades to its average colour.
pub const EDGE_FADE_M: f64 = 40.0;
/// Most pixels read to find the photo's average colour: a regular sample is enough.
const MEAN_SAMPLES: usize = 1 << 16;
/// How many times the export's texture side the land's photo macro is made at.
pub const MACRO_SCALE: u32 = 2;
/// Largest side of the land's macro image, pixels: 2 m of ground a pixel over the
/// land's square, about what a 2,048 px photo can give.
pub const MAX_MACRO_SIDE: u32 = 2048;
/// Pixels of a compression block's side; the macro is a whole number of them.
const BLOCK: u32 = 4;
/// Bytes per pixel.
const RGBA: usize = 4;
/// Alpha of every macro pixel.
const OPAQUE: u8 = u8::MAX;

/// The land's macro image side for an export of `side` pixels: [`MACRO_SCALE`] times it,
/// at most [`MAX_MACRO_SIDE`], in whole compression blocks.
#[must_use]
pub fn macro_side(side: u32) -> u32 {
    side.saturating_mul(MACRO_SCALE)
        .min(MAX_MACRO_SIDE)
        .next_multiple_of(BLOCK)
}

/// A decoded photo and where it lies on the ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SitePhoto {
    /// The photo's pixels, shared with the track's copy of the image.
    image: Arc<Image>,
    /// Where it lies, held exactly.
    placement: PlacementBits,
}

/// A [`Placement`]'s geometry as float bits, so [`SitePhoto`] can be compared exactly
/// and held in the export settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PlacementBits {
    /// Centre x.
    centre_x: u64,
    /// Centre y.
    centre_y: u64,
    /// Turn, radians.
    rotation: u64,
    /// Width, metres.
    width: u64,
    /// Height, metres.
    height: u64,
}

/// Where a ground point falls on the photo.
struct OnPhoto {
    /// Pixel column, fractional, from the photo's left edge.
    column: f64,
    /// Pixel row, fractional, from the photo's top edge.
    row: f64,
    /// Metres between the point and the photo's nearest edge; negative outside it.
    inside_m: f64,
}

impl SitePhoto {
    /// The photo `image` as `placement` puts it on the ground.
    #[must_use]
    pub fn new(image: Arc<Image>, placement: &Placement) -> Self {
        Self {
            image,
            placement: PlacementBits {
                centre_x: placement.centre_x.to_bits(),
                centre_y: placement.centre_y.to_bits(),
                rotation: placement.rotation_rad.to_bits(),
                width: placement.width_m.to_bits(),
                height: placement.height_m().to_bits(),
            },
        }
    }

    /// The photo's average colour, from a regular sample of its pixels.
    #[must_use]
    pub fn mean_colour(&self) -> [f32; 3] {
        // Step 1: every n-th pixel, so the sample is about MEAN_SAMPLES whatever the size.
        let pixels = self.image.rgba().len() / RGBA;
        let step = (pixels / MEAN_SAMPLES).max(1);
        let (mut sum, mut count) = ([0.0_f64; 3], 0.0_f64);
        for p in self.image.rgba().chunks_exact(RGBA).step_by(step) {
            for (total, &value) in sum.iter_mut().zip(p) {
                *total += f64::from(value);
            }
            count += 1.0;
        }
        // Step 2: the mean of each channel.
        sum.map(|total| (total / count) as f32)
    }

    /// Where the ground point at plan (`x`, `y`) falls on the photo.
    fn locate(&self, x: f64, y: f64) -> OnPhoto {
        // Step 1: the point relative to the photo's centre, turned back by its rotation.
        let p = &self.placement;
        let (cx, cy) = (f64::from_bits(p.centre_x), f64::from_bits(p.centre_y));
        let (width, height) = (f64::from_bits(p.width), f64::from_bits(p.height));
        let (sin, cos) = f64::from_bits(p.rotation).sin_cos();
        let (dx, dy) = (x - cx, y - cy);
        let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
        // Step 2: pixel position (the photo's top edge is north) and the edge distance.
        OnPhoto {
            column: (lx / width + 0.5) * f64::from(self.image.width()),
            row: (0.5 - ly / height) * f64::from(self.image.height()),
            inside_m: (width / 2.0 - lx.abs()).min(height / 2.0 - ly.abs()),
        }
    }

    /// The photo's colour at fractional pixel (`column`, `row`), blended bilinearly
    /// from the four pixels round it (positions outside the photo repeat its edge).
    fn sample(&self, column: f64, row: f64) -> [f32; 3] {
        // Step 1: the four pixels round the point, clamped to the image.
        let (w, h) = (self.image.width() as usize, self.image.height() as usize);
        let (fx, fy) = (column - 0.5, row - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = ((fx - x0) as f32, (fy - y0) as f32);
        let clamp = |v: f64, n: usize| (v.max(0.0) as usize).min(n - 1);
        let (xa, xb) = (clamp(x0, w), clamp(x0 + 1.0, w));
        let (ya, yb) = (clamp(y0, h), clamp(y0 + 1.0, h));
        // Step 2: blend along x on both rows, then between the rows.
        let at =
            |x: usize, y: usize, c: usize| f32::from(self.image.rgba()[(y * w + x) * RGBA + c]);
        let mix = |c: usize| {
            let top = at(xa, ya, c) * (1.0 - tx) + at(xb, ya, c) * tx;
            let bottom = at(xa, yb, c) * (1.0 - tx) + at(xb, yb, c) * tx;
            top * (1.0 - ty) + bottom * ty
        };
        [mix(0), mix(1), mix(2)]
    }

    /// The land's macro image: `side` pixels square over `frame`, each pixel the photo
    /// at that place on the ground, fading to the photo's average colour at its edge.
    /// The ground under our `road` (its width and [`EDGE_MARGIN_M`] either side) takes the
    /// colour of the ground beside it, so the photo's own road does not show (T-219).
    ///
    /// # Panics
    ///
    /// If `side` is zero or over [`crate::texture::MAX_SIDE`].
    #[must_use]
    pub fn macro_image(&self, frame: &PlanFrame, side: u32, road: &[Frame]) -> Image {
        // Step 1: the colour the photo fades to, and the ground one pixel covers.
        let mean = self.mean_colour();
        let per_pixel = frame.size_m / f64::from(side);
        let mut data = Vec::with_capacity((side as usize).pow(2) * RGBA);
        // Step 2: each pixel's centre is a ground point; z is minus plan y.
        for row in 0..side {
            let z = frame.min_z + (f64::from(row) + 0.5) * per_pixel;
            for column in 0..side {
                let x = frame.min_x + (f64::from(column) + 0.5) * per_pixel;
                let at = self.locate(x, -z);
                // Step 3: the photo's colour, faded out towards its edge.
                let keep = (at.inside_m / EDGE_FADE_M).clamp(0.0, 1.0) as f32;
                let colour = if keep > 0.0 {
                    self.sample(at.column, at.row)
                } else {
                    mean
                };
                for (c, mean_c) in colour.iter().zip(mean) {
                    data.push((mean_c + (c - mean_c) * keep).round().clamp(0.0, 255.0) as u8);
                }
                data.push(OPAQUE);
            }
        }
        // Step 4: the photo's own road is painted over with the ground beside it.
        fill_covered(&mut data, side, &road_footprint(road, frame, side));
        Image::new(side, side, data).expect("a square of a valid side")
    }
}

#[cfg(test)]
mod tests;
