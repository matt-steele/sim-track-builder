//! A rendered top-down picture of the exported scene, for `ui/preview.png` (T-197).
//!
//! The picture is drawn from the same meshes the `.kn5` holds, so it shows the road, kerbs,
//! pit lane, drivable areas, land, walls and paint exactly as exported. It is a plain
//! orthographic view from above: each surface has one flat colour, lit by a fixed sun so
//! slopes read as light and dark, and the highest surface at each pixel wins (so a bridge
//! hides the road under it).

use super::render::MapView;
use crate::kn5::{Kn5, NodeKind, Vertex};
use crate::texture::Image;

/// Colour of anything the picture has no surface for, RGBA (the sea beyond the land).
pub const BACKGROUND: [u8; 4] = [38, 42, 46, 255];
/// Surface mesh names (after their leading digits) and the colour each is drawn in.
/// The first prefix that matches wins, so longer names go before shorter ones.
const SURFACE_COLOURS: [(&str, [u8; 3]); 9] = [
    ("WALL", [168, 168, 160]),
    ("KERB", [196, 62, 52]),
    ("ROAD", [84, 86, 90]),
    ("PIT", [104, 106, 110]),
    ("RUNOFF", [128, 130, 134]),
    ("GRAVEL", [150, 142, 124]),
    ("SAND", [208, 186, 130]),
    ("GRASS", [78, 118, 62]),
    (super::super::scene::PAINT_MESH_PREFIX, [236, 236, 228]),
];
/// Direction towards the sun, not yet normalised: from the south-west and well above.
const SUN: [f32; 3] = [-0.4, 0.8, -0.45];
/// Shade range, so steep ground never goes black or white.
const SHADE_RANGE: (f32, f32) = (0.55, 1.25);
/// Height a pixel holds before any surface covers it, metres.
const NO_HEIGHT: f32 = f32::NEG_INFINITY;

/// The colour a mesh named `name` is drawn in, or `None` for meshes the picture skips
/// (trees, markers and anything else that is not a surface).
fn colour_for(name: &str) -> Option<[u8; 3]> {
    // Step 1: AC reads the leading digits as the physics id, so the surface key follows them.
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    // Step 2: take the first surface whose key starts the rest of the name.
    SURFACE_COLOURS
        .iter()
        .find(|(key, _)| rest.starts_with(key))
        .map(|&(_, colour)| colour)
}

/// How brightly a surface facing `normal` is lit, 1 for flat ground.
fn shade(normal: [f32; 3]) -> f32 {
    // Step 1: the sun as a unit vector.
    let len = SUN.iter().map(|c| c * c).sum::<f32>().sqrt();
    let dot = |n: [f32; 3]| n.iter().zip(SUN).map(|(a, b)| a * b / len).sum::<f32>();
    // Step 2: flat ground is the reference, so slopes are measured against it.
    let flat = dot([0.0, 1.0, 0.0]);
    (dot(normal) / flat).clamp(SHADE_RANGE.0, SHADE_RANGE.1)
}

/// The mean of three vertex normals, which is what shades a whole triangle.
fn face_normal(v: &[&Vertex; 3]) -> [f32; 3] {
    // Step 1: add the three normals axis by axis.
    let mut sum = [0.0_f32; 3];
    for vertex in v {
        for (s, n) in sum.iter_mut().zip(vertex.normal) {
            *s += n;
        }
    }
    // Step 2: scale to unit length; a degenerate sum falls back to straight up.
    let len = sum.iter().map(|c| c * c).sum::<f32>().sqrt();
    if len <= f32::EPSILON {
        [0.0, 1.0, 0.0]
    } else {
        sum.map(|c| c / len)
    }
}

/// Paints one triangle into `rgba`, keeping `height` as the highest surface per pixel.
fn paint_triangle(
    (rgba, height): (&mut [u8], &mut [f32]),
    view: &MapView,
    v: &[&Vertex; 3],
    colour: [u8; 3],
) {
    // Step 1: project the corners to pixels (X right, Z down, as the map).
    let px = v.map(|p| {
        let (x, y) = view.project(crate::math::Vec3::new(
            f64::from(p.position[0]),
            0.0,
            f64::from(p.position[2]),
        ));
        (x as f32, y as f32)
    });
    let area =
        (px[1].0 - px[0].0) * (px[2].1 - px[0].1) - (px[2].0 - px[0].0) * (px[1].1 - px[0].1);
    if area.abs() <= f32::EPSILON {
        return;
    }
    // Step 2: walk the pixels in the triangle's bounding box, clipped to the image.
    let (w, h) = (i64::from(view.width_px), i64::from(view.height_px));
    let min_x = px
        .iter()
        .map(|p| p.0)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as i64;
    let max_x = (px.iter().map(|p| p.0).fold(f32::MIN, f32::max).ceil() as i64).min(w - 1);
    let min_y = px
        .iter()
        .map(|p| p.1)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as i64;
    let max_y = (px.iter().map(|p| p.1).fold(f32::MIN, f32::max).ceil() as i64).min(h - 1);
    let lit = shade(face_normal(v));
    let rgb = colour.map(|c| (f32::from(c) * lit).clamp(0.0, 255.0) as u8);
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            // Step 3: barycentric weights of the pixel centre; outside the triangle any is negative.
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let w0 = ((px[1].0 - cx) * (px[2].1 - cy) - (px[2].0 - cx) * (px[1].1 - cy)) / area;
            let w1 = ((px[2].0 - cx) * (px[0].1 - cy) - (px[0].0 - cx) * (px[2].1 - cy)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }
            // Step 4: the highest surface wins the pixel.
            let top = w0 * v[0].position[1] + w1 * v[1].position[1] + w2 * v[2].position[1];
            let at = (y * w + x) as usize;
            if top > height[at] {
                height[at] = top;
                rgba[at * 4..at * 4 + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
        }
    }
}

/// Draws the scene `kn5` from above in `view`, for `ui/preview.png`.
///
/// Node transforms are ignored: every surface mesh must hang under the identity root, as
/// the scene builder places them (only markers carry matrices, and they are skipped).
///
/// # Panics
/// Never for a valid view; the image is sized from the view.
#[must_use]
pub fn draw_preview(kn5: &Kn5, view: &MapView) -> Image {
    // Step 1: start from the background with nothing drawn.
    let pixels = (view.width_px * view.height_px) as usize;
    let mut rgba: Vec<u8> = BACKGROUND
        .iter()
        .copied()
        .cycle()
        .take(pixels * 4)
        .collect();
    let mut height = vec![NO_HEIGHT; pixels];
    // Step 2: paint every visible surface mesh, triangle by triangle.
    for node in kn5.root.walk() {
        let NodeKind::Mesh(mesh) = &node.kind else {
            continue;
        };
        let Some(colour) = colour_for(&node.name).filter(|_| node.active && mesh.visible) else {
            continue;
        };
        for tri in mesh.indices.chunks_exact(3) {
            let corners = tri.iter().map(|&i| mesh.vertices.get(usize::from(i)));
            if let Some(v) = corners.collect::<Option<Vec<&Vertex>>>() {
                paint_triangle((&mut rgba, &mut height), view, &[v[0], v[1], v[2]], colour);
            }
        }
    }
    Image::new(view.width_px, view.height_px, rgba).expect("view sizes the image exactly")
}

#[cfg(test)]
mod tests;
