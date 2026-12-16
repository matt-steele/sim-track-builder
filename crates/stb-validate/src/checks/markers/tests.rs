use super::*;
use crate::testing::{Fixture, mentions, node_mut, remove_node};
use stb_core::kn5::NodeKind;

/// The oval with `edit` applied to the dummy `name`'s matrix.
fn move_dummy(fx: &Fixture, name: &str, edit: impl FnOnce(&mut [f32; 16])) {
    fx.edit_kn5("oval.kn5", |kn5| {
        let NodeKind::Dummy { matrix } = &mut node_mut(&mut kn5.root, name).unwrap().kind else {
            panic!("{name} is not a dummy");
        };
        edit(matrix);
    });
}

#[test]
fn the_exported_oval_passes() {
    // Every marker is present, numbered from 0 and placed on the line.
    assert_eq!(Fixture::oval("oval").run(&Markers), Vec::<String>::new());
}

#[test]
fn missing_required_markers_are_errors() {
    // No grid pole and no start/finish gate end.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        remove_node(&mut kn5.root, "AC_START_0");
        remove_node(&mut kn5.root, "AC_TIME_0_R");
    });
    let found = fx.errors(&Markers);
    assert!(mentions(&found, "missing dummy AC_START_0"));
    assert!(mentions(&found, "timing gate 0 has no AC_TIME_0_R"));
    assert!(mentions(&found, "missing dummy AC_TIME_0_R"));
}

#[test]
fn numbering_gaps_and_duplicates_are_reported() {
    // AC_START_1 removed leaves a gap; a second AC_PIT_0 is a duplicate.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        remove_node(&mut kn5.root, "AC_START_1");
        let copy = node_mut(&mut kn5.root, "AC_PIT_0").unwrap().clone();
        kn5.root.children.push(copy);
    });
    let found = fx.run(&Markers);
    assert!(mentions(
        &found,
        "warning: oval.kn5: AC_START numbers have a gap after 1"
    ));
    assert!(mentions(&found, "dummy AC_PIT_0 appears more than once"));
}

#[test]
fn pit_boxes_must_cover_ui_track_json() {
    // ui_track.json promising more boxes than there are dummies.
    let fx = Fixture::oval("oval");
    let ui = String::from_utf8(fx.read(crate::track::UI_JSON)).unwrap();
    fx.write(crate::track::UI_JSON, ui.replace("\"12\"", "\"30\""));
    let found = fx.errors(&Markers);
    assert!(
        mentions(&found, "declares 30 pit boxes but the model has 12"),
        "{found:?}"
    );
}

#[test]
fn misplaced_grid_slots_are_errors() {
    // Far off the line, buried under it (10 m down from its 0.6 m spawn height), and turned backwards.
    let fx = Fixture::oval("oval");
    move_dummy(&fx, "AC_START_0", |m| m[12] += 500.0);
    move_dummy(&fx, "AC_START_1", |m| m[13] -= 10.0);
    move_dummy(&fx, "AC_HOTLAP_START_0", |m| {
        for v in &mut m[8..11] {
            *v = -*v;
        }
    });
    let found = fx.errors(&Markers);
    assert!(mentions(&found, "AC_START_0 is"), "{found:?}");
    assert!(mentions(&found, "from the AI line (limit 20 m)"));
    assert!(mentions(&found, "AC_START_1 is -9.4 m above the road"));
    assert!(mentions(
        &found,
        "AC_HOTLAP_START_0 does not face the direction of travel"
    ));
}

#[test]
fn misplaced_pits_and_wide_gates_are_errors() {
    // A pit box 100 m away, and a gate end moved a kilometre off.
    let fx = Fixture::oval("oval");
    move_dummy(&fx, "AC_PIT_3", |m| m[14] += 100.0);
    move_dummy(&fx, "AC_TIME_2_L", |m| m[12] += 1000.0);
    let found = fx.errors(&Markers);
    assert!(mentions(&found, "AC_PIT_3 is"), "{found:?}");
    assert!(mentions(&found, "from the AI lines (limit 40 m)"));
    assert!(mentions(&found, "timing gate 2 is"));
}

