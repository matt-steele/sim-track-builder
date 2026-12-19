//! Unit tests for scenes with a pit lane.

use super::tests::assets;
use super::*;
use crate::track::{CentrelineSource, OvalSpec};

/// The default oval's spec with a pit lane of `boxes` boxes: a short open lane beside
/// the start, with its boxes along it.
fn with_pit(line: &Centreline, boxes: usize) -> SceneSpec {
    let frames: Vec<Frame> = (0..20)
        .map(|i| {
            let mut f = line.sample_at(f64::from(i));
            f.position = f.point_at(-20.0);
            f
        })
        .collect();
    let pit_line = Centreline::new(frames.clone(), 20.0).unwrap();
    SceneSpec {
        pit: Some(PitScene {
            lane: pit_line,
            boxes: frames[..boxes].to_vec(),
            paint: crate::pit::PitPaint::default(),
            decks: Vec::new(),
            structure: Vec::new(),
            limiter: None,
        }),
        ..SceneSpec::new("oval")
    }
}

#[test]
fn a_pit_lane_adds_pit_road_and_holds_the_boxes() {
    let line = OvalSpec::default().centreline().unwrap();
    let spec = with_pit(&line, 3);
    assert_eq!(spec.box_count(), 3);
    assert_eq!(spec.road_markers().pit_boxes, 1);
    let kn5 = build_scene(&line, &spec, assets()).unwrap();
    let names: Vec<_> = kn5.root.children.iter().map(|n| n.name.as_str()).collect();
    let first_pit = names
        .iter()
        .position(|n| n.contains("PIT") && !n.starts_with("AC_"));
    let after_grass = names.iter().rposition(|n| n.contains("GRASS")).unwrap() + 1;
    assert_eq!(first_pit, Some(after_grass));
    assert!(names[after_grass].starts_with("01PIT"));
    assert_eq!(names.iter().filter(|n| n.starts_with("AC_PIT_")).count(), 3);
    // Without a lane, the count and the straight check use `pit_boxes`.
    let plain = SceneSpec::new("oval");
    assert_eq!(plain.box_count(), plain.pit_boxes);
    assert_eq!(plain.road_markers().pit_boxes, plain.pit_boxes);
}

#[test]
fn a_pit_lane_with_no_boxes_is_refused() {
    let line = OvalSpec::default().centreline().unwrap();
    let result = build_scene(&line, &with_pit(&line, 0), assets());
    assert!(matches!(result, Err(SceneError::BadSlots("pit boxes"))));
}

#[test]
fn a_pit_bridge_adds_its_wall_and_slab_meshes() {
    use crate::math::Vec3;
    use crate::pit::{Beam, Part};
    let line = OvalSpec::default().centreline().unwrap();
    let mut spec = with_pit(&line, 1);
    let section = |x: f64| {
        [
            Vec3::new(x, 1.0, 1.0),
            Vec3::new(x, 1.0, -1.0),
            Vec3::new(x, 0.0, -1.0),
            Vec3::new(x, 0.0, 1.0),
        ]
    };
    let beam = |part| Beam {
        part,
        sections: vec![section(0.0), section(2.0)],
    };
    spec.pit.as_mut().unwrap().structure = vec![beam(Part::Slab), beam(Part::Parapet)];
    let kn5 = build_scene(&line, &spec, assets()).unwrap();
    let names: Vec<_> = kn5.root.children.iter().map(|n| n.name.as_str()).collect();
    assert!(names.contains(&"BRIDGE1"));
    assert!(names.iter().any(|n| n.ends_with("WALL1")));
}
