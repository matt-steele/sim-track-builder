//! The track's picker details as seen from `GDScript` (B-09): the field list for the
//! Export settings' "Track details" group, and setting one. Like `lib.rs` this only
//! converts types and runs inside Godot, so the `GDScript` unit tests in `godot/tests/`
//! cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;

/// Track details for the Export settings.
#[godot_api(secondary)]
impl TrackSession {
    /// The track's name, empty when it has none.
    #[func]
    fn track_name(&self) -> GString {
        self.session.name().into()
    }

    /// Every detail as `{name, label, hint, multiline, value}`, in display order.
    #[func]
    fn track_details(&self) -> VarArray {
        let mut list = VarArray::new();
        for row in self.session.track_detail_rows() {
            let mut d = VarDictionary::new();
            d.set("name", row.name);
            d.set("label", row.label);
            d.set("hint", row.hint);
            d.set("multiline", row.multiline);
            d.set("value", &GString::from(&row.value));
            list.push(&d.to_variant());
        }
        list
    }

    /// Sets the detail `name` (a `name` from `track_details`) to `text`. Returns an
    /// empty string, or the reason it was refused.
    #[func]
    fn set_track_detail(&mut self, name: GString, text: GString) -> GString {
        outcome(
            self.session
                .set_track_detail(&name.to_string(), &text.to_string()),
        )
    }

    /// Whether the export puts a wall round the edge of the land.
    #[func]
    fn boundary_wall(&self) -> bool {
        self.session.boundary_wall()
    }

    /// Turns the boundary wall on or off. Returns an empty string, or the reason it was refused.
    #[func]
    fn set_boundary_wall(&mut self, on: bool) -> GString {
        outcome(self.session.set_boundary_wall(on))
    }

    /// The biome names a track can pick, after Auto.
    #[func]
    fn biomes(&self) -> PackedStringArray {
        self.session
            .biomes()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The saved biome; empty is Auto.
    #[func]
    fn biome(&self) -> GString {
        GString::from(&self.session.biome())
    }

    /// Picks the biome (empty for Auto). Returns an empty string, or the reason it was refused.
    #[func]
    fn set_biome(&mut self, name: GString) -> GString {
        outcome(self.session.set_biome(&name.to_string()))
    }

    /// The line under the biome picker: what Auto does, or the notice for an unlisted saved biome.
    #[func]
    fn biome_note(&self) -> GString {
        GString::from(&self.session.biome_note())
    }

    /// The performance preset names, lightest first.
    #[func]
    fn performance_presets(&self) -> PackedStringArray {
        self.session
            .performance_presets()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The performance preset the export is built for.
    #[func]
    fn performance_preset(&self) -> GString {
        GString::from(&self.session.performance_preset())
    }

    /// Picks the performance preset. Returns an empty string, or the reason it was refused.
    #[func]
    fn set_performance_preset(&mut self, name: GString) -> GString {
        outcome(self.session.set_performance_preset(&name.to_string()))
    }

    /// What the track may use of the export's budget after the cars' reserve, as a sentence.
    #[func]
    fn performance_budget_summary(&self) -> GString {
        GString::from(&self.session.performance_budget_summary())
    }

    /// The custom performance overrides as `{name, label, hint, min, max, value}`.
    /// Set one with `set_track_detail` using its `name`; empty clears it.
    #[func]
    fn performance_overrides(&self) -> VarArray {
        let mut list = VarArray::new();
        for row in self.session.performance_override_rows() {
            let mut d = VarDictionary::new();
            d.set("name", row.name);
            d.set("label", row.label);
            d.set("hint", row.hint);
            d.set("min", row.min);
            d.set("max", row.max);
            d.set("value", &GString::from(&row.value));
            list.push(&d.to_variant());
        }
        list
    }

    /// The track id and folder the last export used, as `{id, folder}`; each is
    /// empty before the first export.
    #[func]
    fn export_target(&self) -> VarDictionary {
        let (id, folder) = self.session.export_target();
        let mut target = VarDictionary::new();
        target.set("id", &GString::from(&id));
        target.set("folder", &GString::from(&folder));
        target
    }

    /// Remembers where this track exports to, saved with the track. Returns an
    /// empty string, or the reason it was refused.
    #[func]
    fn set_export_target(&mut self, id: GString, folder: GString) -> GString {
        outcome(
            self.session
                .set_export_target(&id.to_string(), &folder.to_string()),
        )
    }
}
