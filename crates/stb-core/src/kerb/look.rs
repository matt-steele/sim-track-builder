//! The editable look of a kerb beyond its width and height (T-232): the points of its
//! cross-section, and the options later added to it. Every field is optional, so a kerb
//! saved before them reads back with its preset profile and plain looks.

use std::f64::consts::PI;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::colours::KerbColours;
use super::model::{KerbProfile, RAMP_PEAK};
use super::ribs::Ribs;

/// Most editable points between a kerb's two edges.
pub const MAX_PROFILE_POINTS: usize = 12;
/// Points a preset's smooth hump is sampled at (odd, so the peak is one), when it is turned into editable points.
pub const HUMP_SAMPLES: usize = 9;
/// Share of a pattern's slot in the kerb texture the kerb's width uses, in the middle.
const SLOT_FILL: f64 = 0.5;
/// Distance either side of a point over which the slope is averaged, so a bend shades
/// as the mean of its two slopes (across, as a share of the kerb's width).
const SLOPE_PROBE: f64 = 1e-4;

/// One editable point of a kerb's cross-section: how far across the kerb it is and how
/// high the surface is there.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProfilePoint {
    /// Across the kerb: 0 is the road edge, 1 its outer edge. Strictly between the two.
    pub t: f64,
    /// Height here as a share of the kerb's height, 0 to 1.
    pub rise: f64,
}

/// What a kerb has beyond width, height and preset. All fields are saved only when set.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KerbLook {
    /// The cross-section's points between the two edges (which stay flush with the
    /// ground), when the preset has been edited. `None` uses the kerb's preset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_points: Option<Vec<ProfilePoint>>,
    /// Ribs across the kerb, or `None` for a smooth one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ribs: Option<Ribs>,
    /// The repeating colours, or `None` for the red and white default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colours: Option<KerbColours>,
}

impl KerbLook {
    /// Checks the numbers.
    ///
    /// # Errors
    /// A sentence for the user naming what is out of range.
    pub fn check(&self) -> Result<(), String> {
        self.profile_points
            .as_deref()
            .map_or(Ok(()), check_points)?;
        self.ribs.map_or(Ok(()), |r| r.check())?;
        self.colours.as_ref().map_or(Ok(()), KerbColours::check)
    }
}

/// Checks a cross-section's points: at most [`MAX_PROFILE_POINTS`], strictly between
/// the edges and in order, each rising 0 to 1.
///
/// # Errors
/// A sentence for the user naming the problem.
pub fn check_points(points: &[ProfilePoint]) -> Result<(), String> {
    if points.len() > MAX_PROFILE_POINTS {
        return Err(format!(
            "a kerb's profile can have at most {MAX_PROFILE_POINTS} points"
        ));
    }
    let in_range = points
        .iter()
        .all(|p| p.t > 0.0 && p.t < 1.0 && (0.0..=1.0).contains(&p.rise));
    if !in_range {
        return Err("a profile point must lie across the kerb and rise 0 to 1".to_owned());
    }
    if points.windows(2).any(|w| w[1].t <= w[0].t) {
        return Err("a kerb's profile points must run outward in order".to_owned());
    }
    Ok(())
}

/// The cross-section of one kerb: straight lines between its points, flush with the
/// ground at both edges. Cheap to clone, as it is read for every vertex.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KerbShape {
    /// The points between the edges, in order.
    points: Arc<[ProfilePoint]>,
    /// The ribs on top, if any.
    ribs: Option<Ribs>,
    /// The colours, when not the default.
    colours: Option<Arc<KerbColours>>,
    /// Where the kerb's colours sit among the track's patterns, and how many patterns
    /// there are (set when the kerbs are placed on the lap; see [`KerbShape::in_slot`]).
    slot: (u8, u8),
}

impl KerbShape {
    /// The shape through `points` (see [`check_points`]).
    #[must_use]
    pub fn new(points: &[ProfilePoint]) -> Self {
        Self {
            points: points.into(),
            ribs: None,
            colours: None,
            slot: (0, 1),
        }
    }

    /// The same shape with `colours` (`None` for the default pattern).
    #[must_use]
    pub fn with_colours(mut self, colours: Option<&KerbColours>) -> Self {
        self.colours = colours.map(|c| Arc::new(c.clone()));
        self
    }

