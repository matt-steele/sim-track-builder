//! Unit tests for `surfaces.ini` generation.

use super::*;

#[test]
fn road_is_grippy_and_valid() {
    // Road matches Mugello's tarmac: friction 0.99, counts for laps.
    let road = surface_def(Surface::Road);
    assert_eq!(
        (road.key, road.friction, road.is_valid_track),
        ("ROAD", 0.99, true)
    );
    assert!(!road.is_pitlane);
}

#[test]
fn grass_is_slow_and_invalid() {
    // Grass matches Mugello's GRS-CUT: low grip, black flag after 10 s, not a valid lap surface.
    let grass = surface_def(Surface::Grass);
    assert_eq!(
        (grass.key, grass.friction, grass.is_valid_track),
        ("GRASS", 0.6, false)
    );
    assert_eq!(grass.black_flag_time, 10.0);
}

#[test]
fn ini_text_has_every_key_in_order() {
    // Each section lists the 14 keys in Mugello's order, with 0/1 flags and CRLF endings.
    let text = surfaces_ini(&Surface::ALL);
    assert!(text.starts_with("[SURFACE_0]\r\nKEY=ROAD\r\nFRICTION=0.99\r\nDAMPING=0\r\nWAV=\r\n"));
    assert!(text.contains("\r\n\r\n[SURFACE_1]\r\nKEY=GRASS\r\nFRICTION=0.6\r\n"));
    assert!(text.contains("IS_VALID_TRACK=0\r\n"));
    assert!(text.contains("\r\n\r\n[SURFACE_2]\r\nKEY=PIT\r\nFRICTION=0.99\r\n"));
    assert!(text.contains("IS_PITLANE=1\r\nVIBRATION_GAIN=0\r\nVIBRATION_LENGTH=0\r\n"));
    assert!(
        text.contains("\r\n\r\n[SURFACE_4]\r\nKEY=GRAVEL\r\nFRICTION=0.55\r\nDAMPING=0.12\r\n")
    );
    assert!(text.contains("\r\n\r\n[SURFACE_6]\r\nKEY=KERB\r\nFRICTION=0.92\r\n"));
    // Tarmac land grips like the road and counts for laps.
    assert!(text.contains("\r\n\r\n[SURFACE_7]\r\nKEY=TARMAC\r\nFRICTION=0.99\r\n"));
    assert_eq!(text.matches("KEY=").count(), 8);
    assert_eq!(text.lines().filter(|l| l.contains('=')).count(), 112);
}

#[test]
fn no_surfaces_gives_an_empty_file() {
    // Nothing to write.
    assert_eq!(surfaces_ini(&[]), "");
}

#[test]
fn the_pit_lane_is_road_flagged_as_pit_lane() {
    let pit = surface_def(Surface::Pit);
    let road = surface_def(Surface::Road);
    assert_eq!((pit.key, pit.is_pitlane), ("PIT", true));
    assert_eq!(
        (pit.friction, pit.is_valid_track),
        (road.friction, road.is_valid_track)
    );
}

#[test]
fn off_track_surfaces_slow_the_car_but_never_count_or_black_flag() {
    // Design starting values: runoff grips like road; gravel and sand drag and bump.
    let runoff = surface_def(Surface::Runoff);
    assert_eq!(
        (runoff.key, runoff.friction, runoff.damping),
        ("RUNOFF", 0.97, 0.0)
    );
    let gravel = surface_def(Surface::Gravel);
    assert_eq!(
        (gravel.friction, gravel.damping, gravel.sin_height),
        (0.55, 0.12, 0.02)
    );
    let sand = surface_def(Surface::Sand);
    assert_eq!(
        (sand.friction, sand.damping, sand.sin_length),
        (0.5, 0.15, 0.4)
    );
    for d in [runoff, gravel, sand] {
        assert!(!d.is_valid_track && !d.is_pitlane);
        assert_eq!(d.black_flag_time, 0.0);
    }
}
