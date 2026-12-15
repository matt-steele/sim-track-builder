//! Unit tests for [`Image`].

use super::*;

#[test]
fn new_checks_size_and_length() {
    // Zero sides and wrong buffer lengths are refused; a right-sized buffer is kept.
    assert_eq!(Image::new(0, 2, vec![]), Err(ImageError::Empty));
    assert_eq!(Image::new(2, 0, vec![]), Err(ImageError::Empty));
    assert_eq!(Image::new(2, 2, vec![0; 15]), Err(ImageError::SizeMismatch));
    assert_eq!(
        Image::new(MAX_SIDE + 1, 1, vec![]),
        Err(ImageError::TooLarge)
    );
    let image = Image::new(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
    assert_eq!((image.width(), image.height()), (2, 1));
    assert_eq!(image.rgba(), [1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn half_averages_blocks() {
    // A 2x2 image of 0, 100, 100, 200 averages to 100 in every channel.
    let px = |v: u8| [v, v, v, v];
    let data: Vec<u8> = [0, 100, 100, 200].into_iter().flat_map(px).collect();
    let half = Image::new(2, 2, data).unwrap().half();
    assert_eq!((half.width(), half.height()), (1, 1));
    assert_eq!(half.rgba(), [100, 100, 100, 100]);
}

#[test]
fn half_never_drops_below_one_and_handles_odd_sizes() {
    // A 1x1 image halves to itself; a 3x1 image halves to 1x1 using the repeated edge.
    let one = Image::new(1, 1, vec![9, 9, 9, 9]).unwrap();
    assert_eq!(one.half(), one);
    let three = Image::new(
        3,
        1,
        [10, 20, 30]
            .into_iter()
            .flat_map(|v| [v, v, v, v])
            .collect(),
    )
    .unwrap();
    let half = three.half();
    assert_eq!((half.width(), half.height()), (1, 1));
    assert_eq!(half.rgba()[0], 15);
}

#[test]
fn errors_describe_themselves() {
    // Each message names the problem.
    assert!(ImageError::Empty.to_string().contains("at least 1"));
    assert!(
        ImageError::SizeMismatch
            .to_string()
            .contains("width * height")
    );
    assert!(ImageError::TooLarge.to_string().contains("16384"));
}
