//! Unit tests for the session files.

use super::*;
use crate::acdata::{LapSection, SpeedLimit};
use crate::export::files::PitAi;
use crate::track::{CentrelineSource, OvalSpec};

/// The default oval.
fn line() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// The paths of the files written for `spec`.
fn paths(spec: &ExportSpec) -> Vec<String> {
    session_files(&line(), &line(), spec)
        .unwrap()
        .into_iter()
        .map(|f| f.path)
        .collect()
}

#[test]
fn a_plain_track_gets_its_checkpoints_and_ideal_line() {
    let spec = ExportSpec::new("oval");
    assert_eq!(paths(&spec), [OVERLAYS_INI, IDEAL_LINE]);
    let files = session_files(&line(), &line(), &spec).unwrap();
    let text = String::from_utf8(files[0].bytes.clone()).unwrap();
    assert!(text.contains("OVERLAYS_COUNT=3"));
}

#[test]
fn a_pit_lane_and_named_corners_add_their_files() {
    let mut spec = ExportSpec::new("oval");
    let frames = line().frames()[..20].to_vec();
    spec.pit_ai = Some(PitAi {
        path: frames,
        limit: SpeedLimit {
            from_m: 0.0,
            to_m: 10.0,
            speed: 22.0,
        },
    });
    spec.sections = vec![LapSection {
        start: 0.1,
        end: 0.2,
        text: "One".to_owned(),
    }];
    assert_eq!(
        paths(&spec),
        [OVERLAYS_INI, IDEAL_LINE, PIT_LANE, SECTIONS_INI]
    );
}

/// The x of the first and last records of an `ideal_line.ai`, and its point count.
fn ideal_span(bytes: &[u8]) -> (f32, f32, usize) {
    let count = i32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let x = |i: usize| f32::from_le_bytes(bytes[12 + i * 64..16 + i * 64].try_into().unwrap());
    (x(0), x(count - 1), count)
}

#[test]
fn a_point_to_point_ideal_line_runs_from_start_gate_to_finish_gate() {
    use crate::math::Vec3;
    use crate::scene::RoadEnds;
    use crate::track::Frame;
    // An open straight road along +x, 400 m, gates at 100 m and 300 m.
    let frames = (0..=400)
        .map(|x| {
            let at = f64::from(x);
            Frame::flat(
                Vec3::new(at, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                at,
                5.0,
                5.0,
            )
        })
        .collect();
    let road = Centreline::open(frames).unwrap();
    let mut spec = ExportSpec::new("hill");
    spec.scene.ends = Some(RoadEnds {
        start_m: 100.0,
        finish_m: 300.0,
    });
    let file = ideal_line_file(&road, &road, &spec, Vec3::new(100.0, 0.0, 0.0)).unwrap();
    let (first, last, _) = ideal_span(&file.bytes);
    assert!((first - 100.0).abs() <= 1.0, "{first}");
    assert!((last - 300.0).abs() <= 1.0, "{last}");
}

#[test]
fn a_lap_ideal_line_goes_once_round_from_the_first_checkpoint() {
    let spec = ExportSpec::new("oval");
    let start = time_attack_checkpoints(&line(), &spec.scene)[0].position;
    let file = ideal_line_file(&line(), &line(), &spec, start).unwrap();
    let (first, _, count) = ideal_span(&file.bytes);
    let all = racing_line_points(&line(), &spec.ai).unwrap();
    assert_eq!(count, all.len());
    assert!(
        (f64::from(first) - start.x).abs() <= spec.ai.spacing_m,
        "{first}"
    );
}
