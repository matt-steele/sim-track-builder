//! The beams of a pit road's bridges, from the built lane: where it is raised over the
//! track, which frames are its deck, and how far each stands clear of the main road.

use super::{Beam, Part, PitStructure, Section};
use crate::math::Vec3;
use crate::pit::bridge::Bridge;
use crate::pit::{Crossing, PitEnd};
use crate::track::Frame;

/// How far over the ground a raised lane must stand to have a slab and parapets, metres:
/// lower down it is an embankment the ground hides.
pub const SLAB_MIN_RAISE_M: f64 = 0.5;
/// How far the slab's top lies under the road surface, metres, so the two never fight.
pub const SLAB_TOP_GAP_M: f64 = 0.05;
/// How far the slab and abutments reach past the road's edge each side, metres.
pub const SLAB_OVERHANG_M: f64 = 0.2;
/// Thickness of a parapet across the road, metres.
pub const PARAPET_THICKNESS_M: f64 = 0.4;
/// How far a parapet's foot sinks under the road surface, metres.
pub const PARAPET_SINK_M: f64 = 0.05;
/// How far an abutment's or pier's foot sinks under the ground, metres.
pub const FOOT_SINK_M: f64 = 0.3;
/// Shortest abutment worth building, metres.
pub const MIN_ABUTMENT_HEIGHT_M: f64 = 0.3;
/// Least height over the ground at which a pier stands, metres.
pub const PIER_MIN_RAISE_M: f64 = 2.5;
/// How far a pier keeps from the main road's edge, metres.
pub const PIER_ROAD_MARGIN_M: f64 = 1.5;

/// A built lane as the bridges read it, one entry per frame.
#[derive(Debug, Clone, Copy)]
pub struct StructureLane<'a> {
    /// The lane's frames.
    pub frames: &'a [Frame],
    /// How far the lane stands over the ground at each frame, metres.
    pub raises: &'a [f64],
    /// Whether each frame is a deck over the track; empty when none is.
    pub decks: &'a [bool],
    /// How far each frame's near edge lies from the main road's edge, metres.
    pub clear_of_road_m: &'a [f64],
}

impl StructureLane<'_> {
    /// Whether frame `i` is on a deck.
    fn is_deck(&self, i: usize) -> bool {
        self.decks.get(i).copied().unwrap_or(false)
    }

    /// The first and last frame of the stretch round `crossing` that is raised enough
    /// to carry a slab and parapets.
    fn raised_run(&self, (first, last): (usize, usize)) -> Option<(usize, usize)> {
        let raised = |i: usize| self.raises[i] >= SLAB_MIN_RAISE_M;
        let (mut first, mut last) = (first, last);
        if !raised(first) && !raised(last) {
            return None;
        }
        while first > 0 && raised(first - 1) {
            first -= 1;
        }
        while last + 1 < self.frames.len() && raised(last + 1) {
            last += 1;
        }
        Some((first, last))
    }
}

/// Plan point `lateral` metres to the left of `frame`'s centre, at height `y`.
fn at(frame: &Frame, lateral: f64, y: f64) -> Vec3 {
    let p = frame.position + frame.side * lateral;
    Vec3::new(p.x, y, p.z)
}

/// The surface height at the left and right edges of `frame`, metres.
pub(super) fn edge_heights(frame: &Frame) -> (f64, f64) {
    (
        frame.point_at(frame.half_width_left).y,
        frame.point_at(-frame.half_width_right).y,
    )
}

/// A section of `frame` from `left_m` to `right_m` (positive to the left), the left
/// and right sides' tops and bottoms given as heights.
pub(super) fn section(
    frame: &Frame,
    (left_m, right_m): (f64, f64),
    tops: (f64, f64),
    drop: (f64, f64),
) -> Section {
    [
        at(frame, left_m, tops.0),
        at(frame, right_m, tops.1),
        at(frame, right_m, tops.1 - drop.1),
        at(frame, left_m, tops.0 - drop.0),
    ]
}

/// The slab under frames `first..=last`.
fn slab(lane: &StructureLane, (first, last): (usize, usize), bridge: &Bridge) -> Beam {
    let sections = lane.frames[first..=last]
        .iter()
        .map(|f| {
            let (l, r) = edge_heights(f);
            let tops = (l - SLAB_TOP_GAP_M, r - SLAB_TOP_GAP_M);
            let reach = (
                f.half_width_left + SLAB_OVERHANG_M,
                -(f.half_width_right + SLAB_OVERHANG_M),
            );
            section(
                f,
                reach,
                tops,
                (bridge.deck_thickness_m, bridge.deck_thickness_m),
            )
        })
        .collect();
    Beam {
        part: Part::Slab,
        sections,
    }
}

/// The parapet along the left (`left`) or right edge of frames `first..=last`.
fn parapet(
    lane: &StructureLane,
    (first, last): (usize, usize),
    left: bool,
    bridge: &Bridge,
) -> Beam {
    let sections = lane.frames[first..=last]
        .iter()
        .map(|f| {
            let (l, r) = edge_heights(f);
            let (edge_y, half) = if left {
                (l, f.half_width_left)
            } else {
                (r, -f.half_width_right)
            };
            // The outer face is flush with the road's edge; a section runs left to right.
            let (outer, inner) = (half, half - half.signum() * PARAPET_THICKNESS_M);
            let (from, to) = if left { (outer, inner) } else { (inner, outer) };
            let top = edge_y + bridge.parapet_height_m;
            let drop = bridge.parapet_height_m + PARAPET_SINK_M;
            section(f, (from, to), (top, top), (drop, drop))
        })
        .collect();
    Beam {
        part: Part::Parapet,
        sections,
    }
}

