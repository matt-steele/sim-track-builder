//! Surface types. Each is a mesh-name key AC looks up in `data/surfaces.ini`.

/// A drivable or off-track surface the spike can build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// Asphalt the car drives on.
    Road,
    /// Grass beside the road.
    Grass,
}

impl Surface {
    /// Every surface, in the order they are written to `surfaces.ini`.
    pub const ALL: [Self; 2] = [Self::Road, Self::Grass];

    /// The key in collision mesh names (`01ROAD1`) and in `surfaces.ini`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Road => "ROAD",
            Self::Grass => "GRASS",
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
        assert_eq!(Surface::ALL.len(), 2);
    }
}
