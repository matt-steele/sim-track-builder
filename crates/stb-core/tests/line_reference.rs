//! Checks the Rust racing line port against lines from the web app's generator,
//! written by `src/core/line/rust-reference.test.ts` (presets plus hand-built cases with edits).

use serde::Deserialize;
use serde_json::Value;
use stb_core::layout::{TrackSpec, build_layout};
use stb_core::line::{
    AddedPoint, HandleEdits, HandleKind, LineGenerator, LineInput, WidestArcLine,
};

/// One expected handle, as the web app reports it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Handle {
    id: String,
    kind: HandleKind,
    corner_index: Option<usize>,
    complex_index: Option<usize>,
    track_s: f64,
    offset_m: f64,
    default_track_s: f64,
    min_track_s: f64,
    max_track_s: f64,
    edited: bool,
    added: bool,
}

/// One reference case: its input, and the line it gave.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reference {
    name: String,
    track: Value,
    edge_margin_m: f64,
    #[serde(default)]
    edits: HandleEdits,
    #[serde(default)]
    added: Vec<AddedPoint>,
    length_m: f64,
    point_count: usize,
    handles: Vec<Handle>,
    /// Every 20th point `[s, x, y, track s, offset, heading, curvature]`, and the last.
    points: Vec<[f64; 7]>,
}

/// Point stride used when the fixture was written.
const STRIDE: usize = 20;
/// Largest difference allowed in metres or radians.
const TOLERANCE: f64 = 1e-6;
/// Largest difference allowed in curvature, 1/m (a second derivative, so less exact).
const CURVATURE_TOLERANCE: f64 = 1e-5;

/// True when a reference's track holds a chicane element, which this app no longer has.
fn has_chicane(track: &Value) -> bool {
    let elements = track["elements"].as_array().map_or(&[][..], Vec::as_slice);
    elements.iter().any(|e| e["kind"] == "chicane")
}

/// Asserts two numbers agree within `tolerance`.
fn close(got: f64, want: f64, tolerance: f64, what: &str) {
    assert!((got - want).abs() < tolerance, "{what}: {got} vs {want}");
}

/// Checks one case's handles.
fn check_handles(r: &Reference, got: &[stb_core::line::LineHandle]) {
    assert_eq!(got.len(), r.handles.len(), "{} handle count", r.name);
    for (g, w) in got.iter().zip(&r.handles) {
        let what = format!("{} handle {}", r.name, w.id);
        assert_eq!(
            (
                &g.id,
                g.kind,
                g.corner_index,
                g.complex_index,
                g.edited,
                g.added
            ),
            (
                &w.id,
                w.kind,
                w.corner_index,
                w.complex_index,
                w.edited,
                w.added
            ),
            "{what}"
        );
        close(g.track_s, w.track_s, TOLERANCE, &what);
        close(g.offset_m, w.offset_m, TOLERANCE, &what);
        close(g.default_track_s, w.default_track_s, TOLERANCE, &what);
        close(g.min_track_s, w.min_track_s, TOLERANCE, &what);
        close(g.max_track_s, w.max_track_s, TOLERANCE, &what);
    }
}

#[test]
fn matches_the_web_app_line() {
    let text = include_str!("fixtures/line-reference.json");
    let references: Vec<Reference> = serde_json::from_str(text).unwrap();
    // The web app's generator treats a chicane element as one unit; this app no longer has the
    // element (U-37), so cases that use one have nothing to compare against.
    let comparable: Vec<&Reference> = references
        .iter()
        .filter(|r| !has_chicane(&r.track))
        .collect();
    assert!(comparable.len() >= 10);
    for r in comparable {
        // Step 1: build the same line.
        let track: TrackSpec = serde_json::from_value(r.track.clone()).unwrap();
        let layout = build_layout(&track).unwrap();
        let line = WidestArcLine.compute(&LineInput {
            layout: &layout,
            edge_margin_m: r.edge_margin_m,
            edits: &r.edits,
            added: &r.added,
        });
        // Step 2: compare the length, the handles and every sampled point.
        close(
            line.length_m,
            r.length_m,
            TOLERANCE,
            &format!("{} length", r.name),
        );
        assert_eq!(line.points.len(), r.point_count, "{} point count", r.name);
        check_handles(r, &line.handles);
        let last = line.points.len() - 1;
        let picked = (0..=last).filter(|i| i % STRIDE == 0 || *i == last);
        for (i, want) in picked.zip(&r.points) {
            let p = &line.points[i];
            let got = [p.s, p.x, p.y, p.track_s, p.offset_m, p.heading, p.curvature];
            for (k, (g, w)) in got.iter().zip(want).enumerate() {
                let tolerance = if k == 6 {
                    CURVATURE_TOLERANCE
                } else {
                    TOLERANCE
                };
                close(
                    *g,
                    *w,
                    tolerance,
                    &format!("{} point {i} value {k}", r.name),
                );
            }
        }
    }
}
