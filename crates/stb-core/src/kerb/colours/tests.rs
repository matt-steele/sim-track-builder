//! Unit tests for the parent module.
use super::*;

#[test]
fn the_default_is_red_then_white_a_metre_each() {
    let d = KerbColours::default();
    assert!(d.check().is_ok());
    assert_eq!(d.colours, vec![KERB_RED, KERB_WHITE]);
    assert_eq!(d.period_m(), 2.0);
}

#[test]
fn check_refuses_the_wrong_number_of_colours_and_band_lengths_out_of_range() {
    let cases: [fn(&mut KerbColours); 5] = [
        |c| c.colours.truncate(1),
        |c| c.colours = vec![[0; 3]; MAX_COLOURS + 1],
        |c| c.band_m = MIN_BAND_M / 2.0,
        |c| c.band_m = MAX_BAND_M * 2.0,
        |c| c.band_m = f64::NAN,
    ];
    for change in cases {
        let mut bad = KerbColours::default();
        change(&mut bad);
        assert!(bad.check().is_err(), "{bad:?}");
    }
}

#[test]
fn colour_at_steps_through_the_pattern_and_wraps() {
    let c = KerbColours {
        colours: vec![[1, 0, 0], [2, 0, 0], [3, 0, 0]],
        band_m: 1.0,
    };
    assert_eq!(c.colour_at(0.0), [1, 0, 0]);
    assert_eq!(c.colour_at(0.4), [2, 0, 0]);
    assert_eq!(c.colour_at(0.99), [3, 0, 0]);
    assert_eq!(c.colour_at(1.1), [1, 0, 0]);
    assert_eq!(c.colour_at(-0.1), [3, 0, 0]);
}

#[test]
fn schemes_list_the_default_first_then_each_distinct_pattern_once() {
    let yellow = KerbColours {
        colours: vec![[250, 220, 0], [10, 10, 10]],
        band_m: 0.5,
    };
    let all = [
        None,
        Some(&yellow),
        Some(&KerbColours::default()),
        Some(&yellow),
    ];
    assert_eq!(schemes_of(all), vec![KerbColours::default(), yellow]);
    assert_eq!(schemes_of([]).len(), 1);
}

#[test]
fn colours_save_in_camel_case() {
    let json = serde_json::to_value(KerbColours::default()).unwrap();
    assert_eq!(json["bandM"], 1.0);
    assert_eq!(json["colours"][0], serde_json::json!([200, 30, 26]));
}
