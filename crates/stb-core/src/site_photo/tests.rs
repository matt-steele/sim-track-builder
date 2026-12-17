//! Unit tests for the site photo's macro image.

use super::*;
use crate::math::Vec3;
use crate::photo::Placement;

/// A photo of two halves, left red and right blue, `w` by `h` pixels.
fn two_halves(w: u32, h: u32) -> Arc<Image> {
    let mut data = Vec::new();
    for _ in 0..h {
        for x in 0..w {
            data.extend(if x < w / 2 {
                [200, 0, 0, 255]
            } else {
                [0, 0, 200, 255]
            });
        }
    }
    Arc::new(Image::new(w, h, data).unwrap())
}

/// A placement centred on the origin, `width` metres wide, square, unturned.
fn placed(width: f64) -> Placement {
    let mut placement = Placement::starting("img-x", 1.0, None).unwrap();
    placement.width_m = width;
    placement
}

/// The frame of `size` metres centred on the origin.
fn frame(size: f64) -> PlanFrame {
    PlanFrame {
        min_x: -size / 2.0,
        min_z: -size / 2.0,
        size_m: size,
    }
}

/// The RGB of macro pixel (`x`, `y`).
fn rgb(image: &Image, x: usize, y: usize) -> [u8; 3] {
    let at = (y * image.width() as usize + x) * 4;
    image.rgba()[at..at + 3].try_into().unwrap()
}

#[test]
fn the_mean_colour_is_the_average_of_the_halves() {
    let mean = SitePhoto::new(two_halves(8, 8), &placed(100.0)).mean_colour();
    assert!((mean[0] - 100.0).abs() < 0.5 && (mean[2] - 100.0).abs() < 0.5);
}

#[test]
fn the_mean_samples_a_big_photo_sparsely() {
    // Four million pixels still average to the same halves (the step skips pixels).
    let mean = SitePhoto::new(two_halves(2048, 2048), &placed(100.0)).mean_colour();
    assert!((mean[0] - 100.0).abs() < 1.0);
}

#[test]
fn the_photo_lands_where_it_is_placed() {
    // A 200 m photo in a 400 m frame: its left half is red, its right half is blue.
    let photo = SitePhoto::new(two_halves(16, 16), &placed(200.0));
    let image = photo.macro_image(&frame(400.0), 40, &[]);
    // Mid-way between the frame centre and the photo's edge on each side, 100 m from the centre.
    assert_eq!(rgb(&image, 15, 20), [200, 0, 0]);
    assert_eq!(rgb(&image, 25, 20), [0, 0, 200]);
}

#[test]
fn ground_beyond_the_photo_takes_its_average_colour() {
    let photo = SitePhoto::new(two_halves(16, 16), &placed(100.0));
    let image = photo.macro_image(&frame(400.0), 40, &[]);
    assert_eq!(rgb(&image, 1, 1), [100, 0, 100]);
    assert_eq!(rgb(&image, 38, 20), [100, 0, 100]);
}

#[test]
fn the_edge_fades_rather_than_cutting() {
    // Inside the fade (20 m of a 40 m fade, 30 m from the edge's centre line) the
    // colour sits between the photo's and the average.
    let photo = SitePhoto::new(two_halves(16, 16), &placed(200.0));
    let image = photo.macro_image(&frame(400.0), 400, &[]);
    // Column 110 is x = -89.5 m, 10.5 m inside the left edge: a quarter of the way.
    let r = rgb(&image, 110, 200)[0];
    assert!(r > 100 && r < 200, "{r}");
}

#[test]
fn a_turned_photo_turns_on_the_ground() {
    // Turned a quarter turn counter-clockwise, the left (red) half is now at the south.
    let mut turned = placed(200.0);
    turned.rotation_rad = std::f64::consts::FRAC_PI_2;
    let image = SitePhoto::new(two_halves(16, 16), &turned).macro_image(&frame(400.0), 40, &[]);
    // South is plan -y, which is world +z, which is the image's lower rows.
    assert_eq!(rgb(&image, 20, 25), [200, 0, 0]);
    assert_eq!(rgb(&image, 20, 15), [0, 0, 200]);
}

#[test]
fn the_photo_is_laid_north_up() {
    // A photo red on top, blue below: north (plan +y) is the image's upper rows.
    let mut data = Vec::new();
    for y in 0..8 {
        for _ in 0..8 {
            data.extend(if y < 4 {
                [200, 0, 0, 255]
            } else {
                [0, 0, 200, 255]
            });
        }
    }
    let photo = SitePhoto::new(Arc::new(Image::new(8, 8, data).unwrap()), &placed(200.0));
    let image = photo.macro_image(&frame(400.0), 40, &[]);
    assert_eq!(rgb(&image, 20, 15), [200, 0, 0]);
    assert_eq!(rgb(&image, 20, 25), [0, 0, 200]);
}

#[test]
fn equal_photos_compare_equal() {
    let image = two_halves(4, 4);
    let a = SitePhoto::new(Arc::clone(&image), &placed(100.0));
    assert_eq!(a, SitePhoto::new(image, &placed(100.0)));
}

#[test]
fn the_macro_side_is_twice_the_export_side_up_to_the_cap() {
    assert_eq!(macro_side(512), 1024);
    assert_eq!(macro_side(1024), MAX_MACRO_SIDE);
    assert_eq!(macro_side(4096), MAX_MACRO_SIDE);
    // Whole blocks, and never zero.
    assert!(macro_side(1).is_multiple_of(4));
    assert!(macro_side(0).is_multiple_of(4));
}

#[test]
fn the_photos_own_road_is_painted_over_with_the_ground_beside_it() {
    // A grey strip (the photo's road) across green ground, along z = 0; our road covers it.
    let mut data = Vec::new();
    for y in 0..16 {
        for _ in 0..16 {
            data.extend(if y == 8 {
                [90, 90, 90, 255]
            } else {
                [20, 160, 30, 255]
            });
        }
    }
    let photo = SitePhoto::new(Arc::new(Image::new(16, 16, data).unwrap()), &placed(160.0));
    let road = [
        Frame::flat(
            Vec3::new(-100.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            0.0,
            8.0,
            8.0,
        ),
        Frame::flat(
            Vec3::new(100.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            200.0,
            8.0,
            8.0,
        ),
    ];
    let plain = photo.macro_image(&frame(400.0), 80, &[]);
    let cleared = photo.macro_image(&frame(400.0), 80, &road);
    // The grey shows without our road and is green with it.
    assert!(rgb(&plain, 40, 40)[0] > 60);
    let ground = rgb(&cleared, 40, 40);
    assert!(ground[0] < 40 && ground[1] > 140);
}
