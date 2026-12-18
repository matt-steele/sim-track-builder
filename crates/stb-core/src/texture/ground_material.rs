//! The ground material a track chooses for its land (T-216): living lawn, or the dry
//! dirt and scrub of an arid site, each backed by a bundled CC0 library texture; or the
//! user's own site photo (T-218), whose colour comes from the photo and whose detail is
//! the lawn's pattern in grey (T-241).

use super::library::LibraryTexture;
use super::{Image, flatten, neutral};
use crate::scene::Surface;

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
    /// Worn tarmac, for a parking lot or paved site: the library's asphalt, and the land
    /// grips like the road.
    Tarmac,
    /// The track's background photo, laid on the ground where it lies on the map.
    SitePhoto,
}

impl GroundMaterial {
    /// Every material, in the order a picker lists them.
    pub const ALL: [Self; 5] = [
        Self::Lawn,
        Self::DryDirt,
        Self::Scrub,
        Self::Tarmac,
        Self::SitePhoto,
    ];

    /// The id a saved track and the editor's API use for this material.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Lawn => "lawn",
            Self::DryDirt => "dry_dirt",
            Self::Scrub => "scrub",
            Self::Tarmac => "tarmac",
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
            Self::Tarmac => "Tarmac",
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
            Self::Tarmac => Some(LibraryTexture::Asphalt),
            Self::SitePhoto => None,
        }
    }

    /// The material's detail image, `side` pixels square: its library texture with the
    /// slow blotches that show its repeat taken out (T-235). For the site photo it is the
    /// lawn without its colour ([`neutral`], T-241): the photo's colour must not be
    /// tinted twice, and the photo's other classes bring their own details.
    #[must_use]
    pub fn detail(self, side: u32) -> Image {
        let texture = self.library_texture().unwrap_or(LibraryTexture::Grass);
        let flat = flatten(&texture.square(side));
        if self.needs_photo() {
            neutral(&flat)
        } else {
            flat
        }
    }

    /// The surface the land's meshes are exported as: tarmac grips like the road, every
    /// other material is grass underfoot.
    #[must_use]
    pub fn land_surface(self) -> Surface {
        if self == Self::Tarmac {
            Surface::Tarmac
        } else {
            Surface::Grass
        }
    }

    /// Whether the material takes its colour from the track's background photo.
    #[must_use]
    pub fn needs_photo(self) -> bool {
        self == Self::SitePhoto
    }
}

#[cfg(test)]
mod tests;
