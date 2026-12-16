//! Unit tests for the zones with gradual ends.

use super::*;

#[test]
fn a_zone_is_stretched_each_end_and_peaks_in_the_middle() {
    // A 20 entry run in 60 stretches by 7 each end: 34 entries, sine squared.
    let mut values = vec![0.0; 60];
    for v in &mut values[20..40] {
        *v = 1.0;
    }
    let zone = zone_envelope(&values, 0.5, true);
    assert_eq!(zone[12], 0.0);
    assert!(zone[13] > 0.0 && zone[13] < 0.01, "a gentle start");
    assert!(
        zone[20] > 0.2 && zone[20] < 0.5,
        "still rising at the threshold"
    );
    assert!(zone[29] > 0.99 && zone[30] > 0.99, "darkest in the middle");
    assert!(zone[46] > 0.0 && zone[47] == 0.0);
    // Two zones whose stretched ends overlap keep the larger weight at each entry.
    let mut two = vec![0.0; 40];
    two[10] = 1.0;
    two[12] = 1.0;
    let overlap = zone_envelope(&two, 0.5, true);
    assert!(overlap[10] > 0.0 && overlap[12] > 0.0);
}

#[test]
fn zones_wrap_round_a_loop_but_are_cut_off_on_an_open_road() {
    // A zone over the start line: round a loop its tail fades in at the end of the list.
    let mut values = vec![0.0; 40];
    for v in &mut values[..10] {
        *v = 1.0;
    }
    let lap = zone_envelope(&values, 0.5, false);
    assert!(
        lap[39] > 0.0,
        "the stretched start comes in before the line"
    );
    assert!(lap[4] > 0.9);
    // An open road has nothing before its first entry, so the zone is cut there.
    let road = zone_envelope(&values, 0.5, true);
    assert_eq!(road[39], 0.0);
    assert!(road[0] > 0.0 && road[0] < road[4]);
    // Every entry above the threshold is one zone with no ends; none above is clear.
    assert_eq!(zone_envelope(&[1.0; 5], 0.5, false), vec![1.0; 5]);
    assert_eq!(zone_envelope(&[0.0; 5], 0.5, false), vec![0.0; 5]);
    assert!(zone_envelope(&[], 0.5, false).is_empty());
}
