use super::*;

/// A line `id` at `fraction` along element `e1`.
fn line(id: &str, fraction: f64) -> SectorLine {
    SectorLine::new(id, Station::new("e1", fraction))
}

#[test]
fn new_holds_its_id_and_station() {
    let made = line("s1", 0.25);
    assert_eq!(made.id, "s1");
    assert_eq!(made.at, Station::new("e1", 0.25));
}

#[test]
fn reversed_counts_from_the_other_end_of_its_element() {
    // Driving the other way, 0.25 along the element is 0.75 from its new start.
    let flipped = line("s2", 0.25).reversed();
    assert_eq!(flipped.id, "s2");
    assert_eq!(flipped.at, Station::new("e1", 0.75));
    assert_eq!(flipped.reversed(), line("s2", 0.25));
}

#[test]
fn check_accepts_none_one_or_two_lines() {
    assert!(check_sector_lines(&[]).is_ok());
    assert!(check_sector_lines(&[line("s1", 0.0)]).is_ok());
    assert!(check_sector_lines(&[line("s1", 0.2), line("s2", 1.0)]).is_ok());
}

#[test]
fn check_refuses_a_third_line() {
    let three = [line("s1", 0.1), line("s2", 0.2), line("s3", 0.3)];
    assert!(
        check_sector_lines(&three)
            .unwrap_err()
            .contains("at most 2")
    );
}

#[test]
fn check_refuses_a_repeated_id() {
    let err = check_sector_lines(&[line("s1", 0.1), line("s1", 0.9)]).unwrap_err();
    assert!(err.contains("own id"));
}

#[test]
fn check_refuses_a_station_off_its_element() {
    for fraction in [-0.1, 1.5, f64::NAN] {
        assert!(check_sector_lines(&[line("s1", fraction)]).is_err());
    }
}

#[test]
fn saves_with_camel_case_fields() {
    let json = serde_json::to_value(line("s1", 0.5)).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"id": "s1", "at": {"element": "e1", "fraction": 0.5}})
    );
    let back: SectorLine = serde_json::from_value(json).unwrap();
    assert_eq!(back, line("s1", 0.5));
}
