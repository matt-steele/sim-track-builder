//! Where the hotlap challenge's checkpoints go (T-193): AC's Time Attack crashes while it
//! sets up on a track without them (see [`overlays_ini`](crate::acdata::overlays_ini)).
//! Like Mugello's three, the first sits on the timing line and the rest share out the
//! timed run: a lap from the timing line, or a point-to-point road from its start gate
//! to its finish gate.

use super::SceneSpec;
use crate::acdata::Checkpoint;
use crate::track::Centreline;

/// Where the checkpoints sit, as shares of the timed run from its start (Mugello's are
/// at about 0, 0.25 and 0.56 of its lap).
pub const CHECKPOINT_SHARES: [f64; 3] = [0.0, 1.0 / 3.0, 2.0 / 3.0];

/// The Time Attack checkpoints for the road `line` built with `spec`, in the order cars
/// meet them.
#[must_use]
pub fn time_attack_checkpoints(line: &Centreline, spec: &SceneSpec) -> Vec<Checkpoint> {
    // The timed run: start gate to finish gate on an open road, else a lap from the timing line.
    let (start_m, run_m) = match spec.ends {
        Some(ends) => (ends.start_m, ends.finish_m - ends.start_m),
        None => (spec.timing_start * line.length(), line.length()),
    };
    CHECKPOINT_SHARES
        .iter()
        .map(|share| {
            // `sample_at` wraps round a lap and holds to an open road's ends.
            let frame = line.sample_at(start_m + share * run_m);
            Checkpoint {
                position: frame.position,
                forward: frame.forward,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
