//! Unit tests for the parent module.
use std::f64::consts::FRAC_PI_2;

use serde_json::json;

use super::*;

/// Distance between two plan points.
fn gap(a: PlanPoint, b: PlanPoint) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// True when two plan points are the same to within a micrometre.
fn near(a: PlanPoint, b: PlanPoint) -> bool {
    gap(a, b) < 1e-6
}

/// A 100 m by 50 m photo centred at (10, 20), unturned.
fn photo() -> Placement {
    Placement {
        asset_id: "img-a".into(),
        centre_x: 10.0,
        centre_y: 20.0,
        rotation_rad: 0.0,
        width_m: 100.0,
        aspect: 0.5,
        opacity: 0.7,
        locked: false,
        hidden: false,
    }
}

#[test]
fn plan_box_takes_in_every_point() {
    let b = PlanBox::around([(1.0, 5.0), (-3.0, 2.0), (4.0, -1.0)]).unwrap();
    assert_eq!(
        b,
        PlanBox {
            min_x: -3.0,
            min_y: -1.0,
            max_x: 4.0,
            max_y: 5.0
        }
    );
    assert!(PlanBox::around([]).is_none());
    assert!(PlanBox::around([(0.0, 0.0), (f64::NAN, 1.0)]).is_none());
}

#[test]
fn a_new_photo_covers_the_track_both_ways() {
    // A wide track sets the width; a tall one sets it through the aspect.
    let wide = PlanBox {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 400.0,
        max_y: 100.0,
    };
    let p = Placement::starting("img-a", 0.5, Some(wide)).unwrap();
    assert_eq!((p.centre_x, p.centre_y, p.width_m), (200.0, 50.0, 400.0));
    assert_eq!(
        (p.opacity, p.locked, p.hidden),
        (START_OPACITY, false, false)
    );
    let tall = PlanBox {
        max_x: 100.0,
        max_y: 400.0,
        ..wide
    };
    let p = Placement::starting("img-a", 0.5, Some(tall)).unwrap();
    assert_eq!(p.width_m, 800.0);
    // No track: at the origin, the smallest starting width; never wider than the limit.
    let p = Placement::starting("img-a", 1.0, None).unwrap();
    assert_eq!((p.centre_x, p.width_m), (0.0, MIN_START_WIDTH_M));
    let huge = PlanBox { max_x: 1e6, ..wide };
    assert_eq!(
        Placement::starting("img-a", 1.0, Some(huge))
            .unwrap()
            .width_m,
        MAX_WIDTH_M
    );
    // A bad shape is refused.
    for aspect in [0.0, -1.0, f64::NAN] {
        assert_eq!(
            Placement::starting("img-a", aspect, None),
            Err(PhotoError::BadNumber("aspect"))
        );
    }
}

#[test]
fn placements_read_and_write_the_web_apps_names() {
    // The save field uses the web app's camelCase names; missing flags read as false.
    let value = json!({
        "assetId": "img-a", "centreX": 10.0, "centreY": 20.0, "rotationRad": 0.0,
        "widthM": 100.0, "aspect": 0.5, "opacity": 0.7
    });
    let p: Placement = serde_json::from_value(value).unwrap();
    assert_eq!(p, photo());
    let back = serde_json::to_value(&p).unwrap();
    assert_eq!(back["centreX"], json!(10.0));
    assert_eq!(back["locked"], json!(false));
}

#[test]
fn sanitised_drops_what_the_web_app_drops_and_clamps_opacity() {
    assert_eq!(photo().sanitised(), Some(photo()));
    let faint = Placement {
        opacity: 3.0,
        ..photo()
    };
    assert_eq!(faint.sanitised().unwrap().opacity, 1.0);
    let bad = [
        Placement {
            width_m: 0.0,
            ..photo()
        },
        Placement {
            aspect: -1.0,
            ..photo()
        },
        Placement {
            centre_x: f64::INFINITY,
            ..photo()
        },
        Placement {
            asset_id: String::new(),
            ..photo()
        },
    ];
    for p in bad {
        assert!(p.sanitised().is_none());
    }
}

#[test]
fn centre_and_height_follow_the_fields() {
    assert_eq!(photo().centre(), (10.0, 20.0));
    assert_eq!(photo().height_m(), 50.0);
}

