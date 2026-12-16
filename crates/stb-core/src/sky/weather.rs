//! Weather presets: each one sets the cloud cover and the haze. The light itself is
//! worked out from those two numbers (see [`light_rig`](super::light_rig)), so a preset
//! is a starting point the user can fine-tune with the sliders.

use serde::{Deserialize, Serialize};

/// A weather preset. Saved as its camelCase name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Weather {
    /// A clear sky with a few thin clouds.
    #[default]
    Clear,
    /// Broken cumulus: sun and shadows, with clouds over part of the sky.
    ScatteredCloud,
    /// A grey sky with no direct sun: soft, even light and faint shadows.
    Overcast,
}

impl Weather {
    /// Every preset, in the order the UI lists them.
    pub const ALL: [Self; 3] = [Self::Clear, Self::ScatteredCloud, Self::Overcast];

    /// The save name, also used by the UI to pass a choice back.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::ScatteredCloud => "scatteredCloud",
            Self::Overcast => "overcast",
        }
    }

    /// The preset with save name `id`, if there is one.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.id() == id)
    }

    /// The name shown in the UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::ScatteredCloud => "Scattered cloud",
            Self::Overcast => "Overcast",
        }
    }

    /// The share of the sky covered by cloud, 0 to 1.
    #[must_use]
    pub const fn cloud_cover(self) -> f64 {
        match self {
            Self::Clear => 0.08,
            Self::ScatteredCloud => 0.45,
            Self::Overcast => 0.97,
        }
    }

    /// How hazy the air is, 0 (crisp, about 60 km visibility) to 1 (about 2.5 km).
    #[must_use]
    pub const fn haze(self) -> f64 {
        match self {
            Self::Clear => 0.12,
            Self::ScatteredCloud => 0.22,
            Self::Overcast => 0.45,
        }
    }
}

#[cfg(test)]
mod tests;
