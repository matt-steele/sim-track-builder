//! Unit tests for an open road's seams, holes and decks.

use super::*;
use crate::math::Vec3;
use crate::track::Frame;

/// A straight open road of `frames` frames 10 m apart, 10 m wide, heading east.
fn straight(frames: usize) -> Centreline {
    let frames: Vec<Frame> = (0..frames)
        .map(|i| {
            let x = i as f64 * 10.0;
            Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect();
    let length = frames.last().map_or(0.0, |f| f.distance) + 1.0;
    Centreline::new(frames, length).unwrap()
}

#[test]
fn runs_are_found_with_their_first_and_last_index() {
    let flags = [false, true, true, false, false, true];
    assert_eq!(runs(&flags, true), vec![(1, 2), (5, 5)]);
    assert_eq!(runs(&flags, false), vec![(0, 0), (3, 4)]);
    assert!(runs(&[], true).is_empty());
}

#[test]
fn with_no_deck_the_road_is_one_closed_ring() {
    let mut sources = LandSources::default();
    sources.add_open_road(&straight(11), 4, &[]);
    assert_eq!((sources.holes.len(), sources.seams.len()), (1, 1));
    assert!(sources.decks.is_empty());
    let seam = &sources.seams[0];
    assert_eq!(seam.len(), sources.holes[0][0].len() + 1);
    assert_eq!(seam.first(), seam.last());
}

#[test]
fn a_deck_splits_the_road_into_two_stretches_on_the_ground() {
    // Frames 4 to 6 of 11 are a deck.
    let mut flags = vec![false; 11];
    flags[4..=6].fill(true);
    let mut sources = LandSources::default();
    sources.add_open_road(&straight(11), 4, &flags);
    // Each stretch is a hole of its edges and its end's three columns.
    assert_eq!(sources.holes.len(), 2);
    assert_eq!(sources.holes[0][0].len(), 4 + 4 + 3);
    assert_eq!(sources.holes[1][0].len(), 4 + 4 + 3);
    // Each stretch's seam runs round its capped end and stops at the deck: open, not closed.
    assert_eq!(sources.seams.len(), 2);
    let first = &sources.seams[0];
    assert_eq!(first.len(), 11);
    assert_eq!((first[0].x, first[0].y), (30.0, -5.0));
    assert_eq!((first[10].x, first[10].y), (30.0, 5.0));
    let second = &sources.seams[1];
    assert_eq!((second[0].x, second[0].y), (70.0, 5.0));
    // The deck runs from the frame before it to the frame after, left and right.
    assert_eq!(sources.decks.len(), 1);
    let deck = &sources.decks[0];
    assert_eq!(deck.len(), 5);
    assert_eq!(
        (deck[0][0].x, deck[0][0].y, deck[0][1].y),
        (30.0, 5.0, -5.0)
    );
    assert_eq!(deck[4][0].x, 70.0);
}

#[test]
fn a_stretch_between_two_decks_has_its_two_edges_as_seams() {
    let outline = Outline {
        left: outer_edge(straight(5).frames(), &KerbBands::default(), true),
        right: outer_edge(straight(5).frames(), &KerbBands::default(), false),
        end: Vec::new(),
        start: Vec::new(),
    };
    let (ring, seams) = outline.stretch((1, 3));
    assert_eq!(ring.len(), 6);
    assert_eq!(seams.len(), 2);
    assert_eq!((seams[0][0].x, seams[1][0].x), (10.0, 30.0));
}
