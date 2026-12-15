//! The export's procedural surface textures, encoded once and reused (T-029, MESH-5).
//!
//! The road, grass and area textures depend only on their kind and size, yet making
//! and encoding them was about a tenth of every export. Live re-export runs after
//! each edit, so each texture is now built on first use and its DDS bytes are kept
//! for the next export of the same size.
//!
//! Memory stays bounded: one entry per kind (a new size replaces the old one), and
//! sides above [`MAX_CACHED_SIDE`] are built every time instead of kept.

use std::sync::{Arc, Mutex, PoisonError};

use crate::kn5::Texture;
use crate::scene::Surface;
use crate::texture::{Image, asphalt, encode_dds, grass, gravel, kerb, runoff, sand};

/// Largest texture side kept between exports, pixels: six 1,024 px textures with
/// their mip maps are about 34 MB, while a 4,096 px one alone would be 89 MB.
pub const MAX_CACHED_SIDE: u32 = 1024;
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;

/// One of the export's procedural surface textures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceTexture {
    /// The road's asphalt.
    Road,
    /// Grass, for the land and grass areas.
    Grass,
    /// Lighter asphalt for runoff areas.
    Runoff,
    /// Gravel traps.
    Gravel,
    /// Sand.
    Sand,
    /// Kerbs' red and white stripes (T-020).
    Kerb,
}

impl SurfaceTexture {
    /// Every kind, in cache slot order.
    pub const ALL: [Self; 6] = [
        Self::Road,
        Self::Grass,
        Self::Runoff,
        Self::Gravel,
        Self::Sand,
        Self::Kerb,
    ];

    /// The texture `surface`'s meshes sample (the pit lane uses the road's).
    #[must_use]
    pub fn for_surface(surface: Surface) -> Self {
        match surface {
            Surface::Road | Surface::Pit => Self::Road,
            Surface::Grass => Self::Grass,
            Surface::Runoff => Self::Runoff,
            Surface::Gravel => Self::Gravel,
            Surface::Sand => Self::Sand,
            Surface::Kerb => Self::Kerb,
        }
    }

    /// The texture's file name inside the `.kn5`.
    #[must_use]
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Road => "road.dds",
            Self::Grass => "grass.dds",
            Self::Runoff => "runoff.dds",
            Self::Gravel => "gravel.dds",
            Self::Sand => "sand.dds",
            Self::Kerb => "kerb.dds",
        }
    }

    /// The texture's image, `side` pixels square.
    #[must_use]
    pub fn image(self, side: u32) -> Image {
        match self {
            Self::Road => asphalt(side),
            Self::Grass => grass(side),
            Self::Runoff => runoff(side),
            Self::Gravel => gravel(side),
            Self::Sand => sand(side),
            Self::Kerb => kerb(side),
        }
    }

    /// This kind's slot in the cache.
    fn slot(self) -> usize {
        self as usize
    }
}

/// Encoded DDS bytes per kind, each with the side it was made at.
type Slots = [Option<(u32, Arc<[u8]>)>; SurfaceTexture::ALL.len()];

/// The textures kept between exports. A plain mutex: exports are few and the lock
/// is held only to read or replace one slot, never while a texture is being made.
static CACHE: Mutex<Slots> = Mutex::new([const { None }; SurfaceTexture::ALL.len()]);

/// The DDS bytes of `kind` at `side` pixels, from the cache when it holds that size.
#[must_use]
pub fn encoded(kind: SurfaceTexture, side: u32) -> Arc<[u8]> {
    // Step 1: a hit is a cheap clone of the shared bytes. A poisoned lock still holds
    // valid bytes (they are only ever replaced whole), so it is used as it is.
    let lookup = |slots: &Slots| match &slots[kind.slot()] {
        Some((kept, bytes)) if *kept == side => Some(Arc::clone(bytes)),
        _ => None,
    };
    if let Some(bytes) = lookup(&CACHE.lock().unwrap_or_else(PoisonError::into_inner)) {
        return bytes;
    }
    // Step 2: make and encode it outside the lock, then keep it if it is small enough.
    let bytes: Arc<[u8]> = encode_dds(&kind.image(side)).into();
    if side <= MAX_CACHED_SIDE {
        let mut slots = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
        slots[kind.slot()] = Some((side, Arc::clone(&bytes)));
    }
    bytes
}

/// The `.kn5` texture entry for `kind` at `side` pixels.
#[must_use]
pub fn surface_texture(kind: SurfaceTexture, side: u32) -> Texture {
    Texture {
        kind: TEXTURE_KIND,
        name: kind.file_name().to_owned(),
        data: encoded(kind, side).to_vec(),
    }
}

/// Whether the cache holds `kind` at `side` pixels (for tests).
#[cfg(test)]
fn is_cached(kind: SurfaceTexture, side: u32) -> bool {
    let slots = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    matches!(&slots[kind.slot()], Some((kept, _)) if *kept == side)
}

#[cfg(test)]
mod tests;