    /// The colours, when the kerb has its own.
    #[must_use]
    pub fn colours(&self) -> Option<&KerbColours> {
        self.colours.as_deref()
    }

    /// The same shape at `slot` of `slots` colour patterns in the track's kerb texture.
    #[must_use]
    pub fn in_slot(mut self, slot: usize, slots: usize) -> Self {
        // Both are at most MAX_SCHEMES, which fits a byte.
        self.slot = (slot as u8, slots as u8);
        self
    }

    /// Where the pattern sits in the kerb texture: `(slot, slots)`.
    #[must_use]
    pub fn slot(&self) -> (usize, usize) {
        (usize::from(self.slot.0), usize::from(self.slot.1))
    }

    /// The texture coordinates of the kerb surface `t` across it and `lap` metres along
    /// the lap: `u` picks the pattern's slot, `v` runs through one repeat of its colours.
    #[must_use]
    pub fn uv(&self, t: f64, lap: f64) -> [f32; 2] {
        let (slot, slots) = self.slot();
        let period = self
            .colours()
            .map_or_else(|| KerbColours::default().period_m(), KerbColours::period_m);
        // Keep to the middle of the slot so neighbouring patterns never bleed in.
        let u = (slot as f64 + 0.5 + (t - 0.5) * SLOT_FILL) / slots.max(1) as f64;
        [u as f32, (lap / period) as f32]
    }

    /// The same shape with `ribs` on it.
    #[must_use]
    pub fn with_ribs(mut self, ribs: Option<Ribs>) -> Self {
        self.ribs = ribs;
        self
    }

    /// The ribs on top of the kerb, if it has any.
    #[must_use]
    pub fn ribs(&self) -> Option<Ribs> {
        self.ribs
    }

    /// The editable points between the edges.
    #[must_use]
    pub fn points(&self) -> &[ProfilePoint] {
        &self.points
    }

    /// The rise at `t` across, as a share of the kerb's height: 0 at and past both
    /// edges, otherwise straight between the neighbouring points.
    #[must_use]
    pub fn rise(&self, t: f64) -> f64 {
        if t <= 0.0 || t >= 1.0 {
            return 0.0;
        }
        // The point before t (the road edge, at rise 0, if none) and the one after.
        let after = self.points.partition_point(|p| p.t <= t);
        let before = after.checked_sub(1).map_or((0.0, 0.0), |i| self.at(i));
        let next = self.points.get(after).map_or((1.0, 0.0), |p| (p.t, p.rise));
        let along = (t - before.0) / (next.0 - before.0);
        before.1 + (next.1 - before.1) * along
    }

    /// `(t, rise)` of point `i`.
    fn at(&self, i: usize) -> (f64, f64) {
        (self.points[i].t, self.points[i].rise)
    }

    /// How fast [`Self::rise`] changes with `t`: the mean slope just either side, so a
    /// bend between two lines shades as their average.
    #[must_use]
    pub fn slope(&self, t: f64) -> f64 {
        let (low, high) = ((t - SLOPE_PROBE).max(0.0), (t + SLOPE_PROBE).min(1.0));
        (self.rise(high) - self.rise(low)) / (high - low)
    }

    /// Where across the kerb the surface bends, which a mesh needs a column at.
    pub fn breaks(&self) -> impl Iterator<Item = f64> + '_ {
        self.points.iter().map(|p| p.t)
    }
}

impl KerbProfile {
    /// The cross-section this preset draws.
    #[must_use]
    pub fn shape(self) -> KerbShape {
        KerbShape::new(&self.points())
    }

    /// The editable points that make this preset, as a starting point to edit.
    #[must_use]
    pub fn points(self) -> Vec<ProfilePoint> {
        match self {
            // Custom has no points of its own: a kerb carries them.
            Self::Flat | Self::Custom => Vec::new(),
            Self::Rounded => (1..=HUMP_SAMPLES)
                .map(|i| {
                    let t = i as f64 / (HUMP_SAMPLES + 1) as f64;
                    ProfilePoint {
                        t,
                        rise: (PI * t).sin(),
                    }
                })
                .collect(),
            Self::Ramp => vec![ProfilePoint {
                t: RAMP_PEAK,
                rise: 1.0,
            }],
        }
    }
}

#[cfg(test)]
mod tests;
