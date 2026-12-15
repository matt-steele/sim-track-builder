//! Where the land is left out: the road, the pit lane and the drivable areas. Each
//! hole is a set of rings under the even-odd rule, so a circuit's road is its two
//! edge loops (inside exactly one of them is on the road). Rings are cut into
//! horizontal strips, so a point only tests the few edges that cross its strip.

use std::collections::HashMap;

use crate::layout::PlanPoint;

/// One hole: its rings' edges, bucketed by strip, and its bounding box.
#[derive(Debug, Clone)]
struct Hole {
    /// Lower-left corner of the box holding every ring.
    lo: PlanPoint,
    /// Upper-right corner of that box.
    hi: PlanPoint,
    /// Every edge of every ring.
    edges: Vec<(PlanPoint, PlanPoint)>,
    /// Per strip number, the edges whose height range touches it.
    strips: HashMap<i64, Vec<usize>>,
}

/// The holes the land leaves out, ready for fast inside tests.
#[derive(Debug, Clone)]
pub struct HoleIndex {
    /// Height of each strip, metres (north-south).
    strip_m: f64,
    /// The holes.
    holes: Vec<Hole>,
}

impl HoleIndex {
    /// An index of `holes` (each a set of rings) with strips `strip_m` tall.
    #[must_use]
    pub fn new(holes: &[Vec<Vec<PlanPoint>>], strip_m: f64) -> Self {
        let holes = holes
            .iter()
            .map(|rings| Hole::new(rings, strip_m))
            .collect();
        Self { strip_m, holes }
    }

    /// Whether `p` lies inside any hole.
    #[must_use]
    pub fn contains(&self, p: PlanPoint) -> bool {
        let strip = strip_of(p.1, self.strip_m);
        self.holes.iter().any(|h| h.contains(p, strip))
    }
}

/// The number of the strip holding north coordinate `y`.
fn strip_of(y: f64, strip_m: f64) -> i64 {
    (y / strip_m).floor() as i64
}

impl Hole {
    /// The hole made of `rings`, its edges bucketed into strips `strip_m` tall.
    fn new(rings: &[Vec<PlanPoint>], strip_m: f64) -> Self {
        // Every ring closes back to its first point.
        let edges: Vec<(PlanPoint, PlanPoint)> = rings
            .iter()
            .flat_map(|ring| {
                ring.iter()
                    .enumerate()
                    .map(|(i, &a)| (a, ring[(i + 1) % ring.len()]))
            })
            .collect();
        let mut hole = Self {
            lo: (f64::INFINITY, f64::INFINITY),
            hi: (f64::NEG_INFINITY, f64::NEG_INFINITY),
            edges,
            strips: HashMap::new(),
        };
        for (i, &(a, b)) in hole.edges.iter().enumerate() {
            hole.lo = (hole.lo.0.min(a.0), hole.lo.1.min(a.1));
            hole.hi = (hole.hi.0.max(a.0), hole.hi.1.max(a.1));
            let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
            for strip in strip_of(y0, strip_m)..=strip_of(y1, strip_m) {
                hole.strips.entry(strip).or_default().push(i);
            }
        }
        hole
    }

    /// Whether `p`, which lies in strip `strip`, is inside an odd number of rings.
    fn contains(&self, p: PlanPoint, strip: i64) -> bool {
        // Outside the box is outside every ring.
        if p.0 < self.lo.0 || p.0 > self.hi.0 || p.1 < self.lo.1 || p.1 > self.hi.1 {
            return false;
        }
        let Some(list) = self.strips.get(&strip) else {
            return false;
        };
        // Count edges that a ray from p towards +x crosses, as `point_in_ring` does.
        let crossings = list
            .iter()
            .filter(|&&i| {
                let (a, b) = self.edges[i];
                (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
            })
            .count();
        crossings % 2 == 1
    }
}

#[cfg(test)]
mod tests;
