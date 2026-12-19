//! Unit tests for the parent module.
use crate::editor::{Document, Editor, FileMeta};
use crate::kerb::KerbProfile;
use crate::layout::Station;
use crate::pit::{
    Side,
    test_support::{ids, stadium_spec},
};
use crate::presets::KerbPreset;

/// An editor on the stadium with one kerb, and the kerb's id.
fn editor() -> (Editor, String) {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    let stretch = (Station::new("e1", 0.1), Station::new("e1", 0.3));
    let id = editor.add_kerb(Side::Left, stretch, 1_000).unwrap();
    (editor, id)
}

/// A preset that differs from a new kerb in every field.
fn preset() -> KerbPreset {
    let (editor, id) = editor();
    let mut preset = KerbPreset::from_kerb("Wide", &editor.document().kerbs()[0]);
    assert_eq!(editor.document().kerbs()[0].id, id);
    preset.profile = KerbProfile::Ramp;
    preset.width_m = 2.0;
    preset.height_m = 0.1;
    preset
}

#[test]
fn applying_a_preset_changes_the_look_but_not_the_place_and_undoes_in_one_step() {
    let (mut ed, id) = editor();
    let before = ed.document().kerbs()[0].clone();
    ed.apply_kerb_preset(&id, &preset(), 5_000).unwrap();
    let after = &ed.document().kerbs()[0];
    assert_eq!(
        (after.profile, after.width_m, after.height_m),
        (KerbProfile::Ramp, 2.0, 0.1)
    );
    assert_eq!(
        (&after.start, &after.end, after.side),
        (&before.start, &before.end, before.side)
    );
    assert!(ed.undo());
    assert_eq!(ed.document().kerbs()[0], before);
}

#[test]
fn an_unknown_kerb_or_a_bad_preset_is_refused() {
    let (mut ed, id) = editor();
    assert!(ed.apply_kerb_preset("nope", &preset(), 5_000).is_err());
    let mut bad = preset();
    bad.width_m = 99.0;
    assert!(ed.apply_kerb_preset(&id, &bad, 5_000).is_err());
}
