//! The ground material a track chooses for its land (T-216): living lawn, or the dry
//! dirt and scrub of an arid site, each backed by a bundled CC0 library texture; or the
//! user's own site photo (T-218), whose colour comes from the photo and whose detail is
//! the lawn's pattern in grey (T-241).

use super::library::{LibraryTexture, tint_to};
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

    /// The material's own average colour, which the picker shows until a colour is
    /// picked: the mean of its detail image.
    #[must_use]
    pub fn average_colour(self) -> [u8; 3] {
        // Step 1: sum each colour channel over a small copy of the detail.
        let image = self.detail(AVERAGE_SIDE);
        let pixels = (image.rgba().len() / 4) as u64;
        let mut sums = [0u64; 3];
        for pixel in image.rgba().chunks_exact(4) {
            for (sum, byte) in sums.iter_mut().zip(pixel) {
                *sum += u64::from(*byte);
            }
        }
        // Step 2: the mean of each channel.
        sums.map(|sum| u8::try_from(sum / pixels.max(1)).unwrap_or(u8::MAX))
    }

    /// Whether the material takes its colour from the track's background photo.
    #[must_use]
    pub fn needs_photo(self) -> bool {
        self == Self::SitePhoto
    }
}

/// Side of the small detail image the average colour is taken from, pixels.
const AVERAGE_SIDE: u32 = 32;
/// The separator between a material's id and its colour in a [`GroundLook::key`].
const KEY_COLOUR_MARK: char = '#';
/// Hex digits in a colour (`rrggbb`).
const HEX_DIGITS: usize = 6;
/// The radix of a hex digit.
const HEX_RADIX: u32 = 16;

/// What the land looks like: a ground material, and optionally the average colour the
/// user picked for it (the material's own detail tinted to that colour). The photo
/// material ignores the colour, because the photo brings its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct GroundLook {
    /// The material.
    pub material: GroundMaterial,
    /// The picked average colour, or `None` for the material's own.
    pub colour: Option<[u8; 3]>,
}

impl From<GroundMaterial> for GroundLook {
    fn from(material: GroundMaterial) -> Self {
        Self {
            material,
            colour: None,
        }
    }
}

impl GroundLook {
    /// The material with `colour` as its picked average colour.
    #[must_use]
    pub fn new(material: GroundMaterial, colour: Option<[u8; 3]>) -> Self {
        Self { material, colour }
    }

    /// The look's detail image, `side` pixels square: the material's, moved to the
    /// picked colour unless the material takes its colour from the photo.
    #[must_use]
    pub fn detail(self, side: u32) -> Image {
        let image = self.material.detail(side);
        match self.colour {
            Some(colour) if !self.material.needs_photo() => tint_to(&image, colour.map(f32::from)),
            _ => image,
        }
    }

    /// The look as one string the preview passes round: the material's id, then `#rrggbb`
    /// when a colour is picked (`tarmac#808080`).
    #[must_use]
    pub fn key(self) -> String {
        match self.colour {
            Some([r, g, b]) => format!(
                "{}{KEY_COLOUR_MARK}{r:02x}{g:02x}{b:02x}",
                self.material.id()
            ),
            None => self.material.id().to_owned(),
        }
    }

    /// The look a [`Self::key`] names; an unknown material is the lawn and a colour that
    /// is not six hex digits is none.
    #[must_use]
    pub fn from_key(key: &str) -> Self {
        let (id, hex) = key.split_once(KEY_COLOUR_MARK).unwrap_or((key, ""));
        Self::new(
            GroundMaterial::from_id(id).unwrap_or_default(),
            parse_hex(hex),
        )
    }
}

/// The colour written as six hex digits (`808080`), or `None` for anything else.
#[must_use]
pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    // Step 1: exactly six ASCII hex digits.
    if text.len() != HEX_DIGITS || !text.chars().all(|c| c.is_digit(HEX_RADIX)) {
        return None;
    }
    // Step 2: two digits a channel.
    let channel = |i: usize| u8::from_str_radix(&text[i * 2..i * 2 + 2], HEX_RADIX).ok();
    Some([channel(0)?, channel(1)?, channel(2)?])
}

/// The colour as six lower-case hex digits (`808080`).
#[must_use]
pub fn hex_of(colour: [u8; 3]) -> String {
    format!("{:02x}{:02x}{:02x}", colour[0], colour[1], colour[2])
}

#[cfg(test)]
mod tests;
