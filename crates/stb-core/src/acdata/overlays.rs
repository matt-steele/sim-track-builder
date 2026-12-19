//! `data/overlays.ini`: the checkpoints of AC's hotlap challenge (Time Attack, T-193).
//!
//! AC's Time Attack crashes while it sets up (`TimeAttack::TimeAttack` ->
//! `evaluateTimeFromTrackSpline`) on tracks without this file. Mugello's file holds
//! `[MAIN] OVERLAYS_COUNT`, then one `[CHECKPOINT_n]` per checkpoint: the world
//! position on the road, an `OFFSET` (sideways, up, along) where the gate overlay is
//! drawn, its `WIDTH` and `HEIGHT`, and an `ORIENTATION` that points back against the
//! direction of travel (checked against Mugello's AI line at each checkpoint).

use super::ini::IniWriter;
use crate::math::Vec3;

/// Width of the checkpoint overlay, metres (every Mugello checkpoint).
pub const CHECKPOINT_WIDTH_M: f64 = 15.0;
/// Height of the checkpoint overlay, metres (every Mugello checkpoint).
pub const CHECKPOINT_HEIGHT_M: f64 = 1.5;
/// How high above the road the overlay is drawn, metres (Mugello's `OFFSET` y).
pub const CHECKPOINT_RAISE_M: f64 = 3.0;

/// One Time Attack checkpoint: a point on the road and the direction cars cross it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Checkpoint {
    /// Where it sits on the road, metres.
    pub position: Vec3,
    /// The direction of travel there (unit vector).
    pub forward: Vec3,
}

/// Components smaller than this are written as 0, so rounding noise (a heading of
/// 2.8e-16) never prints as a 20-digit decimal AC's reader may not expect.
const NOISE: f32 = 1e-6;

/// A vector as Mugello writes it: `x ,y ,z`. Noise snaps to zero, which also turns a
/// negative zero into a plain one, so a flat road never reads `-0`.
fn vector(v: [f32; 3]) -> String {
    let [x, y, z] = v.map(|c| if c.abs() < NOISE { 0.0 } else { c });
    format!("{x} ,{y} ,{z}")
}

/// `overlays.ini` text for `checkpoints`, in the order cars meet them.
#[must_use]
pub fn overlays_ini(checkpoints: &[Checkpoint]) -> String {
    // The count first, then one section per checkpoint in Mugello's key order.
    let mut ini = IniWriter::default();
    ini.section("MAIN")
        .entry("OVERLAYS_COUNT", checkpoints.len());
    let offset = Vec3::new(0.0, CHECKPOINT_RAISE_M, 0.0).to_f32();
    for (index, c) in checkpoints.iter().enumerate() {
        // The overlay faces the oncoming car, so it points against the travel.
        ini.section(&format!("CHECKPOINT_{index}"))
            .entry("WORLD_POSITION", vector(c.position.to_f32()))
            .entry("OFFSET", vector(offset))
            .entry("WIDTH", CHECKPOINT_WIDTH_M)
            .entry("HEIGHT", CHECKPOINT_HEIGHT_M)
            .entry("ORIENTATION", vector((-c.forward).to_f32()));
    }
    ini.finish()
}

#[cfg(test)]
mod tests;
