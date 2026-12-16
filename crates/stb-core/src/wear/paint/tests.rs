//! Unit tests for painting the wear band into the atlas.

use super::*;
use crate::wear::seams::SeamPlan;
use crate::wear::{Layers, Mark, PROFILE_STEP_M, WearProfile};

/// A profile of a `length_m` lap with the line `line_m` across and cornering wear of
/// `strength` with a 1 m spread.
fn steady(length_m: f64, line_m: f64, strength: f64) -> WearProfile {
    let steps = (length_m / PROFILE_STEP_M).ceil() as usize;
    let layers = Layers {
        corner: strength,
        corner_spread_m: 1.0,
        brake: 0.0,
        brake_spread_m: 2.0,
        tail_m: 0.0,
        inside: 0.0,
        throttle: 0.0,
        throttle_spread_m: 1.5,
    };
    WearProfile {
        length_m,
        lateral_m: vec![line_m; steps],
        layers: vec![layers; steps],
        marks: Vec::new(),
    }
}

/// The red byte of the texel that UV `uv` falls in.
fn red_at(image: &Image, uv: [f32; 2]) -> u8 {
    let side = image.width() as usize;
    let (x, y) = (
        (uv[0] * side as f32) as usize,
        (uv[1] * side as f32) as usize,
    );
    image.rgba()[(y * side + x) * 4]
}

#[test]
fn the_macro_is_four_times_the_export_side_in_whole_blocks() {
    assert_eq!(macro_side(512), 2048);
    assert_eq!(macro_side(4096), MAX_MACRO_SIDE);
    assert_eq!(macro_side(3), 12);
    assert_eq!(macro_side(u32::MAX), MAX_MACRO_SIDE);
}

#[test]
fn the_wear_lands_where_the_road_uvs_read_it() {
    // A 256 m atlas for a 10 m road at a quarter metre a texel; a 400 m lap fills two
    // pieces, the line 2 m left of centre.
    let atlas = RoadAtlas::new(256.0, 10.0, 4.0).unwrap();
    let image = paint_wear(
        &steady(400.0, 2.0, 1.0),
        &atlas,
        1024,
        &SeamPlan::open(),
        None,
    );
    let darkest = (f64::from(u8::MAX) * (1.0 - DARKEST)).round() as u8;
    for along in [10.0, 150.0, 300.0] {
        let piece = (along / atlas.piece_m) as usize;
        assert!(
            red_at(&image, atlas.uv(along, 2.0, piece)) <= darkest + 2,
            "{along}"
        );
        assert_eq!(red_at(&image, atlas.uv(along, -3.0, piece)), u8::MAX);
    }
    // The column past the lap's pieces (where the pit lane goes) stays neutral, alpha too.
    let pit = atlas.pieces_for(400.0);
    assert_eq!(
        red_at(
            &image,
            atlas.uv(pit as f64 * atlas.piece_m + 10.0, 2.0, pit)
        ),
        u8::MAX
    );
    assert!(image.rgba().chunks(4).all(|p| p[3] == u8::MAX));
}

#[test]
fn weaker_wear_is_lighter_and_no_profile_paints_nothing() {
    let atlas = RoadAtlas::new(256.0, 10.0, 4.0).unwrap();
    let strong = paint_wear(
        &steady(200.0, 0.0, 1.0),
        &atlas,
        256,
        &SeamPlan::open(),
        None,
    );
    let faint = paint_wear(
        &steady(200.0, 0.0, 0.25),
        &atlas,
        256,
        &SeamPlan::open(),
        None,
    );
    let uv = atlas.uv(50.0, 0.0, 0);
    assert!(red_at(&faint, uv) > red_at(&strong, uv));
    let empty = WearProfile::new(&[], 200.0);
    let blank = paint_wear(&empty, &atlas, 64, &SeamPlan::open(), None);
    assert!(blank.rgba().iter().all(|&b| b == u8::MAX));
}

#[test]
fn a_mark_darkens_its_streak_over_the_layers_and_only_there() {
    // A clean 200 m lap with one 20 m streak, 1 m wide, 1 m right of centre, alpha 0.3.
    let atlas = RoadAtlas::new(256.0, 10.0, 4.0).unwrap();
    let mut profile = steady(200.0, 0.0, 0.0);
    profile.marks = vec![Mark {
        along_m: 50.0,
        length_m: 20.0,
        lateral_m: -1.0,
        drift_m: 0.0,
        width_m: 1.0,
        alpha: 0.3,
    }];
    let image = paint_wear(&profile, &atlas, 1024, &SeamPlan::open(), None);
    let streak = red_at(&image, atlas.uv(51.0, -1.0, 0));
    assert!(
        (i32::from(streak) - (255.0 * 0.7_f64).round() as i32).abs() <= 8,
        "{streak}"
    );
    assert_eq!(red_at(&image, atlas.uv(51.0, 2.0, 0)), u8::MAX, "beside it");
    assert_eq!(
        red_at(&image, atlas.uv(80.0, -1.0, 0)),
        u8::MAX,
        "past its end"
    );
}

