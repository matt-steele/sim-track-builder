//! Lap data: the racing line runs forward by distance from 0, gates sit on the lap, and
//! direction vectors are unit length (FORMAT.md: Distance along the lap).

use crate::finding::Finding;
use crate::manifest::{GateKind, Manifest};

/// How far a direction vector's length may be from 1.
const UNIT_TOLERANCE: f64 = 1e-3;

/// Checks the racing line, timing gates, spawn and camera directions.
#[must_use]
pub fn check(manifest: &Manifest) -> Vec<Finding> {
    // Line, then gates, then every direction vector.
    let mut findings = check_line(manifest);
    findings.extend(check_gates(manifest));
    for spawn in &manifest.spawns {
        unit(
            &mut findings,
            &format!("spawns[{:?} {}].forward", spawn.kind, spawn.index).to_lowercase(),
            spawn.forward,
        );
    }
    for camera in &manifest.cameras {
        unit(
            &mut findings,
            &format!("cameras[{}].forward", camera.id),
            camera.forward,
        );
    }
    findings
}

/// Checks that samples start at 0, only go forward, end within the lap and have unit vectors.
#[must_use]
pub fn check_line(manifest: &Manifest) -> Vec<Finding> {
    // Walk the samples once, comparing each with the one before.
    let line = &manifest.racing_line;
    let mut findings = Vec::new();
    if line.samples.first().is_some_and(|s| s.distance_m != 0.0) {
        findings.push(Finding::error(
            "racing_line.samples[0].distance_m",
            "the first sample is at 0",
        ));
    }
    for (index, pair) in line.samples.windows(2).enumerate() {
        if pair[1].distance_m <= pair[0].distance_m {
            findings.push(Finding::error(
                format!("racing_line.samples[{}].distance_m", index + 1),
                "distances only go forward",
            ));
        }
    }
    if line
        .samples
        .last()
        .is_some_and(|s| s.distance_m > manifest.track.length_m)
    {
        findings.push(Finding::error(
            "racing_line.samples",
            "the last sample is past track.length_m",
        ));
    }
    for (index, sample) in line.samples.iter().enumerate() {
        unit(
            &mut findings,
            &format!("racing_line.samples[{index}].forward"),
            sample.forward,
        );
        unit(
            &mut findings,
            &format!("racing_line.samples[{index}].up"),
            sample.up,
        );
    }
    findings
}

/// Checks gate distances and that a lap has a start line.
#[must_use]
pub fn check_gates(manifest: &Manifest) -> Vec<Finding> {
    // Each gate inside [0, length]; one start/finish gate expected.
    let gates = &manifest.timing.gates;
    let length = manifest.track.length_m;
    let mut findings: Vec<Finding> = gates
        .iter()
        .filter(|g| !(0.0..=length).contains(&g.distance_m))
        .map(|g| {
            Finding::error(
                format!("timing.gates[{}].distance_m", g.id),
                format!("must lie in 0 to {length} m"),
            )
        })
        .collect();
    let starts = gates
        .iter()
        .filter(|g| g.kind == GateKind::StartFinish)
        .count();
    if starts != 1 {
        findings.push(Finding::warning(
            "timing.gates",
            format!("expected one start_finish gate, found {starts}"),
        ));
    }
    findings
}

/// Reports a vector whose length is not 1.
fn unit(findings: &mut Vec<Finding>, at: &str, v: [f64; 3]) {
    // Compare the length with 1 within the tolerance.
    let length = v.iter().map(|c| c * c).sum::<f64>().sqrt();
    if (length - 1.0).abs() > UNIT_TOLERANCE {
        findings.push(Finding::error(
            at,
            format!("must be unit length (is {length:.4})"),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{Camera, GateKind};
    use crate::testing::example;

    #[test]
    fn check_passes_the_example_and_checks_spawn_and_camera_directions() {
        let mut manifest = example();
        assert!(check(&manifest).is_empty());
        manifest.spawns[0].forward = [2.0, 0.0, 0.0];
        manifest.cameras.push(Camera {
            id: "tv1".into(),
            position: [0.0; 3],
            forward: [0.0; 3],
            fov_deg: 40.0,
        });
        let at: Vec<String> = check(&manifest).into_iter().map(|f| f.at).collect();
        assert_eq!(at, ["spawns[grid 0].forward", "cameras[tv1].forward"]);
    }

    #[test]
    fn check_line_names_start_order_end_and_vectors() {
        let mut manifest = example();
        let samples = &mut manifest.racing_line.samples;
        samples[0].distance_m = 1.0;
        samples[2].distance_m = 50.0;
        samples[3].distance_m = 450.0;
        samples[1].up = [0.0, 0.5, 0.0];
        let at: Vec<String> = check_line(&manifest).into_iter().map(|f| f.at).collect();
        let expected = [
            "racing_line.samples[0].distance_m",
            "racing_line.samples[2].distance_m",
            "racing_line.samples",
            "racing_line.samples[1].up",
        ];
        assert_eq!(at, expected);
    }

    #[test]
    fn check_gates_wants_gates_on_the_lap_and_one_start() {
        let mut manifest = example();
        manifest.timing.gates[0].distance_m = 401.0;
        manifest.timing.gates[0].kind = GateKind::Sector;
        let findings = check_gates(&manifest);
        assert_eq!(findings[0].at, "timing.gates[start_finish].distance_m");
        assert!(findings[1].message.contains("found 0"));
    }

    #[test]
    fn unit_accepts_unit_vectors_only() {
        let mut findings = Vec::new();
        unit(&mut findings, "a", [0.6, 0.8, 0.0]);
        unit(&mut findings, "b", [0.6, 0.6, 0.0]);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].at, "b");
    }
}
