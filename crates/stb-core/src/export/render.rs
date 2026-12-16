//! Drawing the track from above, for `map.png`, `outline.png` and `preview.png`.

use crate::math::Vec3;
use crate::texture::Image;
use crate::track::Centreline;

/// Smallest extent used when fitting, so a degenerate track cannot divide by zero, metres.
const MIN_EXTENT_M: f64 = 1e-9;
/// The smallest line width drawn, pixels, so thin tracks stay visible.
const MIN_LINE_PX: f64 = 3.0;
/// Pixels between samples when stamping along a segment.
const STAMP_STEP_PX: f64 = 0.5;

/// The ground rectangle a track covers, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    /// Smallest X.
    pub min_x: f64,
    /// Largest X.
    pub max_x: f64,
    /// Smallest Z.
    pub min_z: f64,
    /// Largest Z.
    pub max_z: f64,
}

impl Bounds {
    /// The box around both road edges of every sample.
    #[must_use]
    pub fn of(line: &Centreline) -> Self {
        // Grow the box to take in each edge point.
        let mut b = Self {
            min_x: f64::MAX,
            max_x: f64::MIN,
            min_z: f64::MAX,
            max_z: f64::MIN,
        };
        for frame in line.frames() {
            for p in [
                frame.point_at(frame.half_width_left),
                frame.point_at(-frame.half_width_right),
            ] {
                b.min_x = b.min_x.min(p.x);
                b.max_x = b.max_x.max(p.x);
                b.min_z = b.min_z.min(p.z);
                b.max_z = b.max_z.max(p.z);
            }
        }
        b
    }

    /// Extent along X, metres.
    #[must_use]
    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    /// Extent along Z, metres.
    #[must_use]
    pub fn depth(&self) -> f64 {
        self.max_z - self.min_z
    }
}

/// How world X and Z map to pixels: `px = origin + world * px_per_m`. Z grows
/// downwards, which makes a lap with a positive (x, z) area appear clockwise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapView {
    /// Pixels per metre.
    pub px_per_m: f64,
    /// Pixel column of world X = 0.
    pub origin_x: f64,
    /// Pixel row of world Z = 0.
    pub origin_z: f64,
    /// Image width, pixels.
    pub width_px: u32,
    /// Image height, pixels.
    pub height_px: u32,
}

impl MapView {
    /// A view of `bounds` at `px_per_m`, with `margin_px` all round.
    fn with_scale(bounds: &Bounds, px_per_m: f64, margin_px: f64) -> Self {
        // Size the image to the scaled box plus margins, and place the origin inside it.
        let size = |extent: f64| (extent * px_per_m + 2.0 * margin_px).ceil().max(1.0) as u32;
        Self {
            px_per_m,
            origin_x: margin_px - bounds.min_x * px_per_m,
            origin_z: margin_px - bounds.min_z * px_per_m,
            width_px: size(bounds.width()),
            height_px: size(bounds.depth()),
        }
    }

    /// One pixel per metre, shrunk if the longer side would pass `max_side_px`.
    #[must_use]
    pub fn at_scale(bounds: &Bounds, margin_px: f64, max_side_px: f64) -> Self {
        // Scale down only when the track would not fit.
        // The margins keep their size, so only the track's own extent gets the room that is left.
        let longest = bounds.width().max(bounds.depth()).max(1.0);
        let room = (max_side_px - 2.0 * margin_px).max(1.0);
        Self::with_scale(bounds, (room / longest).min(1.0), margin_px)
    }

    /// A view that fits `bounds` inside a `width` by `height` image, centred, with a margin.
    #[must_use]
    pub fn fit(bounds: &Bounds, width: u32, height: u32, margin_px: f64) -> Self {
        // The scale is limited by whichever side is tighter.
        let room_x = (f64::from(width) - 2.0 * margin_px).max(1.0);
        let room_z = (f64::from(height) - 2.0 * margin_px).max(1.0);
        let px_per_m = (room_x / bounds.width().max(MIN_EXTENT_M))
            .min(room_z / bounds.depth().max(MIN_EXTENT_M));
        let mut view = Self::with_scale(bounds, px_per_m, margin_px);
        // Centre the track in the image and use the exact requested size.
        view.origin_x += (f64::from(width) - f64::from(view.width_px)) / 2.0;
        view.origin_z += (f64::from(height) - f64::from(view.height_px)) / 2.0;
        view.width_px = width;
        view.height_px = height;
        view
    }

    /// Pixel position `(column, row)` of a world point.
    #[must_use]
    pub fn project(&self, p: Vec3) -> (f64, f64) {
        (
            self.origin_x + p.x * self.px_per_m,
            self.origin_z + p.z * self.px_per_m,
        )
    }
}

/// Fills a disc of radius `r` pixels at `(cx, cy)` with `colour`, clipped to the image.
fn stamp(rgba: &mut [u8], view: &MapView, (cx, cy): (f64, f64), r: f64, colour: [u8; 4]) {
    let (w, h) = (i64::from(view.width_px), i64::from(view.height_px));
    let (x0, x1) = (
        (cx - r).floor().max(0.0) as i64,
        ((cx + r).ceil() as i64).min(w - 1),
    );
    let (y0, y1) = (
        (cy - r).floor().max(0.0) as i64,
        ((cy + r).ceil() as i64).min(h - 1),
    );
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
            if dx * dx + dy * dy <= r * r {
                let at = ((y * w + x) * 4) as usize;
                rgba[at..at + 4].copy_from_slice(&colour);
            }
        }
    }
}

/// Draws the closed centreline as a thick line of the road's width, on `background`.
///
/// # Panics
/// Never for a valid view; the image is sized from the view.
#[must_use]
pub fn draw_track(
    line: &Centreline,
    view: &MapView,
    background: [u8; 4],
    colour: [u8; 4],
) -> Image {
    // Start from a flat background.
    let pixels = (view.width_px * view.height_px) as usize;
    let mut rgba: Vec<u8> = background
        .iter()
        .copied()
        .cycle()
        .take(pixels * 4)
        .collect();
    // Stamp discs along each segment, the last wrapping back to the first on a loop.
    let radius = (line.mean_width() * view.px_per_m / 2.0).max(MIN_LINE_PX / 2.0);
    for i in 0..line.steps() {
        let (a, b) = (
            view.project(line.wrapped(i).position),
            view.project(line.wrapped(i + 1).position),
        );
        let steps = ((b.0 - a.0).hypot(b.1 - a.1) / STAMP_STEP_PX)
            .ceil()
            .max(1.0) as u32;
        for s in 0..=steps {
            let t = f64::from(s) / f64::from(steps);
            stamp(
                &mut rgba,
                view,
                (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t),
                radius,
                colour,
            );
        }
    }
    Image::new(view.width_px, view.height_px, rgba).expect("view sizes the image exactly")
}

#[cfg(test)]
mod tests;
