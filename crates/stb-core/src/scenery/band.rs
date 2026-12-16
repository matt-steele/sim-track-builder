//! The saved description of a tree band (T-043): which side of the road, where it
//! starts and ends, how far from the road edge it begins and how deep it reaches,
//! and the rules its trees follow (density, spacing, species mix, height and seed).
//! Field names are camelCase, as the other `.stbtrack` fields (`treeBands` in a save).

use std::fmt;

use serde::{Deserialize, Serialize};

use super::species::TreeSpecies;
use crate::layout::Station;
use crate::pit::Side;

/// Most tree bands one track may have, which bounds memory and export time.
pub const MAX_TREE_BANDS: usize = 128;
/// Prefix of tree band ids (`t1`, `t2`, ...).
pub const TREE_BAND_ID_PREFIX: &str = "t";
/// Gap between the road edge and a new band's nearest trees, metres: past the 12 m
/// an unprotected tree must keep from the road.
pub const DEFAULT_FROM_ROAD_M: f64 = 15.0;
/// Furthest a band may begin from its road edge, metres.
pub const MAX_FROM_ROAD_M: f64 = 500.0;
/// A new band's depth away from the road, metres.
pub const DEFAULT_DEPTH_M: f64 = 30.0;
/// Shallowest a band may be, metres: about one tree's crown.
pub const MIN_DEPTH_M: f64 = 2.0;
/// Deepest a band may be, metres.
pub const MAX_DEPTH_M: f64 = 500.0;
/// A new band's trees per hectare: a light wood.
pub const DEFAULT_DENSITY_PER_HA: f64 = 150.0;
/// Fewest trees per hectare a band may ask for.
pub const MIN_DENSITY_PER_HA: f64 = 1.0;
/// Most trees per hectare a band may ask for (a dense plantation).
pub const MAX_DENSITY_PER_HA: f64 = 1_000.0;
/// A new band's least distance between two trees, metres.
pub const DEFAULT_MIN_SPACING_M: f64 = 5.0;
/// Least spacing a band may ask for, metres.
pub const MIN_MIN_SPACING_M: f64 = 1.0;
/// Largest spacing a band may ask for, metres.
pub const MAX_MIN_SPACING_M: f64 = 50.0;
/// Least gap from the road edge for a tree with no wall between it and the road,
/// metres: an unprotected tree close to the racing line is a hazard nobody wants by
/// accident. The user may lower it per band, down to the hard road clearance.
pub const DEFAULT_CLEAR_M: f64 = 12.0;
/// Most a band's unprotected gap may be, metres.
pub const MAX_CLEAR_M: f64 = 100.0;
/// Smallest height scale, a share of each species' natural height.
pub const MIN_HEIGHT_SCALE: f64 = 0.5;
/// Largest height scale.
pub const MAX_HEIGHT_SCALE: f64 = 2.0;
/// Largest seed the editor offers (keeps it exact in `GDScript` and JSON).
pub const MAX_TREE_SEED: u32 = 999_999;
/// A new band's seed.
const DEFAULT_SEED: u32 = 1;

/// How often each species is drawn, as weights (any non-negative numbers; they are
/// shares of their sum).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesMix {
    /// Weight of [`TreeSpecies::Broadleaf`].
    pub broadleaf: f64,
    /// Weight of [`TreeSpecies::Cypress`].
    pub cypress: f64,
    /// Weight of [`TreeSpecies::Pine`].
    pub pine: f64,
    /// Weight of [`TreeSpecies::Shrub`].
    pub shrub: f64,
}

impl Default for SpeciesMix {
    /// Mostly broadleaf with some pine, a few cypresses and shrubs.
    fn default() -> Self {
        Self {
            broadleaf: 0.5,
            cypress: 0.1,
            pine: 0.3,
            shrub: 0.1,
        }
    }
}

impl SpeciesMix {
    /// The weight of `species`.
    #[must_use]
    pub fn weight(&self, species: TreeSpecies) -> f64 {
        match species {
            TreeSpecies::Broadleaf => self.broadleaf,
            TreeSpecies::Cypress => self.cypress,
            TreeSpecies::Pine => self.pine,
            TreeSpecies::Shrub => self.shrub,
        }
    }

    /// Sets the weight of `species`.
    pub fn set_weight(&mut self, species: TreeSpecies, weight: f64) {
        match species {
            TreeSpecies::Broadleaf => self.broadleaf = weight,
            TreeSpecies::Cypress => self.cypress = weight,
            TreeSpecies::Pine => self.pine = weight,
            TreeSpecies::Shrub => self.shrub = weight,
        }
    }

    /// The sum of the weights.
    #[must_use]
    pub fn total(&self) -> f64 {
        TreeSpecies::ALL.iter().map(|s| self.weight(*s)).sum()
    }

    /// The species at share `u` (0 to 1) of the mix, laid end to end in
    /// [`TreeSpecies::ALL`] order. A mix with no weight gives broadleaf.
    #[must_use]
    pub fn pick(&self, u: f64) -> TreeSpecies {
        let mut left = u * self.total();
        for species in TreeSpecies::ALL {
            left -= self.weight(species);
            if left < 0.0 {
                return species;
            }
        }
        // Rounding can leave a sliver past the end: the last weighted species takes it.
        TreeSpecies::ALL
            .into_iter()
            .rev()
            .find(|s| self.weight(*s) > 0.0)
            .unwrap_or(TreeSpecies::Broadleaf)
    }
}

