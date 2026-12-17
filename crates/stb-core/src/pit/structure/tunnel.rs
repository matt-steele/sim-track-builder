//! The tunnel under a bridge deck where the road passes under itself (T-192): the lower
//! road's covered stretch gets a roof slab flush under the deck and a wall along each
//! side, standing from the road up to the roof. What headroom is left depends on how far
//! the deck stands over the road, so a stretch with less than [`MIN_HEADROOM_M`] is left
//! open as a bridge.

use super::build::{FOOT_SINK_M, SLAB_TOP_GAP_M, edge_heights, section};
use super::{Beam, Part, PitStructure, Section};
use crate::pit::bridge::Bridge;
use crate::pit::tunnel::Tunnel;
use crate::terrain::{Overpasses, TunnelSpec};
use crate::track::Frame;

/// Least clear height a tunnel may leave over the road, metres (a car's roof and a
/// wing: the 4.5 m most sims give a tunnel less a margin for the banking).
pub const MIN_HEADROOM_M: f64 = 4.0;

/// What a deck must stand over the road under it for a tunnel to fit, metres: the
/// headroom, the roof slab and the deck's own slab.
#[must_use]
pub fn tunnel_spec(bridge: &Bridge, tunnel: &Tunnel) -> TunnelSpec {
    TunnelSpec {
        min_depth_m: MIN_HEADROOM_M
            + tunnel.roof_thickness_m
            + bridge.deck_thickness_m
            + SLAB_TOP_GAP_M,
    }
}

/// One frame of a tunnel: where the road is and how high the roof's top stands.
struct Bay<'a> {
    /// The lower road's frame.
    frame: &'a Frame,
    /// The roof's top, which is the deck slab's underside above it, metres.
    ceiling_m: f64,
}

impl Bay<'_> {
    /// The room between the road's higher edge and the roof's underside, metres.
    fn headroom_m(&self, tunnel: &Tunnel) -> f64 {
        let (l, r) = edge_heights(self.frame);
        self.ceiling_m - tunnel.roof_thickness_m - l.max(r)
    }

    /// How far out from the road's centre a wall's inner face stands on each side.
    fn inner_m(&self, tunnel: &Tunnel) -> (f64, f64) {
        (
            self.frame.half_width_left + tunnel.side_gap_m,
            self.frame.half_width_right + tunnel.side_gap_m,
        )
    }

    /// The roof slab's section across the whole tunnel.
    fn roof(&self, tunnel: &Tunnel) -> Section {
        let (l, r) = self.inner_m(tunnel);
        let top = self.ceiling_m;
        let reach = (l + tunnel.wall_thickness_m, -(r + tunnel.wall_thickness_m));
        section(
            self.frame,
            reach,
            (top, top),
            (tunnel.roof_thickness_m, tunnel.roof_thickness_m),
        )
    }

    /// The section of the left (`left`) or right wall, from just under the road's edge to
    /// the roof's top.
    fn wall(&self, left: bool, tunnel: &Tunnel) -> Section {
        let (l, r) = self.inner_m(tunnel);
        let (l_y, r_y) = edge_heights(self.frame);
        let (inner, edge_y) = if left { (l, l_y) } else { (-r, r_y) };
        let outer = inner + inner.signum() * tunnel.wall_thickness_m;
        // A section runs from the left to the right.
        let (from, to) = if left { (outer, inner) } else { (inner, outer) };
        let top = self.ceiling_m;
        let drop = top - (edge_y - FOOT_SINK_M);
        section(self.frame, (from, to), (top, top), (drop, drop))
    }
}

/// The beams of every tunnel on the road made of `frames`, under the decks of `overpasses`
/// (found with [`tunnel_spec`]), made to `bridge`'s deck and `tunnel`'s settings; none
/// where the road runs under no deck or `tunnel` builds nothing.
#[must_use]
pub fn tunnel_beams(
    frames: &[Frame],
    overpasses: &Overpasses,
    bridge: &Bridge,
    tunnel: &Tunnel,
) -> PitStructure {
    if !tunnel.is_built() {
        return Vec::new();
    }
    let n = frames.len();
    let mut beams = Vec::new();
    for (first, count) in overpasses.covered_runs() {
        // Step 1: each frame with the roof's top under the deck above it.
        let bays: Vec<Bay> = (0..count)
            .filter_map(|k| {
                let at = (first + k) % n;
                let deck_m = overpasses.covered_under_m(at)?;
                Some(Bay {
                    frame: &frames[at],
                    ceiling_m: deck_m - SLAB_TOP_GAP_M - bridge.deck_thickness_m,
                })
            })
            .collect();
        // Step 2: a stretch too shallow for the headroom stays an open bridge.
        let tight = bays.iter().any(|b| b.headroom_m(tunnel) < MIN_HEADROOM_M);
        if bays.len() < 2 || tight {
            continue;
        }
        // Step 3: the roof and the two walls along it.
        beams.push(beam(Part::Roof, bays.iter().map(|b| b.roof(tunnel))));
        for left in [true, false] {
            beams.push(beam(
                Part::TunnelWall,
                bays.iter().map(|b| b.wall(left, tunnel)),
            ));
        }
    }
    beams
}

/// A beam of `part` through `sections`.
fn beam(part: Part, sections: impl Iterator<Item = Section>) -> Beam {
    Beam {
        part,
        sections: sections.collect(),
    }
}

#[cfg(test)]
mod tests;
