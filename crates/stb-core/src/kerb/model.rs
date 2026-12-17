//! The saved description of a kerb: its side, where it starts and ends, its width,
//! height and cross profile. Field names are camelCase (`kerbs` in a `.stbtrack` save).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::colours::{MAX_SCHEMES, schemes_of};
use super::look::{KerbLook, KerbShape};
use crate::layout::Station;
use crate::pit::Side;

/// Most kerbs one track may have, which bounds memory and export time.
pub const MAX_KERBS: usize = 256;
/// Narrowest a kerb may be, metres.
pub const MIN_WIDTH_M: f64 = 0.3;
/// Widest a kerb may be, metres.
pub const MAX_WIDTH_M: f64 = 3.0;
/// Width of a new kerb, metres (a typical circuit kerb).
pub const DEFAULT_WIDTH_M: f64 = 1.2;
/// Highest a kerb's profile may rise above the road, metres.
pub const MAX_HEIGHT_M: f64 = 0.15;
/// Height of a new kerb, metres.
pub const DEFAULT_HEIGHT_M: f64 = 0.05;
/// Profile of a new kerb.
pub const DEFAULT_PROFILE: KerbProfile = KerbProfile::Rounded;
/// Length over which each end of a kerb tapers from nothing to its full width, metres.
/// A short kerb tapers over a third of its length instead.
pub const TAPER_M: f64 = 2.0;
/// Where across a ramp kerb its top is, from the road edge (0) to its outer edge (1).
pub const RAMP_PEAK: f64 = 0.8;
/// Prefix of kerb ids (`k1`, `k2`, ...).
pub const KERB_ID_PREFIX: &str = "k";

/// A kerb's shape across, from the road edge outward to its outer edge. Every profile
/// is flush with the ground at both edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KerbProfile {
    /// Painted flat beside the road: no rise.
    Flat,
    /// A smooth hump, highest in the middle.
    Rounded,
    /// Rises steadily outward from the road edge to its top near its outer edge, then
    /// drops back (a sawtooth kerb).
    Ramp,
    /// Edited by hand: the kerb's own profile points (see [`KerbLook`]) say its shape.
    Custom,
}

impl KerbProfile {
    /// Every profile, in the order the editor lists them.
    pub const ALL: [Self; 4] = [Self::Flat, Self::Rounded, Self::Ramp, Self::Custom];

    /// The name it saves as, which the editor also passes around (`rounded`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Rounded => "rounded",
            Self::Ramp => "ramp",
            Self::Custom => "custom",
        }
    }

    /// The words the editor shows for it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat (painted)",
            Self::Rounded => "Rounded",
            Self::Ramp => "Ramp (sawtooth)",
            Self::Custom => "Custom (edited)",
        }
    }

    /// The profile saved as `name`, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    /// The rise at `t` across the kerb (0 at the road edge, 1 at its outer edge), as a
    /// share of its height: 0 at both edges, at most 1. `t` is held to 0 to 1.
    #[must_use]
    pub fn rise(self, t: f64) -> f64 {
        // Exactly flush at and past both edges (sin(pi) is not quite 0 in floats).
        if t <= 0.0 || t >= 1.0 {
            return 0.0;
        }
        match self {
            Self::Flat | Self::Custom => 0.0,
            Self::Rounded => (PI * t).sin(),
            Self::Ramp if t <= RAMP_PEAK => t / RAMP_PEAK,
            Self::Ramp => (1.0 - t) / (1.0 - RAMP_PEAK),
        }
    }

    /// How fast [`Self::rise`] changes with `t`, for the surface normals.
    #[must_use]
    pub fn slope(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Flat | Self::Custom => 0.0,
            Self::Rounded => PI * (PI * t).cos(),
            Self::Ramp if t < RAMP_PEAK => 1.0 / RAMP_PEAK,
            Self::Ramp => -1.0 / (1.0 - RAMP_PEAK),
        }
    }
}

/// A kerb along one edge of the main track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kerb {
    /// Unique id within the document (`k1`, `k2`, ...).
    pub id: String,
    /// Which edge of the road, looking in the driving direction.
    pub side: Side,
    /// Where it starts.
    pub start: Station,
    /// Where it ends, further along in the driving direction (past the start line on a
    /// circuit when it wraps round it).
    pub end: Station,
    /// Width out from the road edge, metres.
    pub width_m: f64,
    /// Highest rise above the road, metres.
    pub height_m: f64,
    /// Preset the shape across started from, or `custom` once edited.
    pub profile: KerbProfile,
    /// What the kerb has beyond the above (edited profile points).
    #[serde(flatten)]
    pub look: KerbLook,
}

impl Kerb {
    /// The cross-section: the edited points, or else the preset's.
    #[must_use]
    pub fn shape(&self) -> KerbShape {
        let points = self.look.profile_points.clone();
        KerbShape::new(&points.unwrap_or_else(|| self.profile.points()))
            .with_ribs(self.look.ribs)
            .with_colours(self.look.colours.as_ref())
    }

    /// Checks the numbers: a finite width and height in range, and fractions 0 to 1.
    ///
    /// # Errors
    /// A sentence for the user naming what is out of range.
    pub fn check(&self) -> Result<(), String> {
        if !(MIN_WIDTH_M..=MAX_WIDTH_M).contains(&self.width_m) {
            return Err(format!(
                "a kerb's width must be {MIN_WIDTH_M} to {MAX_WIDTH_M} m"
            ));
        }
        if !(0.0..=MAX_HEIGHT_M).contains(&self.height_m) {
            return Err(format!("a kerb's height must be 0 to {MAX_HEIGHT_M} m"));
        }
        let on_element = |s: &Station| (0.0..=1.0).contains(&s.fraction);
        if !(on_element(&self.start) && on_element(&self.end)) {
            return Err("a kerb's ends must lie on their elements".to_owned());
        }
        self.look.check()?;
        Ok(())
    }

    /// Both stations: its start, then its end.
    pub fn stations(&self) -> impl Iterator<Item = &Station> {
        [&self.start, &self.end].into_iter()
    }

    /// The same kerb seen driving the other way: start and end swap, each is measured
    /// from the other end of its element and the side flips, so it stays where it is.
    #[must_use]
    pub fn reversed(&self) -> Self {
        let flip = |s: &Station| Station::new(&s.element, 1.0 - s.fraction);
        Self {
            side: self.side.opposite(),
            start: flip(&self.end),
            end: flip(&self.start),
            ..self.clone()
        }
    }
}

/// Checks a whole list: at most [`MAX_KERBS`], unique ids, each kerb's numbers, and
/// at most [`MAX_SCHEMES`] colour patterns including the default.
///
/// # Errors
/// A sentence for the user naming the first problem.
pub fn check_kerbs(kerbs: &[Kerb]) -> Result<(), String> {
    if kerbs.len() > MAX_KERBS {
        return Err(format!("a track can have at most {MAX_KERBS} kerbs"));
    }
    let mut ids: Vec<&str> = kerbs.iter().map(|k| k.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != kerbs.len() {
        return Err("every kerb needs its own id".to_owned());
    }
    kerbs.iter().try_for_each(Kerb::check)?;
    // The kerbs' colour patterns share one texture, a slot each.
    let schemes = schemes_of(kerbs.iter().map(|k| k.look.colours.as_ref()));
    if schemes.len() > MAX_SCHEMES {
        return Err(format!(
            "a track's kerbs can use at most {} different colour patterns",
            MAX_SCHEMES - 1
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
