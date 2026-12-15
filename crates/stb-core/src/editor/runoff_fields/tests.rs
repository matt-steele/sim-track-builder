//! Unit tests for the parent module.
use super::*;
use crate::ground::{RoadRef, SurfaceKind};
use crate::layout::Station;
use crate::pit::Side;

/// A sand area with one point 12 m out, 1.5 m raised.
fn area() -> RunoffArea {
    RunoffArea {
        id: "a1".to_owned(),
        name: "Sand 1".to_owned(),
        surface: SurfaceKind::Sand,
        layer: 1,
        road: RoadRef::Track,
        side: Side::Left,
        start: Station::new("e1", 0.1),
        end: Station::new("e1", 0.4),
        points: vec![BoundaryPoint {
            at: Station::new("e1", 0.2),
            offset_m: 12.0,
            height_offset_m: 1.5,
        }],
    }
}

#[test]
fn an_area_offers_every_surface_with_its_own_selected() {
    let fields = area_fields(&area());
    assert_eq!(fields[0].name, SURFACE_FIELD);
    assert_eq!(fields[0].value, Value::from("sand"));
    let Control::Choice(options) = fields[0].control else {
        panic!("a choice");
    };
    // Every kind is offered, with the label the rest of the editor uses.
    for kind in SurfaceKind::ALL {
        assert!(options.contains(&(kind.name(), kind.label())));
    }
}

#[test]
fn a_point_has_its_offset_and_height() {
    let fields = point_fields(&area().points[0]);
    assert_eq!(fields[0].name, OFFSET_FIELD);
    assert_eq!(fields[0].value, Value::from(12.0));
    assert!(fields[0].open_ended());
    assert_eq!(fields[1].name, HEIGHT_OFFSET_FIELD);
    assert_eq!(fields[1].value, Value::from(1.5));
    let Control::Slider { min, max, .. } = fields[1].control else {
        panic!("a slider");
    };
    assert_eq!((min, max), (-HEIGHT_SLIDER_M, HEIGHT_SLIDER_M));
}

#[test]
fn an_area_shows_its_furthest_point_as_its_width() {
    let mut shaped = area();
    shaped.points.push(BoundaryPoint {
        at: Station::new("e1", 0.3),
        offset_m: 20.0,
        height_offset_m: 0.0,
    });
    let fields = area_fields(&shaped);
    assert_eq!(fields[1].name, WIDTH_FIELD);
    assert_eq!(fields[1].value, Value::from(20.0));
    // The same open-ended slider as a point's distance out.
    assert!(fields[1].open_ended());
    assert_eq!(
        fields[1].control,
        point_fields(&shaped.points[0])[0].control
    );
}
