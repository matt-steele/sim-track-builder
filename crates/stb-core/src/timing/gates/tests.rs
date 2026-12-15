use super::*;

#[test]
fn automatic_lines_split_the_lap_in_thirds() {
    // Three equal sectors on a 900 m lap.
    let got = sector_distances(&AUTOMATIC_SECTOR_FRACTIONS, 900.0).unwrap();
    assert!((got[0] - 300.0).abs() < 1e-9 && (got[1] - 600.0).abs() < 1e-9);
}

#[test]
fn distances_come_back_in_lap_order() {
    let got = sector_distances(&[0.75, 0.25], 1000.0).unwrap();
    assert_eq!(got, vec![250.0, 750.0]);
}

#[test]
fn no_lines_is_one_sector() {
    assert_eq!(sector_distances(&[], 1000.0).unwrap(), Vec::<f64>::new());
}

#[test]
fn refuses_more_lines_than_ac_reads() {
    assert_eq!(
        sector_distances(&[0.2, 0.4, 0.6], 1000.0),
        Err(TimingError::TooMany(3))
    );
}

#[test]
fn refuses_a_share_off_the_lap() {
    for bad in [-0.01, 1.01, f64::NAN] {
        assert_eq!(sector_distances(&[bad], 1000.0), Err(TimingError::OffLap));
    }
}

#[test]
fn refuses_a_sector_shorter_than_the_minimum() {
    // 10 m after the start line, 10 m before it, and 10 m between two lines.
    for fractions in [[0.01, 0.5], [0.5, 0.99], [0.5, 0.51]] {
        match sector_distances(&fractions, 1000.0) {
            Err(TimingError::TooClose(gap)) => assert!((gap - 10.0).abs() < 1e-9),
            other => panic!("{fractions:?} gave {other:?}"),
        }
    }
    // Exactly the minimum is fine.
    assert!(sector_distances(&[0.02], 1000.0).is_ok());
}

#[test]
fn lap_fraction_wraps_round_the_start_line() {
    // Start line at 100 m on a 400 m lap: 300 m is half way, 50 m is seven eighths.
    assert!((lap_fraction(300.0, 100.0, 400.0) - 0.5).abs() < 1e-12);
    assert!((lap_fraction(50.0, 100.0, 400.0) - 0.875).abs() < 1e-12);
    assert_eq!(lap_fraction(100.0, 100.0, 400.0), 0.0);
}

#[test]
fn lap_fraction_of_no_lap_is_zero() {
    assert_eq!(lap_fraction(10.0, 0.0, 0.0), 0.0);
    assert_eq!(lap_fraction(10.0, 0.0, f64::NAN), 0.0);
}

#[test]
fn errors_explain_themselves() {
    assert!(TimingError::TooMany(3).to_string().contains("at most 2"));
    assert!(TimingError::OffLap.to_string().contains("not on the lap"));
    let close = TimingError::TooClose(12.0).to_string();
    assert!(close.contains("12.0 m") && close.contains("20 m"));
}
