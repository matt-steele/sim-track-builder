//! The background photo you trace a real track over (TRK-13, T-015), ported from the
//! web app's `ui/background-frame` and `storage/format` so files move freely between
//! the two apps.
//!
//! A [`Placement`] says where the photo lies on the ground: its centre, turn, width
//! and shape, plus how it is drawn (opacity, locked, hidden). The image itself is an
//! [`ImageAsset`], kept apart so placement edits never copy the pixels.
//!
//! Coordinates are the layout's plan: metres with `x` east and `y` north, and turns
//! counter-clockwise, exactly as the web app saves them. The photo is placed in the
//! world, not on the track, so editing or turning the track leaves it where it is.
//!
//! Every function here is pure: it returns a new placement or value and never
//! changes its input, so the editor can check an edit before keeping it.

mod asset;
mod decode;
mod error;

pub use asset::{
    ACCEPTED_MEDIA_TYPES, ASSET_ID_PREFIX, ImageAsset, JPEG_QUALITY, MAX_IMAGE_BYTES, MAX_IMAGE_PX,
    asset_id_of,
};
pub use decode::decode_image;
pub use error::PhotoError;

use serde::{Deserialize, Serialize};

use crate::layout::PlanPoint;

/// What the user confirms before a photo is added (T-210, Matt's wording, to be shown
/// as it is): only the authoring tool is licensed, so the photo's rights are the user's.
pub const RIGHTS_NOTICE: &str = "By uploading a photo, you confirm that you own it or have the necessary rights and permissions to use it. You are solely responsible for ensuring your upload doesn't infringe any copyright, trademark, privacy, or other rights of any third party.";
/// Narrowest the photo may be scaled to, metres (as the web app).
pub const MIN_WIDTH_M: f64 = 5.0;
/// Widest the photo may be scaled to, metres (as the web app).
pub const MAX_WIDTH_M: f64 = 20_000.0;
/// Faintest the opacity control goes: below this the photo is as good as hidden,
/// which is what Hide is for (the web app's slider starts at 10%).
pub const MIN_OPACITY: f64 = 0.1;
/// Opacity a new photo starts at: solid enough to trace, faint enough to read the track over.
pub const START_OPACITY: f64 = 0.7;
/// Width a new photo gets when there is no track to size it by, metres.
pub const MIN_START_WIDTH_M: f64 = 20.0;
/// A turn drag is rounded to this many degrees: fine enough to line up a photo.
pub const TURN_STEP_DEG: f64 = 0.1;
/// Closest together the two scale marks may be, metres; nearer marks cannot give a
/// trustworthy scale.
pub const MIN_MARK_GAP_M: f64 = 0.5;
/// Longest real distance the two-point scale accepts, metres (any real feature is shorter).
pub const MAX_MARK_DISTANCE_M: f64 = 100_000.0;
/// Smallest distance from the centre a scale drag measures from, metres, so a drag
/// that starts on the centre cannot divide by zero.
const MIN_SCALE_REACH_M: f64 = 1e-6;

/// The plan box a new photo is sized to cover, metres (`x` east, `y` north).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanBox {
    /// Westmost `x`.
    pub min_x: f64,
    /// Southmost `y`.
    pub min_y: f64,
    /// Eastmost `x`.
    pub max_x: f64,
    /// Northmost `y`.
    pub max_y: f64,
}

impl PlanBox {
    /// The box round `points`, or `None` when there are none or any is not finite.
    #[must_use]
    pub fn around(points: impl IntoIterator<Item = PlanPoint>) -> Option<Self> {
        // Grow from the first point; any bad number spoils the box.
        let mut out: Option<Self> = None;
        for (x, y) in points {
            if !(x.is_finite() && y.is_finite()) {
                return None;
            }
            let b = out.get_or_insert(Self {
                min_x: x,
                min_y: y,
                max_x: x,
                max_y: y,
            });
            (b.min_x, b.max_x) = (b.min_x.min(x), b.max_x.max(x));
            (b.min_y, b.max_y) = (b.min_y.min(y), b.max_y.max(y));
        }
        out
    }
}

