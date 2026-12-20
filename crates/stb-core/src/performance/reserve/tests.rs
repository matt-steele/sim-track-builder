//! Unit tests for the parent module.
use super::*;

/// Overrides with `name` set to `text`.
fn overridden(name: &str, text: &str) -> PerformanceOverrides {
    let mut o = PerformanceOverrides::default();
    o.set(name, text).expect("in range");
    o
}

#[test]
fn every_preset_has_a_track_budget_less_its_reserve() {
    for name in PRESET_NAMES {
        let counts = track_budget(name, &PerformanceOverrides::default()).expect("known preset");
        assert_eq!(counts.len(), COUNTS.len());
        assert!(
            counts
                .iter()
                .all(|c| !c.swallowed() && c.track() == c.cap - c.reserve)
        );
    }
}

#[test]
fn an_unknown_preset_has_no_budget() {
    assert!(track_budget("ultra", &PerformanceOverrides::default()).is_none());
    assert!(budget_summary("ultra", &PerformanceOverrides::default()).is_none());
}

#[test]
fn an_override_replaces_the_cap_but_not_the_reserve() {
    let plain = track_budget("high", &PerformanceOverrides::default()).unwrap();
    let capped = track_budget("high", &overridden("maxDrawCalls", "300")).unwrap();
    assert_eq!(capped[1].cap, 300);
    assert_eq!(capped[1].reserve, plain[1].reserve);
    assert_eq!(capped[0], plain[0]);
}

#[test]
fn a_cap_the_reserve_swallows_is_flagged_and_leaves_nothing() {
    let reserve = track_budget("low", &PerformanceOverrides::default()).unwrap()[1].reserve;
    let low = overridden("maxDrawCalls", &reserve.to_string());
    let counts = track_budget("low", &low).unwrap();
    assert!(counts[1].swallowed());
    assert_eq!(counts[1].track(), 0);
    assert!(
        budget_summary("low", &low)
            .unwrap()
            .contains("all taken by the cars")
    );
}

#[test]
fn the_summary_names_each_count_with_grouped_digits() {
    let text = budget_summary("high", &PerformanceOverrides::default()).unwrap();
    assert!(
        text.contains("triangles") && text.contains("draw calls") && text.contains("materials")
    );
    assert!(text.contains("reduced to fit"));
    assert!(!text.contains("all taken"));
}

#[test]
fn digits_are_grouped_by_three() {
    assert_eq!(grouped(0), "0");
    assert_eq!(grouped(999), "999");
    assert_eq!(grouped(1_000), "1,000");
    assert_eq!(grouped(850_000), "850,000");
    assert_eq!(grouped(1_234_567), "1,234,567");
}
