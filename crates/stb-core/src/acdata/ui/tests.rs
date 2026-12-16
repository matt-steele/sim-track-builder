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
        author: String::new(),
        version: String::new(),
        geotags: None,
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
    assert_eq!(Run::PointToPoint.label(), "point-to-point");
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

#[test]
fn author_and_version_appear_only_when_set() {
    // Empty ones are left out, so an untouched track's file is as before.
    let plain = ui_track_json(&info()).unwrap();
    assert!(!plain.contains("author") && !plain.contains("version"));
    // Set ones follow the lap direction, escaped like every other text.
    let text = ui_track_json(&TrackInfo {
        author: "A \"B\"".into(),
        version: "1.2".into(),
        ..info()
    })
    .unwrap();
    assert!(text.ends_with(
        "\"run\": \"anticlockwise\",\r\n\t\"author\": \"A \\\"B\\\"\",\r\n\t\"version\": \"1.2\"\r\n}"
    ));
    // Only one set: only that one is written.
    let only = ui_track_json(&TrackInfo {
        version: "2".into(),
        ..info()
    })
    .unwrap();
    assert!(only.contains("\"version\": \"2\"") && !only.contains("author"));
}

#[test]
fn geotags_follow_the_tags_only_when_set() {
    assert!(!ui_track_json(&info()).unwrap().contains("geotags"));
    let text = ui_track_json(&TrackInfo {
        geotags: Some(["36.5840 N".into(), "121.7530 W".into()]),
        ..info()
    })
    .unwrap();
    assert!(text.contains(
        "\t\"tags\": [\"circuit\",\"oval\"],\r\n\t\"geotags\": [\"36.5840 N\", \"121.7530 W\"],\r\n\t\"country\""
    ));
}
