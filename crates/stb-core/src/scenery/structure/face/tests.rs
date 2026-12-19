//! Unit tests for the parent module.
use super::*;

#[test]
fn only_sign_kinds_start_with_a_face() {
    let board = SignFace::default_for(StructureKind::BrakingBoard).unwrap();
    assert_eq!(board.text, DEFAULT_BOARD_TEXT);
    assert_eq!(
        SignFace::default_for(StructureKind::Banner).unwrap().text,
        DEFAULT_BANNER_TEXT
    );
    assert!(
        SignFace::default_for(StructureKind::Hoarding)
            .unwrap()
            .text
            .is_empty()
    );
    for kind in StructureKind::ALL {
        assert_eq!(SignFace::default_for(kind).is_some(), kind.has_face());
    }
}

#[test]
fn a_default_face_checks() {
    let face = SignFace::default_for(StructureKind::BrakingBoard).unwrap();
    assert_eq!(face.check(), Ok(()));
}

#[test]
fn bad_text_or_colours_are_refused() {
    let good = SignFace::default_for(StructureKind::BrakingBoard).unwrap();
    let long = SignFace {
        text: "1".repeat(MAX_FACE_CHARS + 1),
        ..good.clone()
    };
    assert!(long.check().is_err());
    let odd = SignFace {
        text: "50~".into(),
        ..good.clone()
    };
    assert!(odd.check().is_err());
    let colour = SignFace {
        ink: "red".into(),
        ..good
    };
    assert!(colour.check().is_err());
}

#[test]
fn colours_need_a_hash_and_six_hex_digits() {
    assert!(is_colour("#a1B2c3"));
    assert!(!is_colour("a1b2c3 "));
    assert!(!is_colour("#a1b2c"));
    assert!(!is_colour("#g1b2c3"));
}

#[test]
fn origin_defaults_to_hand() {
    assert!(DecorOrigin::default().is_default());
    assert!(!DecorOrigin::Auto.is_default());
    assert_eq!(
        serde_json::to_string(&DecorOrigin::Auto).unwrap(),
        "\"auto\""
    );
}
