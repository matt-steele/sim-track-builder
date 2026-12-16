//! An open road's seams and holes (the pit lane, or a point-to-point road with its
//! kerbs, T-071): one ring round the whole road, or,
//! where stretches of it are bridge decks over the track (T-086), a ring round each
//! stretch on the ground and the decks for the land to pass under, as for a circuit
//! that crosses itself (T-129).

use super::{LandSources, across, outer_edge, plans};
use crate::ground::GroundVertex;
use crate::kerb::KerbBands;
use crate::track::Centreline;

/// A run of frames, from the first to the last (inclusive).
type Span = (usize, usize);

/// The runs of `flags` equal to `wanted`, as first and last index.
fn runs(flags: &[bool], wanted: bool) -> Vec<Span> {
    // Walk the flags, closing a run where the flag changes.
    let mut spans = Vec::new();
    let mut start = None;
    for (i, &flag) in flags.iter().chain([&!wanted]).enumerate() {
        match (flag == wanted, start) {
            (true, None) => start = Some(i),
            (false, Some(first)) => {
                spans.push((first, i - 1));
                start = None;
            }
            _ => {}
        }
    }
    spans
}

/// The road's outline pieces, frame by frame, for building rings.
struct Outline {
    /// The left edge's points.
    left: Vec<GroundVertex>,
    /// The right edge's points.
    right: Vec<GroundVertex>,
    /// The inner columns across the last frame, left to right.
    end: Vec<GroundVertex>,
    /// The inner columns across the first frame, right to left.
    start: Vec<GroundVertex>,
}

impl Outline {
    /// The pieces of the outline round `road` (with its `kerbs`) built `strips` strips across.
    fn of(road: &Centreline, kerbs: &KerbBands, strips: usize) -> Self {
        // Step 1: the two edges, then the columns across each end.
        let frames = road.frames();
        Self {
            left: outer_edge(frames, kerbs, true),
            right: outer_edge(frames, kerbs, false),
            end: frames
                .last()
                .map(|f| across(f, strips, true))
                .unwrap_or_default(),
            start: frames
                .first()
                .map(|f| across(f, strips, false))
                .unwrap_or_default(),
        }
    }

    /// The ring round frames `first` to `last`: the left edge, the end's columns if
    /// it runs to the road's end, the right edge back, and the start's columns if it
    /// starts at the road's start; then the seams along it, broken where the ring
    /// runs across into a deck (those crossings are the decks' ties, not seams).
    fn stretch(&self, (first, last): Span) -> (Vec<GroundVertex>, Vec<Vec<GroundVertex>>) {
        // Step 1: the pieces of the ring.
        let road_end = self.left.len() - 1;
        let left = self.left[first..=last].to_vec();
        let right: Vec<GroundVertex> = self.right[first..=last].iter().rev().copied().collect();
        let end = if last == road_end {
            self.end.clone()
        } else {
            Vec::new()
        };
        let start = if first == 0 {
            self.start.clone()
        } else {
            Vec::new()
        };
        let ring: Vec<GroundVertex> = [&left, &end, &right, &start]
            .into_iter()
            .flatten()
            .copied()
            .collect();
        // Step 2: the seams, broken at the open ends.
        let seams = match (first == 0, last == road_end) {
            (true, true) => {
                let mut closed = ring.clone();
                closed.extend(ring.first().copied());
                vec![closed]
            }
            (true, false) => vec![
                [&right, &start, &left]
                    .into_iter()
                    .flatten()
                    .copied()
                    .collect(),
            ],
            (false, true) => vec![
                [&left, &end, &right]
                    .into_iter()
                    .flatten()
                    .copied()
                    .collect(),
            ],
            (false, false) => vec![left, right],
        };
        (ring, seams)
    }
}

impl LandSources {
    /// Adds an open road (the pit lane) built with `strips` strips across: its outline
    /// (left edge, the end across, the right edge back, the start across) is one seam
    /// and one hole. The ends carry the ribbon's own column vertices. Frames flagged in
    /// `decks` (empty for none) are bridge decks: each stretch on the ground is a hole
    /// and seams of its own, and each deck, with the frame either side, goes to
    /// [`LandSources::decks`] for the land to pass under.
    pub fn add_open_road(&mut self, lane: &Centreline, strips: usize, decks: &[bool]) {
        self.add_open_kerbed(lane, &KerbBands::default(), strips, decks);
    }

    /// Adds an open road as [`Self::add_open_road`] does, with its `kerbs` (measured
    /// along it): the sides of the outline are the kerbs' outer edges where there are
    /// kerbs, as on a circuit (a point-to-point road, T-071). A kerb tapers to nothing
    /// at its ends, so at the road's ends the outer edge is the road edge again and the
    /// road's own columns join the sides.
    pub fn add_open_kerbed(
        &mut self,
        road: &Centreline,
        kerbs: &KerbBands,
        strips: usize,
        decks: &[bool],
    ) {
        // Step 1: the outline's pieces.
        let frames = road.frames();
        let outline = Outline::of(road, kerbs, strips);
        let mut flags = decks.to_vec();
        flags.resize(frames.len(), false);
        // Step 2: each stretch on the ground is a hole and its seams.
        for span in runs(&flags, false) {
            let (ring, seams) = outline.stretch(span);
            self.holes.push(vec![plans(&ring)]);
            self.seams.extend(seams.into_iter().filter(|s| s.len() > 1));
        }
        // Step 3: each deck runs from the frame on the ground before it to the one after.
        let road_end = frames.len().saturating_sub(1);
        for (first, last) in runs(&flags, true) {
            let (from, to) = (first.saturating_sub(1), (last + 1).min(road_end));
            self.decks.push(
                (from..=to)
                    .map(|i| [outline.left[i], outline.right[i]])
                    .collect(),
            );
        }
    }
}

/// The rings round the stretches of `road` that lie on the ground (not on a bridge
/// deck, the frames flagged in `decks`), each with the very vertices the land's holes
/// and seams use. The ground model cuts these out of the areas (T-212, T-213).
#[must_use]
pub fn open_road_rings(road: &Centreline, strips: usize, decks: &[bool]) -> Vec<Vec<GroundVertex>> {
    // Step 1: the outline, and which frames are on the ground.
    let outline = Outline::of(road, &KerbBands::default(), strips);
    let mut flags = decks.to_vec();
    flags.resize(road.frames().len(), false);
    // Step 2: one ring for each stretch on the ground.
    runs(&flags, false)
        .into_iter()
        .map(|span| outline.stretch(span).0)
        .collect()
}

/// The seams along the stretches of `road` that lie on the ground, as the land has
/// them (see [`LandSources::add_open_road`]): the road's own edges, without the
/// chords across a stretch's ends at a deck. The areas cut out of the road's rings
/// share these, and only these, edges with the land.
#[must_use]
pub fn open_road_seams(road: &Centreline, strips: usize, decks: &[bool]) -> Vec<Vec<GroundVertex>> {
    // Step 1: the outline, and which frames are on the ground.
    let outline = Outline::of(road, &KerbBands::default(), strips);
    let mut flags = decks.to_vec();
    flags.resize(road.frames().len(), false);
    // Step 2: the seams of each stretch on the ground.
    runs(&flags, false)
        .into_iter()
        .flat_map(|span| outline.stretch(span).1)
        .filter(|seam| seam.len() > 1)
        .collect()
}

#[cfg(test)]
mod tests;
