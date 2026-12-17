//! Land terrain points as the UI sees and edits them (ground model, L 3/4): each
//! point's place on the map, height and radius; picking one under the pointer; and
//! the edits, each an undo step with drags merged. Map positions are world `x`, `z`,
//! which is exactly how terrain points are stored.

use stb_core::ground::{DEFAULT_RADIUS_M, LandBlend, Relief};

use super::{Session, describe_error};

/// Height a point gets when it is added on the map, metres: enough to see at once.
pub const NEW_POINT_HEIGHT_M: f64 = 5.0;

/// One terrain point for the map and the inspector.
#[derive(Debug, Clone, PartialEq)]
pub struct LandPointView {
    /// The point's id.
    pub id: String,
    /// 1-based number in the order the points were added, for labels.
    pub number: usize,
    /// Map position (world `x`, `z`), metres.
    pub at: [f32; 2],
    /// Height of its bump, metres.
    pub height_m: f64,
    /// Radius of its bump, metres.
    pub radius_m: f64,
    /// Whether the radius is under the pointed limit (T-215).
    pub pointed: bool,
}

impl Session {
    /// Every terrain point, in the order they were added.
    #[must_use]
    pub fn land_points(&self) -> Vec<LandPointView> {
        self.editor
            .document()
            .terrain_points()
            .iter()
            .enumerate()
            .map(|(i, p)| LandPointView {
                id: p.id.clone(),
                number: i + 1,
                at: [p.x as f32, p.z as f32],
                height_m: p.height_m,
                radius_m: p.radius_m,
                pointed: p.is_pointed(),
            })
            .collect()
    }

    /// The id of the terrain point nearest map position `at`, within `radius_m` of its centre.
    #[must_use]
    pub fn land_point_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        // Distance to each point's centre; the nearest one in reach wins.
        self.editor
            .document()
            .terrain_points()
            .iter()
            .map(|p| ((p.x - at[0]).hypot(p.z - at[1]), &p.id))
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id.clone())
    }

    /// Adds a terrain point at map position `at`, [`NEW_POINT_HEIGHT_M`] high with the
    /// default radius; returns its id.
    ///
    /// # Errors
    /// A refused edit (too many points, a position out of range), as text.
    pub fn add_land_point_at(&mut self, at: [f64; 2]) -> Result<String, String> {
        let now = self.now();
        self.editor
            .add_terrain_point((at[0], at[1]), NEW_POINT_HEIGHT_M, DEFAULT_RADIUS_M, now)
            .map_err(describe_error)
    }

    /// Moves terrain point `id` to map position `at`. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or a position out of range, as text.
    pub fn move_land_point(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        let now = self.now();
        self.editor
            .move_terrain_point(id, (at[0], at[1]), now)
            .map_err(describe_error)
    }

    /// Sets terrain point `id`'s height. One slider drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or a height out of range, as text.
    pub fn set_land_height(&mut self, id: &str, height_m: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_terrain_height(id, height_m, now)
            .map_err(describe_error)
    }

    /// Sets terrain point `id`'s radius. One slider drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or a radius out of range, as text.
    pub fn set_land_radius(&mut self, id: &str, radius_m: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_terrain_radius(id, radius_m, now)
            .map_err(describe_error)
    }

    /// The track's land falloff settings (T-164).
    #[must_use]
    pub fn land_blend(&self) -> LandBlend {
        self.editor.document().land_blend()
    }

    /// Sets the track's land falloff settings. One slider drag is one undo step.
    ///
    /// # Errors
    /// A value out of range, as text; nothing changes then.
    pub fn set_land_blend(&mut self, blend: LandBlend) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_land_blend(blend, now)
            .map_err(describe_error)
    }

    /// The track's generated relief (T-042), or None when it has none.
    #[must_use]
    pub fn relief(&self) -> Option<Relief> {
        self.editor.document().relief()
    }

    /// Turns the generated relief on with `relief`'s settings, changes them, or turns it
    /// off (None). One slider drag is one undo step.
    ///
    /// # Errors
    /// A value out of range, as text; nothing changes then.
    pub fn set_relief(&mut self, relief: Option<Relief>) -> Result<(), String> {
        let now = self.now();
        self.editor.set_relief(relief, now).map_err(describe_error)
    }

    /// Removes terrain point `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_land_point(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_terrain_point(id, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
