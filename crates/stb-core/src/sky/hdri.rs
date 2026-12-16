//! Photographic skies (T-202): the bundled CC0 HDRI panoramas the 3D preview can draw
//! in place of the procedural sky, with the facts a viewer needs to light a track from
//! one: where the photo's own sun is, how cloudy it is, and what to turn it by so its
//! sun sits where the track's date and time put the sun.
//!
//! A photo is one fixed moment of light, so a chosen sky sets the sun's height and the
//! cloud cover itself; the date and time still decide which way the sun is. Every file
//! is CC0 (Poly Haven); `godot/assets/skies/SOURCES.md` records each one's author,
//! page and licence, and a test keeps that list and the size budget honest.
//! AC draws its own sky, so nothing here reaches the export.

use serde::{Deserialize, Serialize};

use super::rig::{LightRig, Rgb, light_rig};
use super::solar::SunPosition;

/// The most the bundled sky files may add up to, bytes (the skies' share of T-201's budget).
pub const SKY_BUDGET_BYTES: u64 = 20 * 1024 * 1024;
/// Height used for the light under a sky with no sun in it, degrees: a bright day.
pub const DIFFUSE_SUN_ELEVATION_DEG: f64 = 45.0;
/// Degrees in a full turn.
const TURN_DEG: f64 = 360.0;

/// Where the sun is in a photo: its bearing on the picture and its height.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BakedSun {
    /// Bearing in the picture, degrees clockwise from the picture's own north.
    pub azimuth_deg: f64,
    /// Height above the horizon, degrees.
    pub elevation_deg: f64,
}

/// How a viewer draws the chosen photo: which file, and how far to turn it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct HdriLook {
    /// The save name of the sky.
    pub id: &'static str,
    /// The file, as a path in the Godot project.
    pub file: &'static str,
    /// Degrees to turn the picture clockwise seen from above, so its sun lands on the
    /// track's sun.
    pub yaw_deg: f64,
}

/// A bundled photographic sky. Saved as its camelCase name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HdriSky {
    /// A clear blue sky with the sun high up.
    ClearNoon,
    /// Broken cloud with the sun high up.
    PartlyCloudy,
    /// A low sun on the horizon.
    Sunset,
    /// A grey sky with no sun to be seen.
    Overcast,
}

impl HdriSky {
    /// Every bundled sky, in the order the UI lists them.
    pub const ALL: [Self; 4] = [
        Self::ClearNoon,
        Self::PartlyCloudy,
        Self::Sunset,
        Self::Overcast,
    ];

    /// The save name, also used by the UI to pass a choice back.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::ClearNoon => "clearNoon",
            Self::PartlyCloudy => "partlyCloudy",
            Self::Sunset => "sunset",
            Self::Overcast => "overcast",
        }
    }

    /// The sky with save name `id`, if there is one.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }

    /// The name shown in the UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ClearNoon => "Clear, high sun",
            Self::PartlyCloudy => "Partly cloudy",
            Self::Sunset => "Low sun, sunset",
            Self::Overcast => "Overcast",
        }
    }

    /// The photo, as a path in the Godot project (the file lives under `godot/`).
    #[must_use]
    pub const fn file(self) -> &'static str {
        match self {
            Self::ClearNoon => "res://assets/skies/clear-noon.hdr",
            Self::PartlyCloudy => "res://assets/skies/partly-cloudy.hdr",
            Self::Sunset => "res://assets/skies/sunset.hdr",
            Self::Overcast => "res://assets/skies/overcast.hdr",
        }
    }

    /// The photo's own sun, measured on the picture; `None` when it shows no sun.
    #[must_use]
    pub const fn baked_sun(self) -> Option<BakedSun> {
        match self {
            Self::ClearNoon => Some(BakedSun {
                azimuth_deg: 36.2,
                elevation_deg: 42.9,
            }),
            Self::PartlyCloudy => Some(BakedSun {
                azimuth_deg: 34.3,
                elevation_deg: 47.9,
            }),
            Self::Sunset => Some(BakedSun {
                azimuth_deg: 36.0,
                elevation_deg: 2.2,
            }),
            Self::Overcast => None,
        }
    }

    /// The share of the sky the photo has covered by cloud, 0 to 1.
    #[must_use]
    pub const fn cloud_cover(self) -> f64 {
        match self {
            Self::ClearNoon => 0.05,
            Self::PartlyCloudy => 0.5,
            Self::Sunset => 0.3,
            Self::Overcast => 1.0,
        }
    }

    /// The colour of the haze at the horizon, so distant ground fades into the photo.
    #[must_use]
    pub const fn horizon_colour(self) -> Rgb {
        match self {
            Self::ClearNoon => [0.78, 0.82, 0.88],
            Self::PartlyCloudy => [0.73, 0.75, 0.80],
            Self::Sunset => [0.95, 0.72, 0.55],
            Self::Overcast => [0.80, 0.82, 0.85],
        }
    }

    /// How to draw this sky when the track's sun is at `sun` with true north
    /// `north_deg` clockwise of the plan's north.
    #[must_use]
    pub fn look(self, sun: SunPosition, north_deg: f64) -> HdriLook {
        // Turn the photo's sun onto the track's on the plan; a sunless photo only turns
        // with north, as the sun's heading means nothing to it.
        let yaw = self.baked_sun().map_or(north_deg, |baked| {
            sun.azimuth_deg + north_deg - baked.azimuth_deg
        });
        HdriLook {
            id: self.id(),
            file: self.file(),
            yaw_deg: yaw.rem_euclid(TURN_DEG),
        }
    }

    /// The light under this sky: the photo's sun height and cloud, the track's sun
    /// heading, the user's `haze`, and the photo turned to match.
    #[must_use]
    pub fn rig(self, sun: SunPosition, north_deg: f64, haze: f64) -> LightRig {
        // The sky's own sun height wins over the clock; a sunless sky is a bright day.
        let elevation = self
            .baked_sun()
            .map_or(DIFFUSE_SUN_ELEVATION_DEG, |s| s.elevation_deg);
        let lit = SunPosition {
            elevation_deg: elevation,
            ..sun
        };
        let mut rig = light_rig(lit, north_deg, self.cloud_cover(), haze);
        // The photo draws its own sun and horizon; fog takes the horizon's colour.
        rig.sun_disc = 0.0;
        rig.horizon = self.horizon_colour();
        rig.hdri = Some(self.look(sun, north_deg));
        rig
    }
}

#[cfg(test)]
mod tests;
