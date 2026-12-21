//! How a wall part looks: its texture, how the texture lies on it and whether it has
//! see-through parts. Every [`WallKind`] has a look of its own, and the energy
//! diffusion layers of a Metal barrier add three more (a part of a wall, never a
//! kind a user picks).

use super::spec::{DEFAULT_TILE_M, WallKind};

/// Metres of crash layer along one texture repeat: two 2 m urethane blocks.
pub const CRASH_TILE_M: f64 = 4.0;

/// What a part of a wall is drawn as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WallLook {
    /// A concrete wall.
    Concrete,
    /// A tyre wall.
    TyreWall,
    /// Galvanised steel rails.
    Armco,
    /// A wire-mesh catch fence.
    CatchFence,
    /// Red urethane standoff blocks with gaps between them.
    Standoff,
    /// A grey uninterrupted urethane crash layer.
    Crash,
    /// The same crash layer with a generic advertising surface on its sides.
    CrashAd,
}

impl WallLook {
    /// Every look, in the order their materials are listed.
    pub const ALL: [Self; 7] = [
        Self::Concrete,
        Self::TyreWall,
        Self::Armco,
        Self::CatchFence,
        Self::Standoff,
        Self::Crash,
        Self::CrashAd,
    ];

    /// The look's name, used in material and texture names (`crashad`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Concrete => "concrete",
            Self::TyreWall => "tyreWall",
            Self::Armco => "armco",
            Self::CatchFence => "catchFence",
            Self::Standoff => "standoff",
            Self::Crash => "crash",
            Self::CrashAd => "crashAd",
        }
    }

    /// Metres of wall per texture repeat, along it and (unless banded) up it.
    #[must_use]
    pub fn tile_m(self) -> f64 {
        match self {
            Self::Crash | Self::CrashAd => CRASH_TILE_M,
            Self::Concrete | Self::CatchFence | Self::Standoff => DEFAULT_TILE_M,
            Self::TyreWall | Self::Armco => self.kind().map_or(DEFAULT_TILE_M, WallKind::tile_m),
        }
    }

    /// Whether the texture is split into a side band and a top band.
    #[must_use]
    pub fn banded(self) -> bool {
        matches!(self, Self::TyreWall | Self::Crash | Self::CrashAd)
    }

    /// Whether the texture has see-through parts, so its material is alpha-tested.
    #[must_use]
    pub fn cut_out(self) -> bool {
        matches!(self, Self::Armco | Self::CatchFence | Self::Standoff)
    }

    /// Whether the material is steel, which shines a little.
    #[must_use]
    pub fn steel(self) -> bool {
        matches!(self, Self::Armco | Self::CatchFence)
    }

    /// The wall kind this look is the whole of, if it is one.
    #[must_use]
    pub fn kind(self) -> Option<WallKind> {
        match self {
            Self::Concrete => Some(WallKind::Concrete),
            Self::TyreWall => Some(WallKind::TyreWall),
            Self::Armco => Some(WallKind::Armco),
            Self::CatchFence => Some(WallKind::CatchFence),
            Self::Standoff | Self::Crash | Self::CrashAd => None,
        }
    }
}

impl From<WallKind> for WallLook {
    /// The look of a whole wall of `kind`.
    fn from(kind: WallKind) -> Self {
        match kind {
            WallKind::Concrete => Self::Concrete,
            WallKind::TyreWall => Self::TyreWall,
            WallKind::Armco => Self::Armco,
            WallKind::CatchFence => Self::CatchFence,
        }
    }
}

#[cfg(test)]
mod tests;
