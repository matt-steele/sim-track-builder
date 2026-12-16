//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;
use crate::track::Frame;

/// A 1024 m atlas for a road up to 12 m wide, with 4 m tiles.
fn atlas() -> RoadAtlas {
    RoadAtlas::new(1024.0, 12.0, 4.0).unwrap()
}

#[test]
fn an_atlas_column_holds_the_road_and_gutters_in_whole_tile_pairs() {
    // 12 m + 2 × 2 m gutters is 16 m: exactly two pairs of 4 m tiles.
    let a = atlas();
    assert_eq!(a.column_m, 16.0);
    assert_eq!(a.columns, 64);
    // A piece leaves one tile and the overrun.
    assert_eq!(a.piece_m, 1024.0 - 4.0 - OVERRUN_M);
    // A 13 m road needs 17 m, so it rounds up to three pairs (24 m).
    assert_eq!(RoadAtlas::new(1024.0, 13.0, 4.0).unwrap().column_m, 24.0);
    assert_eq!(GUTTER_M, 2.0);
}

#[test]
fn an_atlas_needs_usable_sizes_that_fit() {
    // Non-positive or non-finite sizes, a road wider than the square, or a square
    // smaller than a tile and the overrun give no layout.
    for (size, widest, tile) in [
        (0.0, 12.0, 4.0),
        (1024.0, -1.0, 4.0),
        (1024.0, 12.0, f64::NAN),
        (1024.0, f64::INFINITY, 4.0),
        (8.0, 12.0, 4.0),
        (20.0, 1.0, 4.0),
    ] {
        assert!(
            RoadAtlas::new(size, widest, tile).is_none(),
            "{size} {widest} {tile}"
        );
    }
}

#[test]
fn runs_start_on_whole_pieces_and_count_their_pieces() {
    // A second run starts on the piece after the first run ends.
    let a = atlas();
    assert_eq!(a.next_offset(0.0), 0.0);
    assert_eq!(a.next_offset(1.0), a.piece_m);
    assert_eq!(a.next_offset(a.piece_m), a.piece_m);
    assert_eq!(a.next_offset(2.5 * a.piece_m), 3.0 * a.piece_m);
    assert_eq!(a.pieces_for(0.0), 0);
    assert_eq!(a.pieces_for(a.piece_m + 1.0), 2);
}

#[test]
fn atlas_uvs_place_each_piece_in_its_own_column() {
    // Piece 0's centreline runs down the middle of column 0, from V 0.
    let a = atlas();
    assert_eq!(a.uv(0.0, 0.0, 0), [8.0 / 1024.0, 0.0]);
    assert_eq!(a.uv(512.0, -6.0, 0), [2.0 / 1024.0, 0.5]);
    // Piece 1 starts on the tile at or before its first metre, in column 1.
    let start = (a.piece_m / 4.0).floor() * 4.0;
    let [u, v] = a.uv(a.piece_m, 0.0, 1);
    assert_eq!(u, 24.0 / 1024.0);
    assert!((f64::from(v) - (a.piece_m - start) / 1024.0).abs() < 1e-6);
    // A road longer than the image wraps back to the first column.
    assert_eq!(a.uv(0.0, 0.0, a.columns)[0], a.uv(0.0, 0.0, 0)[0]);
}

#[test]
fn an_atlas_run_offsets_its_pieces_and_uvs() {
    // A run that starts on the second piece reads the atlas from there.
    let a = atlas();
    let run = AtlasRun {
        atlas: &a,
        offset_m: a.piece_m,
    };
    assert_eq!(run.piece(0.0), 1);
    assert_eq!(run.piece(a.piece_m), 2);
    assert_eq!(
        AtlasRun {
            atlas: &a,
            offset_m: 0.0
        }
        .piece(-5.0),
        0
    );
    let f = Frame::flat(Vec3::default(), Vec3::new(1.0, 0.0, 0.0), 0.0, 5.0, 5.0);
    let p = UvPoint {
        frame: &f,
        lateral: 2.0,
        low: -5.0,
        along: 10.0,
        position: Vec3::default(),
    };
    assert_eq!(run.uv(&p, 1), a.uv(a.piece_m + 10.0, 2.0, 1));
}
