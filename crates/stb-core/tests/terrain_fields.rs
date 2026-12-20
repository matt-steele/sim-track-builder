//! The real saves produce every terrain field (vegetation design note, phase 1).

use stb_core::editor::{Editor, open_file};
use stb_core::terrain_fields::{Field, Fields, SolarSpec};

/// A photo-free copy of the Cholla Ridge approval track.
const CHOLLA: &str = include_str!("fixtures/cholla-reverse-areas.stbtrack");
/// A photo-free copy of the Laguna Seca track with its corner names.
const LAGUNA: &str = include_str!("fixtures/laguna-seca-named.stbtrack");

/// The fields of the save in `text`.
fn fields_of(text: &str) -> Fields {
    let mut editor = Editor::default();
    editor.open(open_file(text).unwrap(), 0).unwrap();
    editor.terrain_fields(&SolarSpec::DEFAULT).unwrap()
}

/// Checks every value of `field` is finite and the field is not all one value.
fn assert_varied(name: &str, field: &Field) {
    let (lo, hi) = field.range().unwrap_or_else(|| panic!("{name} is empty"));
    assert!(field.values().iter().all(|v| v.is_finite()), "{name}");
    assert!(hi > lo, "{name} is the same everywhere");
}

#[test]
fn cholla_ridge_produces_every_field() {
    let f = fields_of(CHOLLA);
    for (name, field) in [
        ("slope", &f.slope),
        ("solar", &f.solar),
        ("flow", &f.flow),
        ("twi", &f.twi),
        ("soil", &f.soil_depth),
        ("erosion", &f.erosion),
    ] {
        assert_varied(name, field);
    }
}

#[test]
fn laguna_seca_produces_every_field() {
    let f = fields_of(LAGUNA);
    for (name, field) in [
        ("slope", &f.slope),
        ("solar", &f.solar),
        ("flow", &f.flow),
        ("twi", &f.twi),
        ("soil", &f.soil_depth),
        ("erosion", &f.erosion),
    ] {
        assert_varied(name, field);
    }
}
