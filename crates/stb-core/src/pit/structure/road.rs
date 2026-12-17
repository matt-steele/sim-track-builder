//! The bridges, and optional tunnels, where the main road passes over itself (T-220): the same deck slab,
//! parapets, abutments and piers a pit road's bridge has, made for each stretch of the
//! road that [`Overpasses`] finds standing clear over another. The road's ground under
//! a deck's ends falls away from the deck at the terrain's grade, so a deck stands
//! highest over the lower road and meets the ground where that fall reaches it.

use super::tunnel::{tunnel_beams, tunnel_spec};
use super::{PitStructure, StructureLane, span_beams};
use crate::pit::bridge::Bridge;
use crate::pit::tunnel::Tunnel;
use crate::terrain::{Overpasses, RoadSample, SPAN_SHOULDER_M, SPAN_SLOPE};
use crate::track::Frame;

/// How far a frame must stand over the ground to count as deck, where an abutment
/// ends it, metres: the road's approach either side, still raised, is the abutment's
/// own length. Under the least height of a bridge ([`crate::terrain::OVERPASS_CLEARANCE_M`]).
pub const DECK_MIN_RAISE_M: f64 = 2.0;

/// One deck of the road, cut out of it, as the bridge builder reads a lane.
struct DeckLane {
    /// The deck's frames, with their distances counted from the deck's first frame.
    frames: Vec<Frame>,
    /// How far each stands over the ground the road's embankment leaves, metres.
    raises: Vec<f64>,
    /// Which frames are deck: the ones standing high enough, the rest being approach.
    decks: Vec<bool>,
    /// How far each frame's footprint lies from the lower road's, metres.
    gaps: Vec<f64>,
}

impl DeckLane {
    /// The deck of `count` frames from `first` (wrapping round a closed road of
    /// `frames`), with the heights and gaps `overpasses` found.
    fn new(frames: &[Frame], overpasses: &Overpasses, first: usize, count: usize) -> Self {
        let n = frames.len();
        let (mut along, mut last) = (0.0, None::<Frame>);
        let mut lane = Self {
            frames: Vec::with_capacity(count),
            raises: Vec::with_capacity(count),
            decks: Vec::with_capacity(count),
            gaps: Vec::with_capacity(count),
        };
        for k in 0..count {
            // Step 1: the frame, with its distance counted along the deck.
            let at = (first + k) % n;
            let frame = frames[at];
            if let Some(prev) = last {
                along +=
                    (frame.position.x - prev.position.x).hypot(frame.position.z - prev.position.z);
            }
            last = Some(frame);
            lane.frames.push(Frame {
                distance: along,
                ..frame
            });
            // Step 2: how high it stands over the ground that falls away from the deck.
            let (below, gap) = (overpasses.under_m(at), overpasses.gap_m(at));
            let ground_up = ((gap - SPAN_SHOULDER_M) * SPAN_SLOPE).clamp(0.0, below);
            lane.raises.push(below - ground_up);
            lane.decks.push(below - ground_up >= DECK_MIN_RAISE_M);
            lane.gaps.push(gap);
        }
        lane
    }

    /// The deck as a lane for the bridge builder.
    fn view(&self) -> StructureLane<'_> {
        StructureLane {
            frames: &self.frames,
            raises: &self.raises,
            decks: &self.decks,
            clear_of_road_m: &self.gaps,
        }
    }
}

/// The beams of every bridge where the road made of `frames` (a closed loop when
/// `closed`) passes over itself, made to `bridge`'s settings, and of the tunnel under
/// each deck when `tunnel` builds one (T-192); empty where it does not cross itself.
#[must_use]
pub fn road_beams(
    frames: &[Frame],
    closed: bool,
    (bridge, tunnel): (&Bridge, &Tunnel),
) -> PitStructure {
    // Step 1: where the road stands clear over itself (a loop repeats its first sample),
    // and, for a tunnel, which of the road is under those decks.
    let mut samples: Vec<RoadSample> = frames.iter().map(RoadSample::from_frame).collect();
    if closed {
        samples.extend(samples.first().copied());
    }
    let spec = tunnel.is_built().then(|| tunnel_spec(bridge, tunnel));
    let overpasses = Overpasses::find_with(&samples, spec);
    // Step 2: each deck's beams, then the tunnels under them.
    let mut beams: PitStructure = overpasses
        .runs(true)
        .into_iter()
        .flat_map(|(first, count)| {
            let deck = DeckLane::new(frames, &overpasses, first, count);
            span_beams(&deck.view(), (0, count - 1), bridge)
        })
        .collect();
    beams.extend(tunnel_beams(frames, &overpasses, bridge, tunnel));
    beams
}

#[cfg(test)]
mod tests;
