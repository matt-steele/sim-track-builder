use super::*;
use crate::testing::{Fixture, mentions};
use stb_core::naming::MAX_TRACK_ID_LEN;

#[test]
fn the_exported_oval_matches_the_reference() {
    // Our own export has every reference file and a correct models.ini.
    assert_eq!(Fixture::oval("oval").run(&Structure), Vec::<String>::new());
}

#[test]
fn missing_files_are_errors_or_warnings() {
    // Required files are errors, recommended ones warnings.
    let fx = Fixture::oval("oval");
    fx.remove(FAST_LANE);
    fx.remove(PREVIEW_PNG);
    let found = fx.run(&Structure);
    assert!(mentions(&found, "error: ai/fast_lane.ai: missing"));
    assert!(mentions(&found, "warning: ui/preview.png: missing"));
}

#[test]
fn case_slips_are_warned_about() {
    // A file AC finds on Windows but a case-sensitive loader would not.
    let fx = Fixture::oval("oval");
    let bytes = fx.read(UI_JSON);
    fx.remove(UI_JSON);
    fx.write("ui/UI_Track.json", bytes);
    let found = fx.run(&Structure);
    assert!(mentions(&found, "found only as ui/UI_Track.json"));
}

#[test]
fn models_ini_must_list_existing_files() {
    // A listed file that is missing is an error; a kn5 nobody lists is a warning.
    let fx = Fixture::oval("oval");
    fx.write(
        MODELS_INI,
        "[MODEL_0]\r\nFILE=gone.kn5\r\nPOSITION=0,0,0\r\nROTATION=0,0,0\r\n",
    );
    let found = fx.run(&Structure);
    assert!(mentions(&found, "error: gone.kn5: missing"));
    assert!(mentions(&found, "warning: oval.kn5: not listed"));
}

#[test]
fn models_ini_sections_are_checked() {
    // No FILE, a bad triple and a missing ROTATION each get reported.
    let fx = Fixture::oval("oval");
    fx.write(
        MODELS_INI,
        "[MODEL_0]\r\nFILE=oval.kn5\r\nPOSITION=0,x,0\r\n[MODEL_1]\r\nPOSITION=1,2\r\n",
    );
    let found = fx.run(&Structure);
    assert!(mentions(
        &found,
        "[MODEL_0] POSITION=0,x,0 is not three numbers"
    ));
    assert!(mentions(
        &found,
        "warning: models.ini: [MODEL_0] has no ROTATION"
    ));
    assert!(mentions(&found, "[MODEL_1] has no FILE"));
    assert!(mentions(
        &found,
        "[MODEL_1] POSITION=1,2 is not three numbers"
    ));
}

#[test]
fn empty_or_unreadable_models_ini_is_an_error() {
    // A models.ini with no FILE, or one that does not parse.
    let fx = Fixture::oval("oval");
    fx.write(MODELS_INI, "; nothing\r\n");
    assert!(mentions(&fx.errors(&Structure), "lists no FILE entries"));
    fx.write(MODELS_INI, "garbage");
    assert!(mentions(
        &fx.errors(&Structure),
        "error: models.ini: line 1"
    ));
}

#[test]
fn no_models_ini_falls_back_to_the_folder_name() {
    // AC loads <id>.kn5 without a models.ini, so that is only a warning.
    let fx = Fixture::oval("oval");
    fx.remove(MODELS_INI);
    let found = fx.run(&Structure);
    assert_eq!(
        found,
        vec!["warning: models.ini: missing; AC falls back to oval.kn5".to_owned()]
    );
}

#[test]
fn triples_need_three_finite_numbers() {
    // Spaces are fine; too few, too many, words and infinities are not.
    assert!(is_triple("1, -2.5 ,3"));
    assert!(!is_triple("1,2"));
    assert!(!is_triple("1,2,3,4"));
    assert!(!is_triple("1,a,3"));
    assert!(!is_triple("1,inf,3"));
}

#[test]
fn folder_names_follow_the_ac_rule() {
    // The exporter refuses these ids, so export a good one and rename the folder, as a
    // third-party track might be named. Each gets the warning with a suggested id.
    let too_long = "o".repeat(MAX_TRACK_ID_LEN + 1);
    for (id, suggestion) in [
        ("Oval", "oval"),
        ("oval-track", "oval_track"),
        (too_long.as_str(), &too_long[..MAX_TRACK_ID_LEN]),
    ] {
        let found = Fixture::oval_in_folder(id).run(&Structure);
        assert!(
            mentions(&found, &format!("warning: folder name: track id \"{id}\"")),
            "{id}: {found:?}"
        );
        assert!(
            mentions(&found, &format!("try \"{suggestion}\"")),
            "{id}: {found:?}"
        );
    }
    let longest = "o".repeat(MAX_TRACK_ID_LEN);
    assert!(Fixture::oval(&longest).run(&Structure).is_empty());
}
