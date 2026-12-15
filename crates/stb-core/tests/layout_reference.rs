//! Checks the Rust layout port against geometry from the web app's builder,
//! written by `src/core/geometry/rust-reference.test.ts` (presets plus three test tracks).

#![allow(clippy::float_cmp)]

use serde::Deserialize;
use serde_json::{Value, json};
use stb_core::layout::{TrackSpec, build_layout, migrate_chicanes};

/// One reference track: its spec and every 40th sample `[s, x, y, heading, half width]`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reference {
    name: String,
    track: Value,
    length_m: f64,
    closed: bool,
    samples: Vec<[f64; 5]>,
}

/// Sample stride used when the fixture was written.
const STRIDE: usize = 40;
/// Largest difference allowed in metres or radians.
const TOLERANCE: f64 = 1e-6;
/// Largest difference allowed for a track whose chicanes were converted to corners and
/// straights on load (U-37): the same road, integrated in different pieces, metres or radians.
const MIGRATED_TOLERANCE: f64 = 1e-4;

/// The track a reference describes, as this app reads it, and whether a chicane was converted.
fn read_track(track: &Value) -> (TrackSpec, bool) {
    let mut save = json!({ "track": track });
    let migrated = !migrate_chicanes(&mut save).is_empty();
    (
        serde_json::from_value(save["track"].clone()).unwrap(),
        migrated,
    )
}

#[test]
fn matches_the_web_app_geometry() {
    let text = include_str!("fixtures/layout-reference.json");
    let references: Vec<Reference> = serde_json::from_str(text).unwrap();
    assert!(references.len() >= 10);
    for r in references {
        let (track, migrated) = read_track(&r.track);
        let tolerance = if migrated {
            MIGRATED_TOLERANCE
        } else {
            TOLERANCE
        };
        let layout = build_layout(&track).unwrap();
        assert!(
            (layout.length_m - r.length_m).abs() < tolerance,
            "{} length",
            r.name
        );
        assert_eq!(layout.closed, r.closed, "{} closed", r.name);
        let last = layout.samples.len() - 1;
        let picked = (0..=last).filter(|i| i % STRIDE == 0 || *i == last);
        for (i, want) in picked.zip(&r.samples) {
            let p = &layout.samples[i];
            let got = [p.s, p.pose.x, p.pose.y, p.pose.heading, p.half_width];
            for (g, w) in got.iter().zip(want) {
                assert!(
                    (g - w).abs() < tolerance,
                    "{} sample {i}: {got:?} vs {want:?}",
                    r.name
                );
            }
        }
    }
}
