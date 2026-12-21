//! Material parameters (STBG-19): the numbers the runtime needs from a physics surface,
//! the manifest's grip and rolling resistance plus how readily it takes rubber and wears.

use crate::manifest::{MaterialClass, Surface};
use crate::road_surface::NO_SURFACE;
use crate::road_surface::sample::RoadSampler;

/// Fraction of slid distance that lays down rubber on a surface that takes it fully.
pub const FULL_RUBBER_AFFINITY: f32 = 1.0;
/// Wear added per metre slid on a surface that wears at the reference rate.
pub const REFERENCE_WEAR_PER_M: f32 = 0.002;

/// How readily a class takes rubber, how fast it wears (1 is the reference) and how much dust
/// a slide kicks up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassTraits {
    /// 0 to 1: share of [`FULL_RUBBER_AFFINITY`] this class takes.
    pub rubber_affinity: f32,
    /// Multiplier on [`REFERENCE_WEAR_PER_M`].
    pub wear_rate: f32,
    /// 0 to 1: dust raised by a slide.
    pub dust: f32,
}

/// The traits of each class. Hard paved classes take rubber; loose classes raise dust.
#[must_use]
pub fn class_traits(class: MaterialClass) -> ClassTraits {
    let (rubber_affinity, wear_rate, dust) = match class {
        MaterialClass::Asphalt => (1.0, 1.0, 0.05),
        MaterialClass::Concrete => (0.7, 0.6, 0.05),
        MaterialClass::KerbPaint | MaterialClass::LinePaint => (0.5, 2.0, 0.0),
        MaterialClass::Gravel => (0.0, 0.0, 0.6),
        MaterialClass::Sand | MaterialClass::Dirt => (0.0, 0.0, 1.0),
        MaterialClass::Grass | MaterialClass::GrassBlade => (0.0, 0.0, 0.1),
        _ => (0.0, 0.0, 0.0),
    };
    ClassTraits {
        rubber_affinity,
        wear_rate,
        dust,
    }
}

/// Everything the feedback code reads about one surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialParams {
    /// Grip relative to clean asphalt (manifest `friction`).
    pub grip: f32,
    /// Extra rolling resistance (manifest `rolling_resistance`).
    pub rolling_resistance: f32,
    /// Share of a slide that becomes rubber on the road, 0 to 1.
    pub rubber_affinity: f32,
    /// Wear laid down per metre slid.
    pub wear_per_m: f32,
    /// Dust raised by a slide, 0 to 1.
    pub dust: f32,
    /// Counts as track for track limits.
    pub is_valid_track: bool,
}

impl MaterialParams {
    /// Combines a manifest surface with its class traits.
    #[must_use]
    pub fn from_surface(surface: &Surface) -> Self {
        // The class decides rubber, wear and dust; the manifest decides grip and resistance.
        let traits = class_traits(surface.class);
        Self {
            grip: surface.friction as f32,
            rolling_resistance: surface.rolling_resistance as f32,
            rubber_affinity: traits.rubber_affinity * FULL_RUBBER_AFFINITY,
            wear_per_m: traits.wear_rate * REFERENCE_WEAR_PER_M,
            dust: traits.dust,
            is_valid_track: surface.is_valid_track,
        }
    }
}

/// The parameters of every manifest surface, indexed by surface id as the road grid stores it.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialTable {
    params: Vec<MaterialParams>,
}

impl MaterialTable {
    /// Builds the table from the manifest's `surfaces`, in order.
    #[must_use]
    pub fn from_surfaces(surfaces: &[Surface]) -> Self {
        Self {
            params: surfaces.iter().map(MaterialParams::from_surface).collect(),
        }
    }

    /// The parameters for a road-grid surface id, or `None` for [`NO_SURFACE`] or an unknown id.
    #[must_use]
    pub fn get(&self, id: u8) -> Option<&MaterialParams> {
        if id == NO_SURFACE {
            return None;
        }
        self.params.get(usize::from(id))
    }

    /// How many surfaces the table holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.params.len()
    }

    /// Whether the table holds no surfaces.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.params.is_empty()
    }

    /// The parameters of the road at track-space `(s, t)`, or `None` off the road.
    #[must_use]
    pub fn at(&self, road: &RoadSampler, s: f64, t: f64) -> Option<&MaterialParams> {
        let point = road.sample(s, t)?;
        self.get(point.surface)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn surface(class: MaterialClass) -> Surface {
        Surface {
            id: "s".into(),
            class,
            friction: 0.8,
            rolling_resistance: 0.02,
            is_valid_track: true,
        }
    }

    #[test]
    fn asphalt_takes_rubber_and_gravel_does_not() {
        assert_eq!(class_traits(MaterialClass::Asphalt).rubber_affinity, 1.0);
        assert_eq!(class_traits(MaterialClass::Gravel).rubber_affinity, 0.0);
        assert_eq!(class_traits(MaterialClass::Sand).dust, 1.0);
    }

    #[test]
    fn every_class_has_traits_in_range() {
        for class in MaterialClass::ALL {
            let t = class_traits(class);
            assert!((0.0..=1.0).contains(&t.rubber_affinity));
            assert!((0.0..=1.0).contains(&t.dust));
            assert!(t.wear_rate >= 0.0);
        }
    }

    #[test]
    fn params_join_manifest_and_class() {
        let p = MaterialParams::from_surface(&surface(MaterialClass::LinePaint));
        assert_eq!(p.grip, 0.8);
        assert_eq!(p.rolling_resistance, 0.02);
        assert_eq!(p.rubber_affinity, 0.5);
        assert_eq!(p.wear_per_m, 2.0 * REFERENCE_WEAR_PER_M);
        assert!(p.is_valid_track);
    }

    #[test]
    fn table_looks_up_by_id_and_refuses_none() {
        let table = MaterialTable::from_surfaces(&[
            surface(MaterialClass::Asphalt),
            surface(MaterialClass::Gravel),
        ]);
        assert_eq!(table.len(), 2);
        assert!(!table.is_empty());
        assert_eq!(table.get(1).unwrap().rubber_affinity, 0.0);
        assert!(table.get(2).is_none());
        assert!(table.get(NO_SURFACE).is_none());
        assert!(MaterialTable::from_surfaces(&[]).is_empty());
    }

    #[test]
    fn at_reads_the_surface_under_a_road_point() {
        use crate::manifest::RoadSurface;
        use crate::road_surface::RoadGrid;
        let grid = RoadGrid {
            columns: 2,
            rows: 2,
            heights: vec![0.0; 4],
            surfaces: vec![0, 0, 1, NO_SURFACE],
        };
        let spec = RoadSurface {
            file: "physics/r.bin".into(),
            columns: 2,
            rows: 2,
            along_spacing_m: 10.0,
            across_min_m: 0.0,
            across_spacing_m: 4.0,
        };
        let road = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: false,
            length_m: 10.0,
        };
        let table = MaterialTable::from_surfaces(&[
            surface(MaterialClass::Asphalt),
            surface(MaterialClass::Gravel),
        ]);
        assert_eq!(table.at(&road, 0.0, 0.0).unwrap().rubber_affinity, 1.0);
        assert_eq!(table.at(&road, 10.0, 0.0).unwrap().rubber_affinity, 0.0);
        assert!(table.at(&road, 10.0, 4.0).is_none());
        assert!(table.at(&road, 0.0, 99.0).is_none());
    }
}
