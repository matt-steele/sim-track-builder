//! Checks the Rust layout port against geometry from the web app's builder,
//! written by `src/core/geometry/rust-reference.test.ts` (presets plus three test tracks).

#![allow(clippy::float_cmp)]

use serde::Deserialize;
use stb_core::layout::{TrackSpec, build_layout};

/// One reference track: its spec and every 40th sample `[s, x, y, heading, half width]`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reference {
    name: String,
    track: TrackSpec,
    length_m: f64,
    closed: bool,
    samples: Vec<[f64; 5]>,
}

/// Sample stride used when the fixture was written.
const STRIDE: usize = 40;
/// Largest difference allowed in metres or radians.
const TOLERANCE: f64 = 1e-6;

#[test]
fn matches_the_web_app_geometry() {
    let text = include_str!("fixtures/layout-reference.json");
    let references: Vec<Reference> = serde_json::from_str(text).unwrap();
    assert!(references.len() >= 10);
    for r in references {
        let layout = build_layout(&r.track).unwrap();
        assert!(
            (layout.length_m - r.length_m).abs() < TOLERANCE,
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
                    (g - w).abs() < TOLERANCE,
                    "{} sample {i}: {got:?} vs {want:?}",
                    r.name
                );
            }
        }
    }
}
