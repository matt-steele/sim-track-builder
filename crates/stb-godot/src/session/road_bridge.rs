//! The bridge where the track passes over itself, as the UI sees and edits it (T-220).

use serde_json::Value;
use stb_core::editor::{FieldInfo, road_bridge_fields, road_tunnel_fields};
use stb_core::pit::{Bridge, Tunnel};

use super::{Session, describe_error};

impl Session {
    /// The road bridge's settings with their values, in card order, then the tunnel's
    /// (T-192), which the card sets through the same call.
    #[must_use]
    pub fn road_bridge_fields(&self) -> Vec<FieldInfo> {
        let mut fields = road_bridge_fields(&self.road_bridge());
        fields.extend(road_tunnel_fields(&self.road_tunnel()));
        fields
    }

    /// The tunnel built under the road's bridge decks.
    #[must_use]
    pub fn road_tunnel(&self) -> Tunnel {
        self.editor.document().road_tunnel()
    }

    /// The bridge built where the road passes over itself.
    #[must_use]
    pub fn road_bridge(&self) -> Bridge {
        self.editor.document().road_bridge()
    }

    /// Sets the road bridge setting `name` (a `name` from [`Session::road_bridge_fields`], bridge or tunnel).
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