#[test]
fn corners_turn_with_the_photo() {
    // Unturned: bottom-left, bottom-right, top-right, top-left.
    let c = photo().corners();
    assert!(near(c[0], (-40.0, -5.0)));
    assert!(near(c[2], (60.0, 45.0)));
    // A quarter turn counter-clockwise swings each corner a quarter round the centre.
    let turned = Placement {
        rotation_rad: FRAC_PI_2,
        ..photo()
    };
    let c = turned.corners();
    assert!(near(c[0], (35.0, -30.0)));
    assert!(near(c[3], (-15.0, -30.0)));
}

#[test]
fn a_move_follows_the_pointer() {
    assert_eq!(photo().moved((0.0, 0.0), (5.0, -2.0)), (15.0, 18.0));
}

#[test]
fn a_turn_swings_about_the_centre_in_tenth_degrees() {
    // From east of the centre to north of it is a quarter turn.
    let r = photo().turned((20.0, 20.0), (10.0, 30.0));
    assert!((r - FRAC_PI_2).abs() < 1e-9);
    // A tiny swing rounds to the nearest tenth of a degree.
    let r = photo().turned((20.0, 20.0), (20.0, 20.0 + 10.0 * 0.0012_f64.to_radians()));
    assert!((r.to_degrees() - 0.0).abs() < 1e-9);
    let r = photo().turned((20.0, 20.0), (20.0, 20.0 + 10.0 * 0.26_f64.to_radians()));
    assert!((r.to_degrees() - 0.3).abs() < 1e-9);
}

#[test]
fn a_scale_follows_the_reach_and_stays_in_range() {
    // Twice as far from the centre: twice as wide.
    assert!((photo().scaled((20.0, 20.0), (30.0, 20.0)) - 200.0).abs() < 1e-9);
    // Squashed to the centre: the narrowest width; flung far: the widest.
    assert_eq!(photo().scaled((20.0, 20.0), (10.0, 20.0)), MIN_WIDTH_M);
    assert_eq!(photo().scaled((20.0, 20.0), (1e9, 20.0)), MAX_WIDTH_M);
    // A drag that starts on the centre cannot divide by zero.
    assert_eq!(photo().scaled((10.0, 20.0), (11.0, 20.0)), MAX_WIDTH_M);
}

#[test]
fn two_marks_scale_the_photo_about_the_first() {
    // Marks 40 m apart on the map that are really 80 m apart: twice the size.
    let a = (0.0, 20.0);
    let b = (40.0, 20.0);
    let p = photo().scaled_by_marks(a, b, 80.0).unwrap();
    assert!((p.width_m - 200.0).abs() < 1e-9);
    // The first mark's feature stays put; the second lands the real distance away.
    let k = p.width_m / photo().width_m;
    let b_after = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
    assert!((gap(a, b_after) - 80.0).abs() < 1e-9);
    assert!(near(p.centre(), (20.0, 20.0)));
    // Everything else is unchanged.
    assert_eq!(
        (p.rotation_rad, p.aspect, &p.asset_id),
        (0.0, 0.5, &photo().asset_id)
    );
}

#[test]
fn two_marks_refuse_bad_input() {
    let p = photo();
    assert_eq!(
        p.scaled_by_marks((0.0, 0.0), (0.1, 0.0), 10.0),
        Err(PhotoError::MarksTooClose)
    );
    for distance in [0.0, -5.0, f64::NAN, MAX_MARK_DISTANCE_M * 2.0] {
        assert_eq!(
            p.scaled_by_marks((0.0, 0.0), (10.0, 0.0), distance),
            Err(PhotoError::BadNumber("distance"))
        );
    }
    assert_eq!(
        p.scaled_by_marks((f64::NAN, 0.0), (10.0, 0.0), 5.0),
        Err(PhotoError::BadNumber("mark"))
    );
    // 10 m that are really 0.1 m would make the photo 1 m wide.
    assert!(matches!(
        p.scaled_by_marks((0.0, 0.0), (10.0, 0.0), 0.1),
        Err(PhotoError::WidthOutOfRange(_))
    ));
}

#[test]
fn the_rights_notice_is_the_wording_matt_gave() {
    // Word for word: the notice is shown exactly as written (T-210).
    assert!(RIGHTS_NOTICE.starts_with("By uploading a photo, you confirm that you own it"));
    assert!(RIGHTS_NOTICE.ends_with("rights of any third party."));
    assert!(RIGHTS_NOTICE.contains("doesn't infringe any copyright, trademark, privacy, or other"));
}
