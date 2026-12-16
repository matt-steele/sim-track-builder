//! The ground material a track chooses for its land (T-216): living lawn, or the dry
//! dirt and scrub of an arid site, each backed by a bundled CC0 library texture; or the
//! user's own site photo (T-218), whose colour comes from the photo and whose detail is
//! only a fine near-white grain.

use super::library::LibraryTexture;
use super::{Image, flatten, grain};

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
    /// The track's background photo, laid on the ground where it lies on the map.
    SitePhoto,
}

impl GroundMaterial {
    /// Every material, in the order a picker lists them.
    pub const ALL: [Self; 4] = [Self::Lawn, Self::DryDirt, Self::Scrub, Self::SitePhoto];

    /// The id a saved track and the editor's API use for this material.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Lawn => "lawn",
            Self::DryDirt => "dry_dirt",
            Self::Scrub => "scrub",
            Self::SitePhoto => "site_photo",
        }
    }

    /// The name a picker shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Lawn => "Lawn",
            Self::DryDirt => "Dry dirt",
            Self::Scrub => "Scrub",
            Self::SitePhoto => "Site photo",
        }
    }

    /// The material with `id`, or `None` for an id nothing uses.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.id() == id)
    }

    /// The library texture that gives this material its detail, or `None` for the site
    /// photo, which brings its own colour.
    #[must_use]
    pub fn library_texture(self) -> Option<LibraryTexture> {
        match self {
            Self::Lawn => Some(LibraryTexture::Grass),
            Self::DryDirt => Some(LibraryTexture::DryDirt),
            Self::Scrub => Some(LibraryTexture::Scrub),
            Self::SitePhoto => None,
        }
    }

    /// The material's detail image, `side` pixels square: its library texture with the
    /// slow blotches that show its repeat taken out (T-235), or for the site photo a
    /// near-white grain that only roughens the photo's colour.
    #[must_use]
    pub fn detail(self, side: u32) -> Image {
        self.library_texture()
            .map_or_else(|| grain(side), |texture| flatten(&texture.square(side)))
    }

    /// Whether the material takes its colour from the track's background photo.
    #[must_use]
    pub fn needs_photo(self) -> bool {
        self == Self::SitePhoto
    }
}

#[cfg(test)]
mod tests;
