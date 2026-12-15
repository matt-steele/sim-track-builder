//! Tests for AC's folder naming rules.

use super::*;

#[test]
fn valid_names_pass_and_come_back_unchanged() {
    // Letters, digits and underscores in any order, up to the limit.
    for name in [
        "my_track",
        "ks_mugello",
        "2024_ring",
        "_odd__but_ok_",
        &"a".repeat(32),
    ] {
        assert_eq!(TRACK_ID.problem(name), None, "{name}");
        assert!(TRACK_ID.check(name).is_ok(), "{name}");
        assert_eq!(TRACK_ID.suggest(name), name);
    }
}

#[test]
fn problems_name_the_first_fault() {
    // Empty, then a bad character (before length), then length.
    assert_eq!(TRACK_ID.problem(""), Some(NameProblem::Empty));
    assert_eq!(
        TRACK_ID.problem("My_track"),
        Some(NameProblem::BadChar('M'))
    );
    assert_eq!(TRACK_ID.problem("a-b"), Some(NameProblem::BadChar('-')));
    assert_eq!(
        TRACK_ID.problem("rennstrecke_ü"),
        Some(NameProblem::BadChar('ü'))
    );
    let long = "a".repeat(33);
    assert_eq!(
        TRACK_ID.problem(&long),
        Some(NameProblem::TooLong { len: 33, max: 32 })
    );
    assert_eq!(
        TRACK_ID.problem(&format!("{long}-")),
        Some(NameProblem::BadChar('-'))
    );
}

#[test]
fn layout_names_have_the_shorter_limit() {
    // 15 characters pass, 16 do not.
    assert_eq!(LAYOUT_NAME.problem(&"l".repeat(15)), None);
    assert_eq!(
        LAYOUT_NAME.problem(&"l".repeat(16)),
        Some(NameProblem::TooLong { len: 16, max: 15 })
    );
}

#[test]
fn suggestions_lowercase_replace_merge_and_trim() {
    // Each case: typed text, suggestion.
    let cases = [
        ("My Track", "my_track"),
        ("Mugello-GP v2.1", "mugello_gp_v2_1"),
        ("  --Spa!!  ", "spa"),
        ("Brünnchen", "br_nnchen"),
        ("a__b", "a__b"),
        ("A__B", "a_b"),
    ];
    for (raw, want) in cases {
        assert_eq!(TRACK_ID.suggest(raw), want, "{raw}");
        assert_eq!(TRACK_ID.problem(want), None, "{want}");
    }
}

#[test]
fn suggestions_fit_the_limit_without_a_trailing_underscore() {
    // 31 letters, a space, then more: the cut lands just after the separator.
    let raw = format!("{} extra", "x".repeat(31));
    let got = TRACK_ID.suggest(&raw);
    assert_eq!(got, "x".repeat(31));
    assert_eq!(TRACK_ID.suggest(&"Y".repeat(40)), "y".repeat(32));
    assert_eq!(LAYOUT_NAME.suggest("Grand Prix Circuit"), "grand_prix_circ");
}

#[test]
fn nothing_usable_gives_the_fallback() {
    // Empty or all punctuation leaves nothing, so the rule's fallback is used.
    assert_eq!(TRACK_ID.suggest(""), DEFAULT_TRACK_ID);
    assert_eq!(TRACK_ID.suggest("!!! ---"), DEFAULT_TRACK_ID);
    assert_eq!(LAYOUT_NAME.suggest("???"), LAYOUT_NAME.fallback);
    // Both fallbacks follow their own rules.
    assert_eq!(TRACK_ID.problem(TRACK_ID.fallback), None);
    assert_eq!(LAYOUT_NAME.problem(LAYOUT_NAME.fallback), None);
}

#[test]
fn errors_carry_the_problem_and_a_suggestion() {
    // The error holds everything the UI needs and reads as one line.
    let err = TRACK_ID.check("My Track").unwrap_err();
    assert_eq!(err.what, "track id");
    assert_eq!(err.name, "My Track");
    assert_eq!(err.problem, NameProblem::BadChar('M'));
    assert_eq!(err.suggestion, "my_track");
    assert_eq!(
        err.to_string(),
        "track id \"My Track\" has 'M'; use only a-z, 0-9 and _; try \"my_track\""
    );
}

#[test]
fn problems_read_as_phrases() {
    // Each phrase follows the name in a message.
    assert_eq!(NameProblem::Empty.to_string(), "is empty");
    assert_eq!(
        NameProblem::TooLong { len: 40, max: 32 }.to_string(),
        "is 40 characters long; at most 32 are allowed"
    );
    assert_eq!(
        NameProblem::BadChar(' ').to_string(),
        "has ' '; use only a-z, 0-9 and _"
    );
}

#[test]
fn allowed_matches_the_rule() {
    // Lowercase, digits and the separator only.
    assert!(allowed('a') && allowed('z') && allowed('0') && allowed('9') && allowed('_'));
    assert!(!allowed('A') && !allowed('-') && !allowed('.') && !allowed(' ') && !allowed('é'));
}
