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
    session_files(&line(), spec)
        .unwrap()
        .into_iter()
        .map(|f| f.path)
        .collect()
}

#[test]
fn a_plain_track_gets_only_its_checkpoints() {
    let spec = ExportSpec::new("oval");
    assert_eq!(paths(&spec), [OVERLAYS_INI]);
    let files = session_files(&line(), &spec).unwrap();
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
    assert_eq!(paths(&spec), [OVERLAYS_INI, PIT_LANE, SECTIONS_INI]);
}
