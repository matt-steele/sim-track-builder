use super::*;

#[test]
fn boxes_map_to_rows_and_columns() {
    // One column: every box is its own row, in column 0.
    assert_eq!((row_of(3, 1), column_of(3, 1)), (3, 0));
    // Two columns: P1 P2 share row 0, P3 P4 row 1.
    assert_eq!((row_of(0, 2), column_of(0, 2)), (0, 0));
    assert_eq!((row_of(1, 2), column_of(1, 2)), (0, 1));
    assert_eq!((row_of(2, 2), column_of(2, 2)), (1, 0));
    // A zero column count reads as one rather than dividing by zero.
    assert_eq!((row_of(2, 0), column_of(2, 0)), (2, 0));
}

#[test]
fn rows_hold_as_many_boxes_as_columns() {
    assert_eq!(boxes_in_rows(4, 1), 4);
    assert_eq!(boxes_in_rows(4, 2), 8);
    assert_eq!(boxes_in_rows(4, 0), 4);
}

#[test]
fn column_shares_come_from_the_list() {
    assert_eq!(column_share(0), COLUMN_SHARES[0]);
    assert_eq!(column_share(1), COLUMN_SHARES[1]);
    assert_eq!(column_share(9), COLUMN_SHARES[MAX_COLUMNS - 1]);
    const { assert!(ACTIVE_COLUMNS <= MAX_COLUMNS) };
}

#[test]
fn corners_follow_the_box_size_and_heading() {
    // Facing +x: length runs along x, width along y (the lane's left is +y).
    let pose = Pose {
        x: 10.0,
        y: 5.0,
        heading: 0.0,
    };
    let c = box_corners(&pose, 6.0, 4.0);
    let xs: Vec<f64> = c.iter().map(|p| p.0).collect();
    let ys: Vec<f64> = c.iter().map(|p| p.1).collect();
    assert!(
        xs.iter()
            .all(|x| (x - 7.0).abs() < 1e-9 || (x - 13.0).abs() < 1e-9)
    );
    assert!(
        ys.iter()
            .all(|y| (y - 3.0).abs() < 1e-9 || (y - 7.0).abs() < 1e-9)
    );
    // Turned a quarter turn the same box is long in y.
    let turned = Pose {
        heading: std::f64::consts::FRAC_PI_2,
        ..pose
    };
    let t = box_corners(&turned, 6.0, 4.0);
    let (min_y, max_y) = t.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
        (lo.min(p.1), hi.max(p.1))
    });
    assert!((max_y - min_y - 6.0).abs() < 1e-9);
}
