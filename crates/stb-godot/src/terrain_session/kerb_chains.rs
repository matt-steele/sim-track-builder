//! The kerbs' outer edges as chains for the preview ground fit (T-177). The export's
//! land starts at a kerb's outer edge, not the road's, so a kerb wider than the fit's
//! level shoulder would otherwise be partly buried in the preview. Each run of kerb
//! becomes a zero-width chain along its outer edge, which the fit holds level and
//! grades away from, with the ground between it and the road graded evenly.

use stb_core::kerb::KerbBands;
use stb_core::pit::Side;
use stb_core::surface::CrossProfile;
use stb_core::terrain::RoadSample;
use stb_core::track::Frame;

/// Fewest samples a chain needs to make a segment.
const MIN_CHAIN_SAMPLES: usize = 2;

/// The lateral position of `frame`'s edge on `side`, then out by `width_m`.
fn outer_lateral(frame: &Frame, side: Side, width_m: f64) -> f64 {
    match side {
        Side::Left => frame.half_width_left + width_m,
        Side::Right => -(frame.half_width_right + width_m),
    }
}

/// The sample on the outer edge of the kerb (or road edge, at width 0) at `frame`.
fn edge_sample(frame: &Frame, side: Side, width_m: f64) -> RoadSample {
    RoadSample {
        position: frame.ground_point(outer_lateral(frame, side, width_m)),
        half_width_m: 0.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    }
}

/// The chains along the kerbs' outer edges on `frames` (the preview's road frames,
/// measured from the layout's start like `kerbs`): one per run of frames with a kerb on
/// a side, with the bare frame either side where the kerb tapers to nothing. A run
/// across the lap's seam is two chains. Empty without kerbs.
#[must_use]
pub fn kerb_chains(frames: &[Frame], kerbs: &KerbBands) -> Vec<Vec<RoadSample>> {
    let mut chains = Vec::new();
    if kerbs.is_empty() {
        return chains;
    }
    for side in [Side::Left, Side::Right] {
        // Step 1: the kerb's width at every frame on this side.
        let widths: Vec<f64> = frames
            .iter()
            .map(|f| kerbs.width_at(side, f.distance))
            .collect();
        // Step 2: a frame is in a chain when it, or a neighbour, has a kerb: the bare
        // frame either side is where the kerb tapers to nothing.
        let mut run: Vec<RoadSample> = Vec::new();
        for (i, frame) in frames.iter().enumerate() {
            let has = |j: Option<usize>| j.and_then(|j| widths.get(j)).is_some_and(|&w| w > 0.0);
            if has(Some(i)) || has(i.checked_sub(1)) || has(Some(i + 1)) {
                run.push(edge_sample(frame, side, widths[i]));
            } else {
                finish(&mut run, &mut chains);
            }
        }
        finish(&mut run, &mut chains);
    }
    chains
}

/// Moves `run` to `chains` when it is long enough to make a segment; empties it either way.
fn finish(run: &mut Vec<RoadSample>, chains: &mut Vec<Vec<RoadSample>>) {
    let chain = std::mem::take(run);
    if chain.len() >= MIN_CHAIN_SAMPLES {
        chains.push(chain);
    }
}

#[cfg(test)]
mod tests;
