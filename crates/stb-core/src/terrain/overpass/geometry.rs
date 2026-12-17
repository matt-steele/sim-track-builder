//! Plan geometry of a road's samples for finding where it passes over itself: distances
//! along the road, and how close segments and points lie to one another.

use super::RoadSample;

/// Plan distance along `samples` to each sample from the first, metres.
pub(super) fn distances_along(samples: &[RoadSample]) -> Vec<f64> {
    let mut along = Vec::with_capacity(samples.len());
    let mut total = 0.0;
    for (i, s) in samples.iter().enumerate() {
        if i > 0 {
            let p = samples[i - 1].position;
            total += (s.position.x - p.x).hypot(s.position.z - p.z);
        }
        along.push(total);
    }
    along
}

/// The plan distance between the segments `p`-`q` and `a`-`b`, metres: zero where they
/// cross, otherwise the least distance from an end of one to the other.
pub(super) fn segments_apart(
    p: &RoadSample,
    q: &RoadSample,
    a: &RoadSample,
    b: &RoadSample,
) -> f64 {
    // Each segment's ends on opposite sides of the other's line: they cross.
    let side = |o: &RoadSample, e: &RoadSample, x: &RoadSample| {
        (e.position.x - o.position.x) * (x.position.z - o.position.z)
            - (e.position.z - o.position.z) * (x.position.x - o.position.x)
    };
    if side(p, q, a) * side(p, q, b) < 0.0 && side(a, b, p) * side(a, b, q) < 0.0 {
        return 0.0;
    }
    [
        closest(p, a, b).1,
        closest(q, a, b).1,
        closest(a, p, q).1,
        closest(b, p, q).1,
    ]
    .into_iter()
    .fold(f64::INFINITY, f64::min)
}

/// How far along the segment from `a` to `b` (0 to 1) lies the point closest in plan
/// to `p`, and the plan distance to it, metres.
pub(super) fn closest(p: &RoadSample, a: &RoadSample, b: &RoadSample) -> (f64, f64) {
    let (dx, dz) = (b.position.x - a.position.x, b.position.z - a.position.z);
    let len2 = dx * dx + dz * dz;
    let t = if len2 > 0.0 {
        (((p.position.x - a.position.x) * dx + (p.position.z - a.position.z) * dz) / len2)
            .clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (cx, cz) = (a.position.x + dx * t, a.position.z + dz * t);
    (t, (p.position.x - cx).hypot(p.position.z - cz))
}
