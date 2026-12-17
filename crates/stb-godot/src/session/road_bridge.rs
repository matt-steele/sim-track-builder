//! The bridge where the track passes over itself, as the UI sees and edits it (T-220).

use serde_json::Value;
use stb_core::editor::{FieldInfo, road_bridge_fields};
use stb_core::pit::Bridge;

use super::{Session, describe_error};

impl Session {
    /// The road bridge's settings with their values, in card order.
    #[must_use]
    pub fn road_bridge_fields(&self) -> Vec<FieldInfo> {
        road_bridge_fields(&self.road_bridge())
    }

    /// The bridge built where the road passes over itself.
    #[must_use]
    pub fn road_bridge(&self) -> Bridge {
        self.editor.document().road_bridge()
    }

    /// Sets the road bridge setting `name` (a `name` from [`Session::road_bridge_fields`]).
    ///
    /// # Errors
    /// The reason, as text for the UI; nothing changes then.
    pub fn set_road_bridge_field(&mut self, name: &str, value: &Value) -> Result<(), String> {
        let number = value
            .as_f64()
            .ok_or_else(|| format!("`{name}` must be a number"))?;
        let now = self.now();
        self.editor
            .set_road_bridge_field(name, number, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
