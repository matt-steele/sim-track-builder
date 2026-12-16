//! Unit tests for the folder check.

use super::*;
use crate::export::{ExportSpec, build_track_files};
use crate::track::{CentrelineSource, OvalSpec};

/// A good folder.
fn good() -> TrackFiles {
    let line = OvalSpec::default().centreline().unwrap();
    let spec = ExportSpec {
        texture_side: 16,
        ..ExportSpec::new("v")
    };
    build_track_files(&line, &spec).unwrap()
}

/// `files` with `path` replaced by `bytes`.
fn with(mut files: TrackFiles, path: &str, bytes: &[u8]) -> TrackFiles {
    for f in &mut files.files {
        if f.path == path {
            f.bytes = bytes.to_vec();
        }
    }
    files
}

#[test]
fn a_built_folder_passes() {
    verify(&good()).unwrap();
}

#[test]
fn missing_or_empty_files_fail() {
    let mut files = good();
    files.files.retain(|f| f.path != "models.ini");
    assert!(matches!(verify(&files), Err(ExportError::Verify(_))));
    assert!(matches!(
        verify(&with(good(), "map.png", b"")),
        Err(ExportError::Verify(_))
    ));
}

#[test]
fn a_missing_kn5_fails() {
    let mut files = good();
    files.id = "other".into();
    assert!(matches!(verify(&files), Err(ExportError::Verify(_))));
}

#[test]
fn corrupt_files_fail() {
    for path in ["v.kn5", "ai/fast_lane.ai", "map.png", "ui/outline.png"] {
        assert!(verify(&with(good(), path, b"junk")).is_err(), "{path}");
    }
}

#[test]
fn surfaces_ini_must_list_every_surface() {
    let files = with(good(), "data/surfaces.ini", b"[SURFACE_0]\r\nKEY=ROAD\r\n");
    assert!(matches!(verify(&files), Err(ExportError::Verify(_))));
}

#[test]
fn surface_keys_must_match_whole_lines() {
    let files = with(
        good(),
        "data/surfaces.ini",
        b"[SURFACE_0]\r\nKEY=ROADSIDE\r\n[SURFACE_1]\r\nKEY=GRASSY\r\n",
    );
    assert!(matches!(verify(&files), Err(ExportError::Verify(_))));
}

#[test]
fn collision_keys_are_parsed() {
    assert_eq!(collision_key("01ROAD1"), Some("ROAD"));
    assert_eq!(collision_key("12GRASS34"), Some("GRASS"));
    assert_eq!(collision_key("ROAD1"), None);
    assert_eq!(collision_key("0101"), None);
    assert_eq!(collision_key("AC_START_0"), None);
}

#[test]
fn kn5_checks_catch_missing_pieces() {
    use crate::kn5::{Kn5, Node, write_kn5};
    // A texture that is not a DDS.
    let mut bad = Kn5::default();
    bad.textures.push(crate::kn5::Texture {
        kind: 1,
        name: "t.dds".into(),
        data: b"junk".to_vec(),
    });
    assert!(check_kn5(&write_kn5(&bad).unwrap()).is_err());
    // No dummies at all.
    let empty = write_kn5(&Kn5::default()).unwrap();
    assert!(check_kn5(&empty).is_err());
    // All dummies but no ground, then an unknown surface.
    let mut kn5 = Kn5::default();
    kn5.materials.push(crate::kn5::Material {
        name: "m".into(),
        shader: "ksPerPixel".into(),
        blend_mode: 0,
        alpha_tested: false,
        depth_mode: 0,
        properties: Vec::new(),
        samplers: Vec::new(),
    });
    for name in REQUIRED_DUMMIES {
        kn5.root
            .children
            .push(Node::dummy(name, crate::kn5::IDENTITY));
    }
    assert!(check_kn5(&write_kn5(&kn5).unwrap()).is_err());
    let mesh = crate::scene::marker_mesh(0);
    kn5.root.children.push(Node::mesh("01LAVA1", mesh.clone()));
    assert!(check_kn5(&write_kn5(&kn5).unwrap()).is_err());
    kn5.root.children.pop();
    kn5.root.children.push(Node::mesh("01ROAD1", mesh));
    // The spawns alone are not enough: the track needs a lap gate or the A-to-B gates.
    let missing = check_kn5(&write_kn5(&kn5).unwrap()).unwrap_err();
    assert!(missing.to_string().contains("AC_TIME_0_L"), "{missing}");
    let mut lap = kn5.clone();
    for name in LAP_GATE {
        lap.root
            .children
            .push(Node::dummy(name, crate::kn5::IDENTITY));
    }
    check_kn5(&write_kn5(&lap).unwrap()).unwrap();
    // A point-to-point track (T-071) needs all four A-to-B gates once it has one.
    kn5.root
        .children
        .push(Node::dummy(AB_GATES[0], crate::kn5::IDENTITY));
    let missing = check_kn5(&write_kn5(&kn5).unwrap()).unwrap_err();
    assert!(missing.to_string().contains(AB_GATES[1]), "{missing}");
    for name in &AB_GATES[1..] {
        kn5.root
            .children
            .push(Node::dummy(name, crate::kn5::IDENTITY));
    }
    check_kn5(&write_kn5(&kn5).unwrap()).unwrap();
}

#[test]
fn a_pit_lane_line_must_read_back_when_present() {
    let mut files = good();
    files.files.push(crate::export::TrackFile {
        path: PIT_LANE.to_owned(),
        bytes: b"junk".to_vec(),
    });
    assert!(verify(&files).is_err());
}
