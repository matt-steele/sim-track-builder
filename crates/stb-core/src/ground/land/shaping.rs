//! How the land round the road is set up for a build: its seams indexed for the blend, each
//! with its own hold and falloff when the road was fitted to the terrain (T-228).

use super::decks::{END_TIE_SHARE, Shaping};
use super::{HoleIndex, LandSources, LandSpec, SeamIndex, ShapeLookup, segments_of};
use crate::ground::{GroundVertex, Landform};
use crate::terrain::SeamShape;

/// How the land round `sources` is shaped: the seams indexed for the blend, the
/// holes, and the decks to stay clear under.
pub(super) fn shaping<'a>(
    sources: &'a LandSources,
    land: &'a Landform<'a>,
    spec: &LandSpec,
    shapes: Option<ShapeLookup<'_>>,
) -> Shaping<'a> {
    // Each seam reaches as far as its own height over the natural ground needs, or as far
    // as its own hold and falloff say.
    let blend = spec.blend();
    let natural = land.height_range();
    let shape_of = |[a, b]: &[GroundVertex; 2]| {
        shapes.and_then(|lookup| lookup((f64::midpoint(a.x, b.x), f64::midpoint(a.y, b.y))))
    };
    let reach_of = |[a, b]: &[GroundVertex; 2], shape: Option<SeamShape>| {
        shape.map_or_else(
            || {
                blend.reach_for(
                    (a.height_m.min(b.height_m), a.height_m.max(b.height_m)),
                    natural,
                )
            },
            |s| s.reach_m(),
        )
    };
    let index = SeamIndex::with_shapes(segments_of(sources), blend.reach_m(), shape_of, reach_of);
    Shaping {
        index,
        holes: HoleIndex::new(&sources.holes, spec.spacing_m),
        decks: &sources.decks,
        blend,
        land,
        tie_step_m: spec.spacing_m * END_TIE_SHARE,
    }
}