/// Where the photo lies and how it is drawn; the web app's `SavedBackground`, saved
/// under the save's `background` field with the same names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    /// Id of the image in the file's `assets`.
    pub asset_id: String,
    /// Plan `x` (east) of the photo's centre, metres.
    pub centre_x: f64,
    /// Plan `y` (north) of the photo's centre, metres.
    pub centre_y: f64,
    /// Turn of the photo, radians, counter-clockwise; independent of the track's rotation.
    pub rotation_rad: f64,
    /// Width of the photo on the ground, metres; its height follows its shape.
    pub width_m: f64,
    /// Height over width, so the frame is known before the pixels are decoded.
    pub aspect: f64,
    /// How solid the photo is drawn, 0 to 1.
    pub opacity: f64,
    /// True when moving, turning and scaling are locked.
    #[serde(default)]
    pub locked: bool,
    /// True while the photo is hidden; it keeps its place for when it is shown again.
    #[serde(default)]
    pub hidden: bool,
}

impl Placement {
    /// Where a newly added photo starts: centred on `track`, just wide enough to
    /// cover it in both directions, unturned, unlocked and shown. With no track box
    /// it sits at the origin, [`MIN_START_WIDTH_M`] wide.
    ///
    /// # Errors
    /// [`PhotoError::BadNumber`] when `aspect` is not a positive number.
    pub fn starting(
        asset_id: &str,
        aspect: f64,
        track: Option<PlanBox>,
    ) -> Result<Self, PhotoError> {
        // Step 1: the shape must be usable before anything is sized by it.
        if !(aspect.is_finite() && aspect > 0.0) {
            return Err(PhotoError::BadNumber("aspect"));
        }
        // Step 2: cover the box both ways, whatever the photo's shape.
        let (centre, width) = track.map_or(((0.0, 0.0), MIN_START_WIDTH_M), |b| {
            let w = b.max_x - b.min_x;
            let h = b.max_y - b.min_y;
            let centre = (
                f64::midpoint(b.min_x, b.max_x),
                f64::midpoint(b.min_y, b.max_y),
            );
            (centre, w.max(h / aspect).max(MIN_START_WIDTH_M))
        });
        Ok(Self {
            asset_id: asset_id.to_owned(),
            centre_x: centre.0,
            centre_y: centre.1,
            rotation_rad: 0.0,
            width_m: width.min(MAX_WIDTH_M),
            aspect,
            opacity: START_OPACITY,
            locked: false,
            hidden: false,
        })
    }

    /// The placement as a file holds it, made safe the way the web app reads it:
    /// every number finite, width and shape positive, opacity held to 0 to 1.
    /// Returns `None` for a placement the web app would drop.
    #[must_use]
    pub fn sanitised(mut self) -> Option<Self> {
        // Step 1: the numbers the frame is drawn from must all be usable.
        let numbers = [
            self.centre_x,
            self.centre_y,
            self.rotation_rad,
            self.width_m,
            self.aspect,
            self.opacity,
        ];
        let usable = numbers.iter().all(|v| v.is_finite()) && self.width_m > 0.0;
        if !usable || self.aspect <= 0.0 || self.asset_id.is_empty() {
            return None;
        }
        // Step 2: opacity is held to its range rather than refused.
        self.opacity = self.opacity.clamp(0.0, 1.0);
        Some(self)
    }

    /// The photo's centre as a plan point.
    #[must_use]
    pub fn centre(&self) -> PlanPoint {
        (self.centre_x, self.centre_y)
    }

    /// The photo's height on the ground, metres.
    #[must_use]
    pub fn height_m(&self) -> f64 {
        self.width_m * self.aspect
    }

