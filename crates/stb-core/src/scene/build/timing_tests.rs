//! Unit tests for the timing gates in a built scene (T-024).

use super::*;
use crate::kn5::{NodeKind, Texture};
use crate::math::Vec3;
use crate::timing::TimingError;
use crate::track::{CentrelineSource, OvalSpec};

/// Two tiny stand-in textures.
fn assets() -> SceneAssets {
    let tex = |name: &str| Texture {
        kind: 1,
        name: name.into(),
        data: vec![0; 8],
    };
    SceneAssets {
        road: tex("road.dds"),
        grass: tex("grass.dds"),
        areas: None,
        kerb: None,
    }
}

/// The default oval built with sector lines at `fractions` of the lap.
fn built(fractions: &[f64]) -> Result<Kn5, SceneError> {
    let line = OvalSpec::default().centreline().unwrap();
    let mut spec = SceneSpec::new("oval");
    spec.sector_fractions = fractions.to_vec();
    build_scene(&line, &spec, assets())
}

/// The names of the timing gate dummies in `kn5`, in order.
fn gate_names(kn5: &Kn5) -> Vec<&str> {
    kn5.root
        .children
        .iter()
        .map(|n| n.name.as_str())
        .filter(|n| n.starts_with("AC_TIME"))
        .collect()
}

/// Position stored in the dummy named `name`.
fn position(kn5: &Kn5, name: &str) -> Vec3 {
    let node = kn5.root.children.iter().find(|n| n.name == name).unwrap();
    let NodeKind::Dummy { matrix } = node.kind else {
        panic!("not a dummy")
    };
    Vec3::new(
        f64::from(matrix[12]),
        f64::from(matrix[13]),
        f64::from(matrix[14]),
    )
}

#[test]
fn a_new_spec_times_three_equal_sectors() {
    assert_eq!(
        SceneSpec::new("x").sector_fractions,
        AUTOMATIC_SECTOR_FRACTIONS.to_vec()
    );
    assert_eq!(
        gate_names(&built(&AUTOMATIC_SECTOR_FRACTIONS).unwrap()).len(),
        6
    );
}

#[test]
fn no_sector_lines_writes_only_the_start_finish_gate() {
    assert_eq!(
        gate_names(&built(&[]).unwrap()),
        ["AC_TIME_0_L", "AC_TIME_0_R"]
    );
}

#[test]
fn sector_gates_follow_the_shares_of_the_lap_in_lap_order() {
    // Given out of order, the gate nearer the start line is still gate 1.
    let line = OvalSpec::default().centreline().unwrap();
    let kn5 = built(&[0.5, 0.02]).unwrap();
    assert_eq!(gate_names(&kn5).len(), 6);
    let near = line.sample_at(0.02 * line.length()).position;
    let gate = position(&kn5, "AC_TIME_1_L");
    assert!((gate.x - near.x).abs() < 1e-3, "{gate:?} vs {near:?}");
}

#[test]
fn sector_lines_too_close_are_refused() {
    let err = built(&[0.5, 0.501]).unwrap_err();
    assert!(matches!(err, SceneError::Timing(TimingError::TooClose(_))));
    assert!(err.to_string().starts_with("sector lines: "));
}
