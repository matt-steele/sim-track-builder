//! Unit tests for the parent module.
use super::*;

/// A structure of `kind` at the origin, 20 by 6 by 8 m.
fn of(kind: StructureKind) -> Structure {
    let mut s = Structure::new("s7", kind, 0.0, 0.0);
    (s.width_m, s.depth_m, s.height_m) = (20.0, 6.0, 8.0);
    s
}

/// The highest point of `beams`.
fn top(beams: &[Beam]) -> f64 {
    beams
        .iter()
        .flat_map(|b| b.sections.iter().flatten())
        .map(|p| p.y)
        .fold(f64::MIN, f64::max)
}

#[test]
fn each_kind_has_the_boxes_its_names_count() {
    for kind in StructureKind::ALL {
        let s = of(kind);
        assert_eq!(
            structure_beams(&s, 0.0).len(),
            structure_mesh_names(&s).len()
        );
    }
    assert_eq!(
        structure_beams(&of(StructureKind::Grandstand), 0.0).len(),
        GRANDSTAND_TIERS
    );
    assert_eq!(structure_beams(&of(StructureKind::Gantry), 0.0).len(), 3);
}

#[test]
fn mesh_names_carry_the_kind_tag_and_no_physics_number() {
    let names = structure_mesh_names(&of(StructureKind::Gantry));
    assert_eq!(names[0], "STRUCT_gantry_s7_1");
    assert!(
        names
            .iter()
            .all(|n| !n.starts_with(|c: char| c.is_ascii_digit()))
    );
}

#[test]
fn a_structure_stands_at_its_height_on_its_base() {
    for kind in StructureKind::ALL {
        let beams = structure_beams(&of(kind), 100.0);
        assert!((top(&beams) - 108.0).abs() < 1e-9, "{kind:?}");
        assert!(
            beams
                .iter()
                .all(|b| b.sections.len() == 2 && !b.part.collides())
        );
    }
}

#[test]
fn a_grandstand_steps_up_away_from_the_front() {
    let beams = structure_beams(&of(StructureKind::Grandstand), 0.0);
    let heights: Vec<f64> = beams.iter().map(|b| top(std::slice::from_ref(b))).collect();
    assert!(heights.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn a_gantry_clears_the_road_between_its_posts() {
    let beams = structure_beams(&of(StructureKind::Gantry), 0.0);
    // The beam is the third box; its underside is one beam thickness below the top.
    let bottom = beams[2]
        .sections
        .iter()
        .flatten()
        .map(|p| p.y)
        .fold(f64::MAX, f64::min);
    assert!((bottom - (8.0 - GANTRY_BEAM_M)).abs() < 1e-9);
}

#[test]
fn a_small_gantry_keeps_posts_and_beam_inside_its_size() {
    let mut s = of(StructureKind::Gantry);
    (s.width_m, s.height_m) = (2.0, 1.0);
    let beams = structure_beams(&s, 0.0);
    assert!((top(&beams) - 1.0).abs() < 1e-9);
}

#[test]
fn the_box_count_matches_the_boxes_every_kind_is_built_from() {
    for kind in StructureKind::ALL {
        assert_eq!(box_count(kind), local_boxes(&of(kind)).len(), "{kind:?}");
    }
}

#[test]
fn the_low_variant_is_one_box_round_the_whole_structure() {
    let s = of(StructureKind::Grandstand);
    let low = structure_beams_lod(&s, 0.0, Lod::Low);
    assert_eq!(low.len(), 1);
    assert!((top(&low) - 8.0).abs() < 1e-9);
    assert_eq!(
        structure_beams_lod(&s, 0.0, Lod::High),
        structure_beams(&s, 0.0)
    );
}

#[test]
fn the_low_variant_has_its_own_mesh_name() {
    let s = of(StructureKind::Grandstand);
    assert_eq!(
        structure_mesh_names_lod(&s, Lod::Low),
        ["STRUCT_grandstand_s7_lod1_1"]
    );
    assert_eq!(
        structure_mesh_names_lod(&s, Lod::High).len(),
        GRANDSTAND_TIERS
    );
}