    /// The photo's corners in plan metres: bottom-left, bottom-right, top-right and
    /// top-left, as seen with the photo upright.
    #[must_use]
    pub fn corners(&self) -> [PlanPoint; 4] {
        // Turn each half-size offset by the photo's rotation and add the centre.
        let (sin, cos) = self.rotation_rad.sin_cos();
        let hw = self.width_m / 2.0;
        let hh = self.height_m() / 2.0;
        let at = |x: f64, y: f64| {
            (
                self.centre_x + x * cos - y * sin,
                self.centre_y + x * sin + y * cos,
            )
        };
        [at(-hw, -hh), at(hw, -hh), at(hw, hh), at(-hw, hh)]
    }

    /// The centre after a move drag from plan point `from` to `to`, starting from this
    /// placement: the photo follows the pointer by the same amount.
    #[must_use]
    pub fn moved(&self, from: PlanPoint, to: PlanPoint) -> PlanPoint {
        (self.centre_x + to.0 - from.0, self.centre_y + to.1 - from.1)
    }

    /// The rotation after a turn drag about the centre from `from` to `to`, rounded
    /// to [`TURN_STEP_DEG`].
    #[must_use]
    pub fn turned(&self, from: PlanPoint, to: PlanPoint) -> f64 {
        // Add how far the pointer has swung about the centre.
        let angle = |p: PlanPoint| (p.1 - self.centre_y).atan2(p.0 - self.centre_x);
        let degrees = (self.rotation_rad + angle(to) - angle(from)).to_degrees();
        ((degrees / TURN_STEP_DEG).round() * TURN_STEP_DEG).to_radians()
    }

    /// The width after a scale drag from `from` to `to` with the centre held still:
    /// scaled by how much farther from the centre the pointer is, held to
    /// [`MIN_WIDTH_M`]..=[`MAX_WIDTH_M`].
    #[must_use]
    pub fn scaled(&self, from: PlanPoint, to: PlanPoint) -> f64 {
        let reach = |p: PlanPoint| (p.0 - self.centre_x).hypot(p.1 - self.centre_y);
        let k = reach(to) / reach(from).max(MIN_SCALE_REACH_M);
        (self.width_m * k).clamp(MIN_WIDTH_M, MAX_WIDTH_M)
    }

    /// The two-point scale (T-015): `a` and `b` mark two features on the photo
    /// that are really `distance_m` apart. The photo is scaled about `a`, so the
    /// feature under the first mark stays put and the one under the second lands
    /// `distance_m` from it, along the same line.
    ///
    /// # Errors
    /// [`PhotoError::BadNumber`] for a mark or distance that is not a usable number,
    /// [`PhotoError::MarksTooClose`] for marks under [`MIN_MARK_GAP_M`] apart, and
    /// [`PhotoError::WidthOutOfRange`] when the photo would end up too narrow or wide.
    pub fn scaled_by_marks(
        &self,
        a: PlanPoint,
        b: PlanPoint,
        distance_m: f64,
    ) -> Result<Self, PhotoError> {
        // Step 1: check the marks and the distance.
        if ![a.0, a.1, b.0, b.1].iter().all(|v| v.is_finite()) {
            return Err(PhotoError::BadNumber("mark"));
        }
        if !(distance_m.is_finite() && distance_m > 0.0 && distance_m <= MAX_MARK_DISTANCE_M) {
            return Err(PhotoError::BadNumber("distance"));
        }
        let measured = (b.0 - a.0).hypot(b.1 - a.1);
        if measured < MIN_MARK_GAP_M {
            return Err(PhotoError::MarksTooClose);
        }
        // Step 2: one factor scales the width and the centre's offset from `a`.
        let k = distance_m / measured;
        let width_m = self.width_m * k;
        if !(MIN_WIDTH_M..=MAX_WIDTH_M).contains(&width_m) {
            return Err(PhotoError::WidthOutOfRange(width_m));
        }
        Ok(Self {
            centre_x: a.0 + (self.centre_x - a.0) * k,
            centre_y: a.1 + (self.centre_y - a.1) * k,
            width_m,
            ..self.clone()
        })
    }
}

#[cfg(test)]
mod tests;