#[test]
fn a_seam_crosses_the_whole_road_square_to_its_edge() {
    // No wear at all (strength 0), so any dark texel is a seam. At each of the first
    // seams, every place across the road is darkened by the same amount; between
    // seams the road is untouched.
    let atlas = RoadAtlas::new(256.0, 10.0, 4.0).unwrap();
    let image = paint_wear(
        &steady(200.0, 0.0, 0.0),
        &atlas,
        1024,
        &SeamPlan::open(),
        None,
    );
    // A texel's centre is up to half a texel off the seam, so it is a little lighter than
    // the seam's own darkest.
    let darkest = (f64::from(u8::MAX) * (1.0 - crate::wear::SEAM_DARKNESS)).round() as u8;
    for index in 1..4 {
        let along = SeamPlan::open().at(index);
        for across in [-4.0, -1.0, 0.0, 2.5, 4.5] {
            let shade = red_at(&image, atlas.uv(along, across, 0));
            assert!(shade <= darkest + 30, "seam {index} at {across}: {shade}");
            assert!(shade < u8::MAX, "seam {index} at {across}");
        }
        let between = f64::midpoint(along, SeamPlan::open().at(index + 1));
        assert_eq!(red_at(&image, atlas.uv(between, 0.0, 0)), u8::MAX);
    }
}

#[test]
fn a_lap_has_a_seam_either_side_of_the_start_line() {
    // A 200 m lap holds 8 seams, 25 m apart on the grid, wrapping at the start line:
    // the seam a lap back (seam -1) shows at the end of the lap's column.
    let atlas = RoadAtlas::new(256.0, 10.0, 4.0).unwrap();
    let plan = SeamPlan::closed(200.0);
    let image = paint_wear(&steady(200.0, 0.0, 0.0), &atlas, 1024, &plan, None);
    for index in [-1, 0, 1, 7] {
        let along = plan.at(index).rem_euclid(200.0);
        let shade = red_at(&image, atlas.uv(along, 1.0, 0));
        assert!(shade < u8::MAX, "seam {index} at {along}: {shade}");
    }
}

#[test]
fn the_pit_lane_has_seams_square_across_it_and_nothing_else() {
    // A 100 m lap in one piece, the pit lane's 80 m run on the next piece.
    let atlas = RoadAtlas::new(256.0, 10.0, 4.0).unwrap();
    let offset = atlas.next_offset(100.0);
    let pit = PitRun {
        offset_m: offset,
        length_m: 80.0,
    };
    let plan = SeamPlan::open();
    let image = paint_wear(
        &steady(100.0, 0.0, 0.0),
        &atlas,
        1024,
        &SeamPlan::closed(100.0),
        Some(pit),
    );
    let piece = atlas.pieces_for(100.0);
    for index in 1..3 {
        // The same shade at every place across the lane, at each of its seams.
        let along = offset + plan.at(index);
        let shades: Vec<u8> = [-4.0, 0.0, 3.5]
            .iter()
            .map(|&across| red_at(&image, atlas.uv(along, across, piece)))
            .collect();
        assert!(
            shades[0] < u8::MAX && shades.windows(2).all(|w| w[0] == w[1]),
            "{shades:?}"
        );
        // And clean between two seams.
        let between = offset + f64::midpoint(plan.at(index), plan.at(index + 1));
        assert_eq!(red_at(&image, atlas.uv(between, 0.0, piece)), u8::MAX);
    }
}

#[test]
fn a_pit_lane_sharing_the_laps_columns_leaves_them_as_painted() {
    // A one-column atlas: the lane's piece would reuse the lap's column, so it paints nothing.
    let atlas = RoadAtlas::new(40.0, 20.0, 4.0).unwrap();
    assert_eq!(atlas.columns, 1);
    let pit = PitRun {
        offset_m: atlas.next_offset(10.0),
        length_m: 20.0,
    };
    let lap = steady(10.0, 0.0, 0.0);
    let plain = paint_wear(&lap, &atlas, 256, &SeamPlan::open(), None);
    let with_pit = paint_wear(&lap, &atlas, 256, &SeamPlan::open(), Some(pit));
    assert_eq!(plain, with_pit);
}
