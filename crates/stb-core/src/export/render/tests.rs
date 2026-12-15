//! Unit tests for track drawing.

use super::*;
use crate::track::{CentrelineSource, OvalSpec};

/// A small oval: 100 m straights, 50 m radius, 10 m wide.
fn line() -> Centreline {
    OvalSpec {
        straight_m: 100.0,
        radius_m: 50.0,
        width_m: 10.0,
        spacing_m: 2.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap()
}

/// The pixel at `(x, y)`.
fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * image.width() + x) * 4) as usize;
    image.rgba()[at..at + 4].try_into().unwrap()
}

#[test]
fn bounds_cover_both_edges() {
    // Straights 100 m, turns diameter 100 m, 10 m wide: 100 + 100 + 10 across, 100 + 10 deep.
    let b = Bounds::of(&line());
    assert!((b.width() - 210.0).abs() < 0.5, "{}", b.width());
    assert!((b.depth() - 110.0).abs() < 0.5, "{}", b.depth());
}

#[test]
fn at_scale_is_one_pixel_per_metre_unless_too_big() {
    // 210 m + 2 * 20 margin = 250 px; with a 100 px cap the track gets 60 px, and the
    // whole image stays within the cap.
    let b = Bounds::of(&line());
    let full = MapView::at_scale(&b, 20.0, 4096.0);
    assert_eq!(full.px_per_m, 1.0);
    assert_eq!((full.width_px, full.height_px), (250, 150));
    let small = MapView::at_scale(&b, 20.0, 100.0);
    assert!((small.px_per_m - 60.0 / 210.5).abs() < 0.01);
    assert!(small.width_px <= 101 && small.height_px <= 101);
}

#[test]
fn projection_puts_the_bounds_inside_the_margin() {
    // The box's low corner lands at (margin, margin).
    let b = Bounds::of(&line());
    let view = MapView::at_scale(&b, 20.0, 4096.0);
    let (x, y) = view.project(Vec3::new(b.min_x, 0.0, b.min_z));
    assert!((x - 20.0).abs() < 1e-9 && (y - 20.0).abs() < 1e-9);
}

#[test]
fn fit_centres_the_track_in_the_requested_size() {
    // The image is exactly the requested size and the track's centre is its centre.
    let b = Bounds::of(&line());
    let view = MapView::fit(&b, 365, 192, 10.0);
    assert_eq!((view.width_px, view.height_px), (365, 192));
    let centre = Vec3::new(
        f64::midpoint(b.min_x, b.max_x),
        0.0,
        f64::midpoint(b.min_z, b.max_z),
    );
    let (x, y) = view.project(centre);
    assert!(
        (x - 182.5).abs() < 1.0 && (y - 96.0).abs() < 1.0,
        "({x}, {y})"
    );
}

#[test]
fn draws_the_road_on_the_background() {
    // A pixel on the start line is the road colour; the image corner is background.
    let l = line();
    let view = MapView::at_scale(&Bounds::of(&l), 20.0, 4096.0);
    let image = draw_track(&l, &view, [0, 0, 0, 0], [255, 255, 255, 255]);
    assert_eq!(
        (image.width(), image.height()),
        (view.width_px, view.height_px)
    );
    assert_eq!(pixel(&image, 0, 0), [0, 0, 0, 0]);
    let (x, y) = view.project(l.frames()[0].position);
    assert_eq!(pixel(&image, x as u32, y as u32), [255, 255, 255, 255]);
    // The inside of the oval (its centre) is not road.
    let b = Bounds::of(&l);
    let inside = view.project(Vec3::new(
        f64::midpoint(b.min_x, b.max_x),
        0.0,
        f64::midpoint(b.min_z, b.max_z),
    ));
    assert_eq!(
        pixel(&image, inside.0 as u32, inside.1 as u32),
        [0, 0, 0, 0]
    );
}

#[test]
fn thin_tracks_still_get_a_visible_line() {
    // A fit view with a tiny scale uses the minimum line width, so some pixels are drawn.
    let l = line();
    let view = MapView::fit(&Bounds::of(&l), 40, 20, 2.0);
    let image = draw_track(&l, &view, [0, 0, 0, 255], [255, 0, 0, 255]);
    assert!(image.rgba().chunks_exact(4).any(|p| p[0] == 255));
}
