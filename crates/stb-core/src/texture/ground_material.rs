//! The ground material a track chooses for its land (T-216): living lawn, or the dry
//! dirt and scrub of an arid site, each backed by a bundled CC0 library texture.

use super::library::LibraryTexture;

/// What a track's land and grass areas look like.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum GroundMaterial {
    /// Green lawn: the library's grass tinted to a lawn colour (the default).
    #[default]
    Lawn,
    /// Dry, stony dirt, for a desert track.
    DryDirt,
    /// Withered, sparse grass, for scrubland.
    Scrub,
}

impl GroundMaterial {
    /// Every material, in the order a picker lists them.
    pub const ALL: [Self; 3] = [Self::Lawn, Self::DryDirt, Self::Scrub];

    /// The id a saved track and the editor's API use for this material.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Lawn => "lawn",
            Self::DryDirt => "dry_dirt",
            Self::Scrub => "scrub",
        }
    }

    /// The name a picker shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Lawn => "Lawn",
            Self::DryDirt => "Dry dirt",
            Self::Scrub => "Scrub",
        }
    }

    /// The material with `id`, or `None` for an id nothing uses.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.id() == id)
    }

    /// The library texture that gives this material its detail.
    #[must_use]
    pub fn library_texture(self) -> LibraryTexture {
        match self {
            Self::Lawn => LibraryTexture::Grass,
            Self::DryDirt => LibraryTexture::DryDirt,
            Self::Scrub => LibraryTexture::Scrub,
        }
    }
}

#[cfg(test)]
mod tests;
