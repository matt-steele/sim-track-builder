//! Energy diffusion layers (the urethane lining some circuits bolt to their metal
//! barrier): how deep each layer is and how a layered wall splits into the parts that
//! are drawn.
//!
//! Layers stand in front of the barrier, on the road side. Each is a grey crash
//! block, uninterrupted along the wall, backed by red standoff blocks with gaps
//! between them. The outermost crash block may carry a generic advertising surface.

use super::look::WallLook;
use super::path::WallSection;
use super::spec::WallKind;

/// Most diffusion layers a metal barrier may have.
pub const MAX_LAYERS: u8 = 3;
/// How deep a red standoff block is, across the wall, metres.
pub const STANDOFF_DEPTH_M: f64 = 0.3;
/// How deep a grey crash block is, across the wall, metres.
pub const CRASH_DEPTH_M: f64 = 0.6;
/// How deep one layer is, metres: its standoffs and its crash block.
pub const LAYER_DEPTH_M: f64 = STANDOFF_DEPTH_M + CRASH_DEPTH_M;

/// One drawn part of a wall: a look and the cross-sections it stands on.
#[derive(Debug, Clone, PartialEq)]
pub struct WallPart {
    /// How it is drawn.
    pub look: WallLook,
    /// Its cross-sections, at the road edge's height.
    pub sections: Vec<WallSection>,
}

/// `section` narrowed to the stretch from `from_m` to `to_m` behind its road-facing
/// face, of `total_m` across.
fn slice(section: &WallSection, (from_m, to_m): (f64, f64), total_m: f64) -> WallSection {
    let across = section.far - section.near;
    WallSection {
        near: section.near + across * (from_m / total_m),
        far: section.near + across * (to_m / total_m),
        along_m: section.along_m,
    }
}

/// A part of `look` over the stretch `depth_m` behind the face of every section.
fn part(look: WallLook, sections: &[WallSection], depth_m: (f64, f64), total_m: f64) -> WallPart {
    WallPart {
        look,
        sections: sections
            .iter()
            .map(|s| slice(s, depth_m, total_m))
            .collect(),
    }
}

/// The parts a `kind` wall is drawn as over `sections`. A wall with no layers, or any
/// kind but the metal barrier, is one part of its own look; a layered barrier is its
/// rails at the back and, in front of them, each layer's standoffs then crash block.
/// `ad` puts the advertising surface on the outermost crash block.
#[must_use]
pub fn split_wall(kind: WallKind, layers: u8, ad: bool, sections: &[WallSection]) -> Vec<WallPart> {
    let layers = if kind == WallKind::Armco {
        layers.min(MAX_LAYERS)
    } else {
        0
    };
    if layers == 0 {
        return vec![WallPart {
            look: kind.into(),
            sections: sections.to_vec(),
        }];
    }
    // Step 1: the rails at the back.
    let rails_m = kind.thickness_m();
    let total_m = rails_m + f64::from(layers) * LAYER_DEPTH_M;
    let mut parts = vec![part(
        WallLook::Armco,
        sections,
        (total_m - rails_m, total_m),
        total_m,
    )];
    // Step 2: each layer from the road inwards: its crash block, then its standoffs.
    for i in 0..layers {
        let front_m = f64::from(i) * LAYER_DEPTH_M;
        let look = if ad && i == 0 {
            WallLook::CrashAd
        } else {
            WallLook::Crash
        };
        parts.push(part(
            look,
            sections,
            (front_m, front_m + CRASH_DEPTH_M),
            total_m,
        ));
        parts.push(part(
            WallLook::Standoff,
            sections,
            (front_m + CRASH_DEPTH_M, front_m + LAYER_DEPTH_M),
            total_m,
        ));
    }
    parts
}

#[cfg(test)]
mod tests;
