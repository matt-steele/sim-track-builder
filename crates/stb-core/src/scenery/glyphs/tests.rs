//! Unit tests for the parent module.
use super::*;

#[test]
fn every_digit_and_capital_has_a_glyph() {
    for c in ('0'..='9').chain('A'..='Z') {
        assert!(glyph(c).is_some(), "{c}");
    }
    assert!(glyph('a').is_some());
    assert!(glyph('~').is_none());
}

#[test]
fn every_glyph_stays_inside_its_box() {
    for c in ('0'..='9').chain('A'..='Z').chain(['-', '.', '/']) {
        for line in glyph(c).unwrap() {
            assert!(line.len() >= 2, "{c}");
            for &(x, y) in *line {
                assert!((0.0..=GLYPH_WIDTH).contains(&x), "{c} x {x}");
                assert!((0.0..=1.0).contains(&y), "{c} y {y}");
            }
        }
    }
}

#[test]
fn spaces_can_be_drawn_but_have_no_strokes() {
    assert!(can_draw(' ') && can_draw('7') && !can_draw('~'));
    assert!(text_strokes(" ").is_empty());
}

#[test]
fn text_width_counts_glyphs_and_gaps() {
    assert!(text_width("").abs() < 1e-12);
    assert!((text_width("1") - GLYPH_WIDTH).abs() < 1e-12);
    assert!((text_width("10") - (2.0 * GLYPH_WIDTH + GLYPH_GAP)).abs() < 1e-12);
}

#[test]
fn later_glyphs_sit_to_the_right_of_earlier_ones() {
    let one = text_strokes("1");
    let two = text_strokes("11");
    assert_eq!(two.len(), 2 * one.len());
    let shift = GLYPH_WIDTH + GLYPH_GAP;
    assert!((two[one.len()][0][0] - one[0][0][0] - shift).abs() < 1e-12);
}
