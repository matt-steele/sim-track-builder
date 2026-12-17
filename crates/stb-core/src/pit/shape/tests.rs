use super::*;

/// A sample at `s` metres heading `heading`, on part `part`.
fn sample(s: f64, heading: f64, part: PitPart) -> PitSample {
    PitSample {
        s,
        pose: Pose {
            x: s,
            y: 0.0,
            heading,
        },
        half_width: 4.0 + s,
        part,
    }
}

/// A two-sample shape from 0 to 10 m with the given headings and warnings.
fn shape(h0: f64, h1: f64, warnings: Vec<PitWarning>) -> PitShape {
    PitShape {
        samples: vec![
            sample(0.0, h0, PitPart::Entry),
            sample(10.0, h1, PitPart::Body),
        ],
        length_m: 10.0,
        body_start_s: 0.0,
        element_starts: vec![0.0],
        body_end_s: 10.0,
        entry_track_s: 0.0,
        exit_track_s: 0.0,
        boxes: Vec::new(),
        limiter: (0.0, 10.0),
        warnings,
        crossings: Vec::new(),
    }
}

#[test]
fn sample_at_blends_and_clamps() {
    let s = shape(0.0, 0.5, Vec::new());
    let mid = s.sample_at(2.5);
    assert_eq!(
        (mid.pose.x, mid.half_width, mid.part),
        (2.5, 6.5, PitPart::Entry)
    );
    assert!((mid.pose.heading - 0.125).abs() < 1e-12);
    assert_eq!(s.sample_at(99.0).part, PitPart::Body);
    assert_eq!(s.sample_at(-5.0).s, 0.0);
}

#[test]
fn sample_at_turns_the_short_way_round() {
    let s = shape(3.0, -3.0, Vec::new());
    let mid = s.sample_at(5.0).pose.heading;
    assert!(mid > 3.0, "{mid}");
}

#[test]
fn sample_at_survives_repeated_distances() {
    let mut s = shape(0.0, 0.0, Vec::new());
    s.samples[1].s = 0.0;
    s.length_m = 0.0;
    assert_eq!(s.sample_at(0.0).pose.x, 0.0);
}

#[test]
fn only_a_lane_without_boxes_cannot_export() {
    let mut boxed = shape(
        0.0,
        0.0,
        vec![PitWarning::BoxesDontFit { fit: 1, wanted: 2 }],
    );
    assert!(!boxed.can_export());
    boxed.boxes.push(PitBox {
        s: 5.0,
        pose: boxed.samples[0].pose,
    });
    assert!(boxed.can_export());
}

#[test]
fn messages_read_as_one_line() {
    let cases = [
        (
            PitWarning::NoRoomToCross {
                end: PitEnd::Entry,
                room_m: 40.2,
                needed_m: 82.5,
                track_s: 1240.0,
                fitting_clearance_m: Some(5.3),
            }
            .to_string(),
            "pit entry crosses the track about 1240 m round the lap with 40 m for a ramp that needs 82 m; lower its Height over the track to 5.3 m, or move its merge",
        ),
        (
            PitWarning::NoRoomToCross {
                end: PitEnd::Exit,
                room_m: 0.0,
                needed_m: 82.5,
                track_s: 10.0,
                fitting_clearance_m: None,
            }
            .to_string(),
            "with 0 m for a ramp that needs 82 m; move its merge",
        ),
        (
            PitWarning::ShallowCrossing {
                end: PitEnd::Exit,
                angle_deg: 15.2,
                track_s: 300.0,
            }
            .to_string(),
            "pit exit crosses the track at only 15 degrees about 300 m round the lap",
        ),
        (
            PitWarning::TightBlend {
                end: PitEnd::Exit,
                radius_m: 8.4,
            }
            .to_string(),
            "pit exit bends as tight as 8 m",
        ),
        (
            PitWarning::TaperShortened {
                end: PitEnd::Entry,
                asked_m: 400.0,
                used_m: 80.0,
            }
            .to_string(),
            "pit entry taper was shortened from 400 m to 80 m: it cannot run past the pit body",
        ),
        (
            PitWarning::ShortStraight {
                straight_m: 48.0,
                lane_m: 180.0,
            }
            .to_string(),
            "pit lane is 180 m long on a straight of only 48 m",
        ),
        (
            PitWarning::BoxesDontFit { fit: 3, wanted: 5 }.to_string(),
            "3 of 5 pit boxes fit",
        ),
        (
            PitShapeError::UnknownElement("e4".to_owned()).to_string(),
            "missing element e4",
        ),
        (
            PitShapeError::Body(LayoutError::BadPlacement).to_string(),
            "pit lane body",
        ),
    ];
    for (text, part) in cases {
        assert!(text.contains(part), "{text}");
    }
    assert_eq!(end_word(PitEnd::Exit), "exit");
}

#[test]
fn a_crossing_without_room_names_its_end_and_blocks_export() {
    let cramped = PitWarning::NoRoomToCross {
        end: PitEnd::Exit,
        room_m: 10.0,
        needed_m: 75.0,
        track_s: 0.0,
        fitting_clearance_m: None,
    };
    let mut s = shape(
        0.0,
        0.0,
        vec![PitWarning::BoxesDontFit { fit: 1, wanted: 2 }, cramped],
    );
    s.boxes.push(PitBox {
        s: 5.0,
        pose: s.samples[0].pose,
    });
    assert_eq!(s.cramped_crossing(), Some(PitEnd::Exit));
    assert!(!s.can_export());
}

#[test]
fn the_no_room_message_is_empty_for_any_other_warning() {
    // `fmt_no_room` is only reached for `NoRoomToCross`; anything else writes nothing.
    struct Text(PitWarning);
    impl std::fmt::Display for Text {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.0.fmt_no_room(f)
        }
    }
    assert_eq!(
        Text(PitWarning::BoxesDontFit { fit: 1, wanted: 2 }).to_string(),
        ""
    );
}
