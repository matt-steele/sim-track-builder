//! Unit tests for `ui_track.json` generation.

use super::*;

/// A sample track description.
fn info() -> TrackInfo {
    TrackInfo {
        name: "Flat \"Oval\"".into(),
        description: "A test\\oval".into(),
        tags: vec!["circuit".into(), "oval".into()],
        country: "Nowhere".into(),
        city: "Springfield".into(),
        length_m: 1999.6,
        width_m: 14.0,
        pitboxes: 12,
        run: Run::Anticlockwise,
    }
}

#[test]
fn writes_mugellos_shape() {
    // Tab-indented keys, string-typed numbers, CRLF endings, no trailing newline.
    let text = ui_track_json(&info()).unwrap();
    assert!(text.starts_with("{\r\n\t\"name\": \"Flat \\\"Oval\\\"\",\r\n"));
    assert!(text.contains("\t\"tags\": [\"circuit\",\"oval\"],\r\n"));
    assert!(text.contains("\t\"length\": \"2000\",\r\n"));
    assert!(text.contains("\t\"pitboxes\": \"12\",\r\n"));
    assert!(text.ends_with("\t\"run\": \"anticlockwise\"\r\n}"));
}

#[test]
fn escapes_special_characters() {
    // Quotes, backslashes, newlines, tabs and control characters are escaped.
    assert_eq!(
        json_string("a\"b\\c\nd\re\tf"),
        "\"a\\\"b\\\\c\\nd\\re\\tf\""
    );
    assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
    assert_eq!(json_string("plain ünïcode"), "\"plain ünïcode\"");
}

#[test]
fn run_labels() {
    // The two words the UI understands.
    assert_eq!(Run::Clockwise.label(), "clockwise");
    assert_eq!(Run::Anticlockwise.label(), "anticlockwise");
}

#[test]
fn empty_tags_are_an_empty_list() {
    // No tags gives `[]`.
    let text = ui_track_json(&TrackInfo {
        tags: vec![],
        ..info()
    })
    .unwrap();
    assert!(text.contains("\"tags\": [],"));
}

#[test]
fn refuses_bad_lengths_and_widths() {
    // NaN, zero and negative values would put nonsense in the track picker.
    let bad = |length_m: f64, width_m: f64| {
        ui_track_json(&TrackInfo {
            length_m,
            width_m,
            ..info()
        })
    };
    assert_eq!(
        bad(f64::NAN, 14.0),
        Err(DataError::BadNumber("track length"))
    );
    assert_eq!(bad(2000.0, 0.0), Err(DataError::BadNumber("track width")));
    assert_eq!(bad(-5.0, 14.0), Err(DataError::BadNumber("track length")));
}