/// The bottom of the slab at `frame`'s centre: where an abutment or pier meets it.
fn slab_bottom_y(frame: &Frame, bridge: &Bridge) -> f64 {
    let (l, r) = edge_heights(frame);
    l.min(r) - SLAB_TOP_GAP_M - bridge.deck_thickness_m
}

/// The abutments at the two ends of each deck inside frames `first..=last`.
fn abutments(lane: &StructureLane, (first, last): (usize, usize), bridge: &Bridge) -> Vec<Beam> {
    let mut beams = Vec::new();
    for i in first..=last {
        // Step 1: the first or last frame of a deck, and which way the abutment reaches.
        let starts = lane.is_deck(i) && (i == first || !lane.is_deck(i - 1));
        let ends = lane.is_deck(i) && (i == last || !lane.is_deck(i + 1));
        for (is_end, outward) in [(starts, false), (ends, true)] {
            if is_end {
                beams.extend(abutment(lane, (first, last), i, outward, bridge));
            }
        }
    }
    beams
}

/// The abutment reaching `bridge.abutment_m` away from the deck's end frame `at`, towards
/// the lane's end (`outward`) or its start, if it would stand tall enough.
fn abutment(
    lane: &StructureLane,
    (first, last): (usize, usize),
    at: usize,
    outward: bool,
    bridge: &Bridge,
) -> Option<Beam> {
    // Step 1: the frames from the deck's end until the abutment is thick enough.
    let distance = |i: usize| (lane.frames[i].distance - lane.frames[at].distance).abs();
    let mut frames = vec![at];
    while let Some(i) = if outward {
        frames[frames.len() - 1].checked_add(1)
    } else {
        frames[frames.len() - 1].checked_sub(1)
    } {
        if i < first || i > last || distance(frames[frames.len() - 1]) >= bridge.abutment_m {
            break;
        }
        frames.push(i);
    }
    // Step 2: each stands from the slab's underside to a little under the ground.
    let sections: Vec<Section> = frames
        .iter()
        .map(|&i| {
            let f = &lane.frames[i];
            let top = slab_bottom_y(f, bridge);
            let foot = f.position.y - lane.raises[i] - FOOT_SINK_M;
            let reach = (
                f.half_width_left + SLAB_OVERHANG_M,
                -(f.half_width_right + SLAB_OVERHANG_M),
            );
            section(f, reach, (top, top), (top - foot, top - foot))
        })
        .collect();
    let tall_enough = sections
        .iter()
        .any(|s| s[0].y - s[3].y >= MIN_ABUTMENT_HEIGHT_M);
    (sections.len() > 1 && tall_enough).then_some(Beam {
        part: Part::Abutment,
        sections,
    })
}

/// The piers every `bridge.pier_spacing_m` along frames `first..=last`, where the lane
/// stands high enough and clear of the main road.
fn piers(lane: &StructureLane, (first, last): (usize, usize), bridge: &Bridge) -> Vec<Beam> {
    let mut beams = Vec::new();
    let mut next_m = lane.frames[first].distance;
    for i in first..=last {
        let f = &lane.frames[i];
        let free = lane.raises[i] >= PIER_MIN_RAISE_M
            && lane
                .clear_of_road_m
                .get(i)
                .is_some_and(|&c| c >= PIER_ROAD_MARGIN_M);
        if f.distance < next_m || !free {
            continue;
        }
        next_m = f.distance + bridge.pier_spacing_m;
        // A square column under the road's centre, as wide as the pier.
        let half = bridge.pier_width_m / 2.0;
        let top = slab_bottom_y(f, bridge);
        let foot = f.position.y - lane.raises[i] - FOOT_SINK_M;
        let ahead = f.heading() * half;
        let sections = [-1.0, 1.0]
            .map(|way| {
                let centre = Frame {
                    position: f.position + ahead * way,
                    ..*f
                };
                section(&centre, (half, -half), (top, top), (top - foot, top - foot))
            })
            .to_vec();
        beams.push(Beam {
            part: Part::Pier,
            sections,
        });
    }
    beams
}

/// The beams of one bridge over frames `first..=last` of `lane`, made to `bridge`'s
/// settings; none where the lane is too low there to carry a slab.
#[must_use]
pub fn span_beams(lane: &StructureLane, span: (usize, usize), bridge: &Bridge) -> PitStructure {
    let mut beams = Vec::new();
    let Some(run) = lane.raised_run(span) else {
        return beams;
    };
    // Step 1: the slab and the parapets over the whole raised stretch.
    if bridge.deck_thickness_m > 0.0 {
        beams.push(slab(lane, run, bridge));
    }
    if bridge.parapet_height_m > 0.0 {
        beams.extend([true, false].map(|left| parapet(lane, run, left, bridge)));
    }
    // Step 2: abutments at the deck's ends and piers along the raised road.
    if bridge.abutment_m > 0.0 {
        beams.extend(abutments(lane, run, bridge));
    }
    if bridge.pier_spacing_m > 0.0 {
        beams.extend(piers(lane, run, bridge));
    }
    beams
}

/// The beams of every crossing's bridge: `bridge_of` gives the settings of each merge.
#[must_use]
pub fn bridge_beams(
    lane: &StructureLane,
    crossings: &[Crossing],
    bridge_of: &dyn Fn(PitEnd) -> Bridge,
) -> PitStructure {
    crossings
        .iter()
        .flat_map(|c| span_beams(lane, (c.first, c.last), &bridge_of(c.end)))
        .collect()
}

#[cfg(test)]
mod tests;
