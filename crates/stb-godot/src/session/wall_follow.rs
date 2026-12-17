//! Which road a dragged wall end follows (T-185): the stretch of road within a drag's
//! reach of the end, and the spot on the centreline the end stands at, so the map can
//! show what the end will and will not snap to. Map coordinates are metres, x east
//! and y south.

use stb_core::editor::WallEnd;
use stb_core::layout::offset_point;

use super::Session;
use super::wall::{WALL_END, WALL_HANDLE_SEPARATOR, WALL_START};
use super::wall_edit::DRAG_REACH_M;

/// Spacing of the points along the highlighted stretch, metres.
const FOLLOW_STEP_M: f64 = 10.0;

/// The road a wall end follows while it is dragged.
#[derive(Debug, Clone, PartialEq)]
pub struct WallFollow {
    /// The centreline within the drag's reach either side of the end, in driving order.
    pub stretch: Vec<[f32; 2]>,
    /// Where the end stands on the centreline.
    pub anchor: [f32; 2],
}

impl Session {
    /// The centreline point at distance `s` along the lap as a map position.
    fn centre_point(&self, s: f64) -> [f32; 2] {
        let pose = self.editor.layout().track_at(s).pose;
        let (x, y) = offset_point(&pose, 0.0);
        [x as f32, -y as f32]
    }

    /// The road wall end `handle` (`w1/start`) follows: `None` for an unknown handle
    /// or an end whose element is gone.
    #[must_use]
    pub fn wall_follow(&self, handle: &str) -> Option<WallFollow> {
        // Step 1: which wall and which end.
        let (id, end) = handle.split_once(WALL_HANDLE_SEPARATOR)?;
        let end = match end {
            WALL_START => WallEnd::Start,
            WALL_END => WallEnd::End,
            _ => return None,
        };
        let s = self.wall_end_s(id, end)?;
        // Step 2: the window the drag searches, held to an open road's ends and
        // wrapped over a circuit's start line.
        let layout = self.editor.layout();
        let (low, high) = (s - DRAG_REACH_M, s + DRAG_REACH_M);
        let (low, high) = if layout.closed {
            (low, high)
        } else {
            (low.max(0.0), high.min(layout.length_m))
        };
        // Step 3: sample it, always ending exactly at the window's far end.
        let steps = ((high - low) / FOLLOW_STEP_M).ceil().max(1.0) as usize;
        let stretch = (0..=steps)
            .map(|i| {
                let at = (low + (high - low) * i as f64 / steps as f64).rem_euclid(layout.length_m);
                self.centre_point(at)
            })
            .collect();
        Some(WallFollow {
            stretch,
            anchor: self.centre_point(s),
        })
    }
}

#[cfg(test)]
mod tests;