#[test]
fn a_gate_that_misses_the_line_is_an_error() {
    // Move both ends of gate 1 far along the same side, so the segment stays clear of the loop.
    let fx = Fixture::oval("oval");
    for end in ["AC_TIME_1_L", "AC_TIME_1_R"] {
        move_dummy(&fx, end, |m| {
            m[12] = 5000.0;
        });
    }
    move_dummy(&fx, "AC_TIME_1_R", |m| m[14] += 1.0);
    let found = fx.errors(&Markers);
    assert!(
        mentions(&found, "timing gate 1 does not cross the AI line"),
        "{found:?}"
    );
}

#[test]
fn skips_when_a_model_is_broken() {
    // A broken kn5 is the kn5 check's error, not a list of missing markers.
    let fx = Fixture::oval("oval");
    fx.write("oval.kn5", b"junk");
    assert!(fx.run(&Markers).is_empty());
}

#[test]
fn names_parse_strictly() {
    // Only digits after the prefix; gates need an _L or _R end.
    assert_eq!(numbered("AC_PIT_12", PIT_PREFIX), Some(12));
    assert_eq!(numbered("AC_PIT_", PIT_PREFIX), None);
    assert_eq!(numbered("AC_PIT_1x", PIT_PREFIX), None);
    assert_eq!(numbered("AC_START_0", PIT_PREFIX), None);
    assert_eq!(numbered("AC_PIT_01", PIT_PREFIX), None);
    assert_eq!(numbered("AC_PIT_0", PIT_PREFIX), Some(0));
    assert_eq!(numbered("AC_PIT_10", PIT_PREFIX), Some(10));
    assert!(REQUIRED.contains(&HOTLAP));
    assert!(GATE_PREFIX.starts_with("AC_") && START_PREFIX.starts_with("AC_"));
}

#[test]
fn zero_padded_markers_are_ignored_by_ac() {
    // AC_PIT_01 and AC_TIME_01_L are not read; plain numbers and other names are fine.
    assert!(names::zero_padded("AC_PIT_01"));
    assert!(names::zero_padded("AC_START_00"));
    assert!(names::zero_padded("AC_TIME_01_L"));
    assert!(!names::zero_padded("AC_PIT_10"));
    assert!(!names::zero_padded("AC_TIME_0_R"));
    assert!(!names::zero_padded("AC_TIME_01"));
    assert!(!names::zero_padded("AC_HOTLAP_START_0"));
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        node_mut(&mut kn5.root, "AC_PIT_11").unwrap().name = "AC_PIT_011".into();
    });
    let found = fx.run(&Markers);
    assert!(
        mentions(&found, "warning: oval.kn5: AC_PIT_011 has a leading zero"),
        "{found:?}"
    );
}

#[test]
fn gates_past_two_intermediates_warn() {
    // A fourth gate (AC_TIME_3) is more than AC reads.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        for end in ["L", "R"] {
            let mut copy = node_mut(&mut kn5.root, &format!("AC_TIME_2_{end}"))
                .unwrap()
                .clone();
            copy.name = format!("AC_TIME_3_{end}");
            kn5.root.children.push(copy);
        }
    });
    let found = fx.run(&Markers);
    assert!(
        mentions(&found, "AC reads timing gates 0 to 2 only"),
        "{found:?}"
    );
    assert_eq!(names::MAX_GATE, 2);
}

#[test]
fn a_point_to_point_track_needs_its_ab_gates_across_the_line() {
    // The hillclimb has A-to-B gates and no lap gate, and passes (T-071).
    let fx = Fixture::hillclimb("hillclimb");
    assert_eq!(fx.errors(&Markers), Vec::<String>::new());
    // A missing end is an error.
    fx.edit_kn5("hillclimb.kn5", |k| {
        remove_node(&mut k.root, "AC_AB_FINISH_R");
    });
    assert!(mentions(
        &fx.errors(&Markers),
        "missing dummy AC_AB_FINISH_R"
    ));
    // A gate moved off the road no longer crosses the line.
    let fx = Fixture::hillclimb("hillclimb");
    fx.edit_kn5("hillclimb.kn5", |k| {
        for name in ["AC_AB_START_L", "AC_AB_START_R"] {
            let node = node_mut(&mut k.root, name).unwrap();
            if let stb_core::kn5::NodeKind::Dummy { matrix } = &mut node.kind {
                matrix[12] += 500.0;
            }
        }
    });
    assert!(mentions(&fx.errors(&Markers), "AC_AB_START does not cross"));
}