/// Why a tree band is not valid, or cannot be placed on a layout.
#[derive(Debug, Clone, PartialEq)]
pub enum TreeError {
    /// A number is out of its range; holds the field's words and the value.
    OutOfRange(&'static str, f64),
    /// The species mix has a negative or unusable weight, or no weight at all.
    BadMix,
    /// The seed is past [`MAX_TREE_SEED`].
    BadSeed(u32),
    /// A station's fraction is not a number between 0 and 1.
    BadFraction(f64),
    /// A station sits on an element the track does not have; holds its id.
    NoSuchElement(String),
    /// On an open track the end comes before the start.
    Backwards,
    /// The band is shorter than the shortest allowed; holds its length, metres.
    TooShort(f64),
}

impl fmt::Display for TreeError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange(what, v) => write!(f, "a tree band's {what} is out of range: {v}"),
            Self::BadMix => write!(f, "a tree band needs at least one species with a weight"),
            Self::BadSeed(s) => write!(
                f,
                "a tree band's seed must be 0 to {MAX_TREE_SEED}, not {s}"
            ),
            Self::BadFraction(t) => write!(f, "a tree band end must be on an element, not at {t}"),
            Self::NoSuchElement(id) => write!(f, "there is no element {id}"),
            Self::Backwards => write!(f, "a tree band must end after it starts"),
            Self::TooShort(m) => write!(
                f,
                "a tree band must be at least {} m long, not {m:.2} m",
                crate::wall::MIN_WALL_LENGTH_M
            ),
        }
    }
}

impl std::error::Error for TreeError {}

/// Trees along one side of the road, scattered by rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeBand {
    /// Unique id within the document (`t1`, `t2`, ...).
    pub id: String,
    /// Which side of the road, looking in the driving direction.
    pub side: Side,
    /// Where it starts.
    pub start: Station,
    /// Where it ends, further along in the driving direction.
    pub end: Station,
    /// Gap between the road edge and the band's near edge, metres.
    pub from_road_m: f64,
    /// How far the band reaches away from the road past its near edge, metres.
    pub depth_m: f64,
    /// Trees per hectare the scatter aims for.
    pub density_per_ha: f64,
    /// Least distance between two trees, metres (the Poisson disc radius).
    pub min_spacing_m: f64,
    /// Least gap from the road edge for a tree with no wall in front of it, metres.
    pub clear_m: f64,
    /// How often each species is drawn.
    pub mix: SpeciesMix,
    /// Every tree's height is its species' natural height times this.
    pub height_scale: f64,
    /// The scatter's seed: the same seed always gives the same trees.
    pub seed: u32,
}

impl TreeBand {
    /// A band from `start` to `end` on `side` with the default rules.
    #[must_use]
    pub fn new(id: &str, side: Side, start: Station, end: Station) -> Self {
        Self {
            id: id.to_owned(),
            side,
            start,
            end,
            from_road_m: DEFAULT_FROM_ROAD_M,
            depth_m: DEFAULT_DEPTH_M,
            density_per_ha: DEFAULT_DENSITY_PER_HA,
            min_spacing_m: DEFAULT_MIN_SPACING_M,
            clear_m: DEFAULT_CLEAR_M,
            mix: SpeciesMix::default(),
            height_scale: 1.0,
            seed: DEFAULT_SEED,
        }
    }

    /// Checks the values that do not depend on the layout.
    ///
    /// # Errors
    /// The first [`TreeError`] found.
    pub fn check(&self) -> Result<(), TreeError> {
        // NaN fails every range test, so `contains` catches it too.
        let ranges = [
            ("gap from the road", self.from_road_m, 0.0, MAX_FROM_ROAD_M),
            ("depth", self.depth_m, MIN_DEPTH_M, MAX_DEPTH_M),
            (
                "density",
                self.density_per_ha,
                MIN_DENSITY_PER_HA,
                MAX_DENSITY_PER_HA,
            ),
            (
                "spacing",
                self.min_spacing_m,
                MIN_MIN_SPACING_M,
                MAX_MIN_SPACING_M,
            ),
            (
                "unprotected gap",
                self.clear_m,
                super::ROAD_CLEAR_M,
                MAX_CLEAR_M,
            ),
            (
                "height scale",
                self.height_scale,
                MIN_HEIGHT_SCALE,
                MAX_HEIGHT_SCALE,
            ),
        ];
        for (what, value, low, high) in ranges {
            if !(low..=high).contains(&value) {
                return Err(TreeError::OutOfRange(what, value));
            }
        }
        let weights = TreeSpecies::ALL.map(|s| self.mix.weight(s));
        if weights.iter().any(|w| !w.is_finite() || *w < 0.0) || self.mix.total() <= 0.0 {
            return Err(TreeError::BadMix);
        }
        if self.seed > MAX_TREE_SEED {
            return Err(TreeError::BadSeed(self.seed));
        }
        match self.stations().find(|s| !(0.0..=1.0).contains(&s.fraction)) {
            Some(bad) => Err(TreeError::BadFraction(bad.fraction)),
            None => Ok(()),
        }
    }

    /// Both of the band's stations: its start, then its end.
    pub fn stations(&self) -> impl Iterator<Item = &Station> {
        [&self.start, &self.end].into_iter()
    }

    /// The same band seen driving the other way: start and end swap, each is
    /// measured from the other end of its element and the side flips, so the band
    /// stays where it is on the ground.
    #[must_use]
    pub fn reversed(&self) -> Self {
        // A station's fraction counts from the element's other end after a reversal.
        let flip = |s: &Station| Station::new(&s.element, 1.0 - s.fraction);
        Self {
            side: self.side.opposite(),
            start: flip(&self.end),
            end: flip(&self.start),
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests;
