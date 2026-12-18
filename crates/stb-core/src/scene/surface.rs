//! Surface types. Each is a mesh-name key AC looks up in `data/surfaces.ini`.

/// A drivable or off-track surface the exporter builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Surface {
    /// Asphalt the car drives on.
    Road,
    /// Grass beside the road.
    Grass,
    /// The pit lane: road surface that AC treats as pit lane (`IS_PITLANE=1`).
    Pit,
    /// Asphalt runoff: grips like the road, but laps that use it do not count.
    Runoff,
    /// A gravel trap: low grip and high drag.
    Gravel,
    /// Sand.
    Sand,
    /// A kerb along the road edge (T-020).
    Kerb,
    /// Tarmac land, for a parking lot or paved site: looks like the land's ground (so it
    /// follows the ground material) but grips like the road and counts for laps.
    Tarmac,
}

impl Surface {
    /// Every surface, in the order they are written to `surfaces.ini`. New surfaces
    /// go at the end, so existing section numbers never change.
    pub const ALL: [Self; 8] = [
        Self::Road,
        Self::Grass,
        Self::Pit,
        Self::Runoff,
        Self::Gravel,
        Self::Sand,
        Self::Kerb,
        Self::Tarmac,
    ];

    /// The key in collision mesh names (`01ROAD1`) and in `surfaces.ini`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Road => "ROAD",
            Self::Grass => "GRASS",
            Self::Pit => "PIT",
            Self::Runoff => "RUNOFF",
            Self::Gravel => "GRAVEL",
            Self::Sand => "SAND",
            Self::Kerb => "KERB",
            Self::Tarmac => "TARMAC",
        }
    }

    /// Name of the collision mesh for chunk `sector` (1-based) and mesh number `number`.
    ///
    /// AC reads the leading digits as the sector, then matches the key.
    #[must_use]
    pub fn mesh_name(self, sector: usize, number: usize) -> String {
        format!("{sector:02}{}{number}", self.key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_names_follow_the_ac_pattern() {
        // Digits, then the surface key, then a number, as in Mugello's `01ROAD1`.
        assert_eq!(Surface::Road.key(), "ROAD");
        assert_eq!(Surface::Road.mesh_name(1, 1), "01ROAD1");
        assert_eq!(Surface::Grass.mesh_name(12, 30), "12GRASS30");
        assert_eq!(Surface::Grass.mesh_name(105, 2), "105GRASS2");
        assert_eq!(Surface::Pit.mesh_name(1, 7), "01PIT7");
        assert_eq!(Surface::Gravel.mesh_name(3, 41), "03GRAVEL41");
        assert_eq!(Surface::Runoff.key(), "RUNOFF");
        assert_eq!(Surface::Sand.key(), "SAND");
        assert_eq!(Surface::Kerb.mesh_name(2, 9), "02KERB9");
        assert_eq!(Surface::ALL.len(), 8);
    }
}
