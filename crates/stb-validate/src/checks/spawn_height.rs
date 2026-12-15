//! Spawn dummies stand on the ground: each grid slot, pit box and the hotlap start
//! has collision ground straight below it, is not inside that ground, and is not so
//! high that the car drops onto the track (T-070).
//!
//! The AC track guide puts spawns 1 to 2 m above the road and warns that too low
//! can cause problems. Kunos's Mugello stands its spawns 0.56 to 0.71 m above the
//! collision ground, and our early exports at 0 m drove, so only a spawn below the
//! ground is an error; one higher than the guide's 2 m is a warning.

use stb_core::math::Vec3;

use super::markers::{HOTLAP, PIT_PREFIX, START_PREFIX, numbered};
use super::parsed_kn5s;
use crate::check::{Check, Finding};
use crate::geometry::placed_dummies;
use crate::road_surface::RoadSurface;
use crate::track::TrackFolder;

/// A spawn this close below the ground still stands on it (mesh rounding), metres.
pub const SPAWN_TOLERANCE_M: f64 = 0.05;
/// Ground less than this above a spawn has the car inside it; higher ground is
/// another level over it, such as a bridge, metres.
pub const BURIED_REACH_M: f64 = 2.0;
/// Highest a spawn should stand above the ground (the AC track guide's 1 to 2 m), metres.
pub const MAX_SPAWN_CLEARANCE_M: f64 = 2.0;

/// Checks the spawn dummies stand on the collision ground.
pub struct SpawnHeight;

impl Check for SpawnHeight {
    fn id(&self) -> &'static str {
        "spawn-height"
    }

    fn description(&self) -> &'static str {
        "grid, pit and hotlap spawns stand on the collision ground, not inside it or high above it"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Models that fail to parse are the kn5 check's to report; with no ground there is nothing to stand on.
        let kn5s: Vec<_> = parsed_kn5s(track).collect();
        let ground = RoadSurface::ground_from_kn5s(kn5s.iter().map(|(_, k)| *k));
        if ground.is_empty() {
            return Vec::new();
        }
        let mut stands = Stands::default();
        for (file, kn5) in &kn5s {
            for dummy in placed_dummies(&kn5.root)
                .into_iter()
                .filter(|d| is_spawn(&d.name))
            {
                stands.add(file, dummy.name, stand(&ground, dummy.position));
            }
        }
        stands.findings()
    }
}

/// Whether `name` is a dummy a car spawns at: a grid slot, a pit box or the hotlap start.
#[must_use]
pub fn is_spawn(name: &str) -> bool {
    name == HOTLAP || numbered(name, START_PREFIX).is_some() || numbered(name, PIT_PREFIX).is_some()
}

/// How a spawn stands relative to the ground straight below or above it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stand {
    /// On or above the ground, by this many metres.
    Above(f64),
    /// Inside the ground, this many metres under its surface.
    Buried(f64),
    /// No collision ground below it.
    NoGround,
}

/// How a spawn at `position` stands on `ground`.
#[must_use]
pub fn stand(ground: &RoadSurface, position: Vec3) -> Stand {
    // Heights come lowest first: split them into the ground under the spawn and over it.
    let heights = ground.heights_at(position.x, position.z);
    let top = position.y + SPAWN_TOLERANCE_M;
    let over = heights.iter().copied().find(|h| *h > top);
    if let Some(h) = over.filter(|h| *h - position.y < BURIED_REACH_M) {
        return Stand::Buried(h - position.y);
    }
    heights
        .iter()
        .copied()
        .rfind(|h| *h <= top)
        .map_or(Stand::NoGround, |h| Stand::Above((position.y - h).max(0.0)))
}

/// Spawns grouped by problem, so 24 buried pit boxes are one finding, not 24.
#[derive(Debug, Default)]
struct Stands {
    /// The model holding the first spawn seen, for the findings' file.
    file: String,
    /// Spawns inside the ground and how deep.
    buried: Vec<(String, f64)>,
    /// Spawns with no ground below.
    floating: Vec<String>,
    /// Spawns higher than [`MAX_SPAWN_CLEARANCE_M`] and how high.
    high: Vec<(String, f64)>,
}

impl Stands {
    /// Records how spawn `name` in model `file` stands.
    fn add(&mut self, file: &str, name: String, stand: Stand) {
        if self.file.is_empty() {
            file.clone_into(&mut self.file);
        }
        match stand {
            Stand::Buried(depth) => self.buried.push((name, depth)),
            Stand::NoGround => self.floating.push(name),
            Stand::Above(height) if height > MAX_SPAWN_CLEARANCE_M => {
                self.high.push((name, height));
            }
            Stand::Above(_) => {}
        }
    }

    /// One finding per problem found, naming the spawns in sorted order.
    fn findings(mut self) -> Vec<Finding> {
        // The tree is walked in no useful order, so sort the names for stable reports.
        self.buried.sort_by(|a, b| a.0.cmp(&b.0));
        self.floating.sort();
        self.high.sort_by(|a, b| a.0.cmp(&b.0));
        let mut out = Vec::new();
        if let Some((name, depth)) = worst(&self.buried) {
            out.push(Finding::error(
                &self.file,
                format!(
                    "{} inside the ground, deepest {name} at {depth:.2} m under it: {}",
                    count(self.buried.len()),
                    names(&self.buried)
                ),
            ));
        }
        if !self.floating.is_empty() {
            out.push(Finding::error(
                &self.file,
                format!(
                    "{} over no collision ground: {}",
                    count(self.floating.len()),
                    self.floating.join(", ")
                ),
            ));
        }
        if let Some((name, height)) = worst(&self.high) {
            out.push(Finding::warning(
                &self.file,
                format!(
                    "{} more than {MAX_SPAWN_CLEARANCE_M} m above the ground, highest {name} at {height:.1} m: {}",
                    count(self.high.len()),
                    names(&self.high)
                ),
            ));
        }
        out
    }
}

/// The entry with the largest value.
fn worst(list: &[(String, f64)]) -> Option<&(String, f64)> {
    list.iter().max_by(|a, b| a.1.total_cmp(&b.1))
}

/// The names in `list`, comma separated.
fn names(list: &[(String, f64)]) -> String {
    list.iter()
        .map(|(n, _)| n.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// "1 spawn is" or "3 spawns are".
fn count(n: usize) -> String {
    if n == 1 {
        "1 spawn is".to_owned()
    } else {
        format!("{n} spawns are")
    }
}

#[cfg(test)]
mod tests;
