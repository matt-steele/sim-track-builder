//! Placed structures as the UI sees and edits them (T-047): each one's place, turn and
//! size on the map, picking one under the pointer, and the edits, each an undo step
//! with drags merged. Map positions are world `x`, `z`, which is how structures are
//! stored, so a click on the map is the structure's centre.

use stb_core::editor::StructureField;
use stb_core::scenery::custom::DecorImage;
use stb_core::scenery::{DecorOrigin, Structure, StructureKind};

use super::{Session, describe_error};

/// One decor item for the map and the inspector.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // A plain view of flags the inspector shows; the bridge copies each.
pub struct StructureView {
    /// The structure's id.
    pub id: String,
    /// 1-based number in the order the structures were added, for labels.
    pub number: usize,
    /// Its kind's saved name, the tag the Blender stage reads.
    pub kind: &'static str,
    /// Map position of its centre (world `x`, `z`), metres.
    pub at: [f32; 2],
    /// Turn of its front, degrees clockwise on the map.
    pub rotation_deg: f64,
    /// Length along its front, metres.
    pub width_m: f64,
    /// Depth front to back, metres.
    pub depth_m: f64,
    /// Height, metres.
    pub height_m: f64,
    /// Whether cars collide with it.
    pub collides: bool,
    /// Whether it stands on the road surface (a bridge deck, the pit road) instead of the ground.
    pub on_road: bool,
    /// The footprint's four corners on the map, going round from the front-left.
    pub corners: [[f32; 2]; 4],
    /// Its Decor category's saved name (T-267).
    pub category: &'static str,
    /// Whether Auto-place must leave it alone.
    pub locked: bool,
    /// Who placed it: `"hand"`, or `"auto"` when Auto-place made it and nothing touched it since.
    pub origin: &'static str,
    /// A sign's text, ink and paper colours; `None` for an item with no face (T-269).
    pub face: Option<[String; 3]>,
    /// The id of the mesh a custom item draws (T-276); `None` for other items.
    pub asset: Option<String>,
    /// The id of the library model it is drawn with (T-252); `None` draws plain boxes.
    pub model: Option<String>,
    /// The file name of the picture a sign shows (T-277); `None` for lettering or no face.
    pub image: Option<String>,
    /// Whether the item can show a picture: a hoarding or banner.
    pub can_show_image: bool,
}

/// The view of `s`, numbered `number`.
fn view_of(number: usize, s: &Structure, image: Option<&str>) -> StructureView {
    StructureView {
        id: s.id.clone(),
        number,
        kind: s.kind.name(),
        at: [s.x as f32, s.z as f32],
        rotation_deg: s.rotation_deg,
        width_m: s.width_m,
        depth_m: s.depth_m,
        height_m: s.height_m,
        collides: s.collides,
        on_road: s.on_road,
        model: s.model.clone(),
        corners: s.footprint().map(|(x, z)| [x as f32, z as f32]),
        category: s.kind.category().name(),
        locked: s.locked,
        origin: if s.origin == DecorOrigin::Auto {
            "auto"
        } else {
            "hand"
        },
        face: s
            .face
            .as_ref()
            .map(|f| [f.text.clone(), f.ink.clone(), f.paper.clone()]),
        asset: s.asset.clone(),
        image: image.map(str::to_owned),
        can_show_image: s.kind.shows_image(),
    }
}

/// Whether map position `at` is within `margin_m` of `s`'s footprint.
fn is_over(s: &Structure, at: [f64; 2], margin_m: f64) -> bool {
    // Step 1: the point in the structure's own frame, undoing its turn.
    let (sin, cos) = s.rotation_deg.to_radians().sin_cos();
    let (dx, dz) = (at[0] - s.x, at[1] - s.z);
    let (u, v) = (dx * cos + dz * sin, -dx * sin + dz * cos);
    // Step 2: inside the half sizes, grown by the margin.
    u.abs() <= s.width_m / 2.0 + margin_m && v.abs() <= s.depth_m / 2.0 + margin_m
}

