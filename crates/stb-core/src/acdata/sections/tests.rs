//! Unit tests for `sections.ini` generation.

use super::*;

/// A part of the lap.
fn part(start: f64, end: f64, text: &str) -> LapSection {
    LapSection {
        start,
        end,
        text: text.to_owned(),
    }
}

#[test]
fn writes_in_out_and_text_in_mugellos_layout() {
    let text = sections_ini(&[part(0.107, 0.157, "San Donato"), part(0.5, 0.6, "Luco")]);
    assert_eq!(
        text,
        "[SECTION_0]\r\nIN=0.107\r\nOUT=0.157\r\nTEXT=San Donato\r\n\r\n[SECTION_1]\r\nIN=0.5\r\nOUT=0.6\r\nTEXT=Luco\r\n"
    );
}

#[test]
fn a_part_over_the_start_line_becomes_two() {
    let parts = split_at_start_line(&[part(0.95, 0.04, "Last Turn")]);
    assert_eq!(
        parts,
        vec![part(0.95, 1.0, "Last Turn"), part(0.0, 0.04, "Last Turn")]
    );
}

#[test]
fn no_parts_is_an_empty_file() {
    assert_eq!(sections_ini(&[]), "");
}