impl Session {
    /// The structure kinds' saved names, in chooser order.
    #[must_use]
    pub fn structure_kind_names() -> Vec<&'static str> {
        StructureKind::ALL.iter().map(|k| k.name()).collect()
    }

    /// The structure kinds' words, in chooser order.
    #[must_use]
    pub fn structure_kind_labels() -> Vec<&'static str> {
        StructureKind::ALL.iter().map(|k| k.label()).collect()
    }

    /// The structure numbers' names, in inspector order.
    #[must_use]
    pub fn structure_field_names() -> Vec<&'static str> {
        StructureField::ALL.iter().map(|f| f.name()).collect()
    }

    /// The least and most structure number `name` may be; `None` for an unknown name.
    #[must_use]
    pub fn structure_field_range(name: &str) -> Option<(f64, f64)> {
        StructureField::from_name(name).map(StructureField::range)
    }

    /// Every structure, in the order they were added.
    #[must_use]
    pub fn structures(&self) -> Vec<StructureView> {
        self.editor
            .document()
            .structures()
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let picture = self.editor.document().structure_image(&s.id);
                view_of(i + 1, s, picture.map(image_name))
            })
            .collect()
    }

    /// The id of the structure `at` is over (within `margin_m` of its footprint); the one
    /// whose centre is nearest wins when they overlap.
    #[must_use]
    pub fn structure_at(&self, at: [f64; 2], margin_m: f64) -> Option<String> {
        self.editor
            .document()
            .structures()
            .iter()
            .filter(|s| is_over(s, at, margin_m))
            .min_by(|a, b| {
                let dist = |s: &Structure| (s.x - at[0]).hypot(s.z - at[1]);
                dist(a).total_cmp(&dist(b))
            })
            .map(|s| s.id.clone())
    }

    /// Adds a structure of kind `kind` (a saved name) at map position `at`; returns its id.
    ///
    /// # Errors
    /// An unknown kind, too many structures or a position out of range, as text.
    pub fn add_structure_at(&mut self, kind: &str, at: [f64; 2]) -> Result<String, String> {
        let kind = StructureKind::from_name(kind).ok_or_else(|| format!("no structure {kind}"))?;
        let now = self.now();
        self.editor
            .add_structure(kind, (at[0], at[1]), now)
            .map_err(describe_error)
    }

    /// Moves structure `id` to map position `at`. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or a position out of range, as text.
    pub fn move_structure(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        let now = self.now();
        self.editor
            .move_structure(id, (at[0], at[1]), now)
            .map_err(describe_error)
    }

    /// Sets number `field` (a name from [`Self::structure_field_names`]) of structure `id`.
    /// One slider drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or field, or a value out of range, as text.
    pub fn set_structure_number(
        &mut self,
        id: &str,
        field: &str,
        value: f64,
    ) -> Result<(), String> {
        let field = StructureField::from_name(field).ok_or_else(|| format!("no number {field}"))?;
        let now = self.now();
        self.editor
            .set_structure_field(id, field, value, now)
            .map_err(describe_error)
    }

    /// Changes what structure `id` stands in for, to the kind named `kind`.
    ///
    /// # Errors
    /// An unknown id or kind, as text.
    pub fn set_structure_kind(&mut self, id: &str, kind: &str) -> Result<(), String> {
        let kind = StructureKind::from_name(kind).ok_or_else(|| format!("no structure {kind}"))?;
        let now = self.now();
        self.editor
            .set_structure_kind(id, kind, now)
            .map_err(describe_error)
    }

    /// Sets whether cars collide with structure `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn set_structure_collides(&mut self, id: &str, collides: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_structure_collides(id, collides, now)
            .map_err(describe_error)
    }

    /// Sets whether structure `id` stands on the road surface instead of the ground.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn set_structure_on_road(&mut self, id: &str, on_road: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_structure_on_road(id, on_road, now)
            .map_err(describe_error)
    }

    /// Sets structure `id`'s library model (`None` clears it) and snaps it to the surface
    /// the model stands on (T-252).
    ///
    /// # Errors
    /// An unknown id or model, or one for another kind, as text.
    pub fn set_structure_model(&mut self, id: &str, model: Option<&str>) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_structure_model(id, model, now)
            .map_err(describe_error)
    }

    /// Removes structure `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_structure(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_structure(id, now)
            .map_err(describe_error)
    }
}

/// The file name a picture goes by in the inspector.
fn image_name(image: &DecorImage) -> &str {
    &image.name
}

#[cfg(test)]
mod tests;
