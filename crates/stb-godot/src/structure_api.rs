//! Placed structures as seen from `GDScript` (T-047): the structures to draw on the map,
//! picking one, the Structures card's and inspector's edits, and the core's names and
//! limits for the controls (NFR-18). Like `lib.rs` this only converts types and runs
//! inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::scenery::StructureKind;
use stb_core::scenery::library;

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::decor::{ALL_CATEGORIES, AutoPlaceSummary};
use crate::session::{Session, StructureView};

/// A list of saved names as Godot strings.
fn names(list: Vec<&'static str>) -> PackedStringArray {
    list.into_iter().map(GString::from).collect()
}

/// A seed from `GDScript`'s signed integer: a negative one counts as 0.
fn seed_of(seed: i64) -> u64 {
    u64::try_from(seed).unwrap_or(0)
}

/// An Auto-place result as `{error, kept, replaced, added, skipped}` (`skipped` is words).
fn summary_dict(result: Result<AutoPlaceSummary, String>) -> VarDictionary {
    let mut d = VarDictionary::new();
    let (error, summary) = match result {
        Ok(summary) => (String::new(), summary),
        Err(error) => (error, AutoPlaceSummary::default()),
    };
    d.set("error", &GString::from(&error));
    d.set("kept", summary.kept as i64);
    d.set("replaced", summary.replaced as i64);
    d.set("added", summary.added as i64);
    d.set("skipped", &GString::from(&summary.skipped.join(", ")));
    d
}

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One structure as `{id, number, kind, at, rotation, width, depth, height, corners}`.
fn structure_dict(v: &StructureView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("kind", &GString::from(v.kind));
    d.set("at", Vector2::new(v.at[0], v.at[1]));
    d.set("rotationDeg", v.rotation_deg);
    d.set("widthM", v.width_m);
    d.set("depthM", v.depth_m);
    d.set("heightM", v.height_m);
    d.set("collides", v.collides);
    d.set("onRoad", v.on_road);
    d.set("model", &GString::from(v.model.as_deref().unwrap_or("")));
    let corners: PackedVector2Array = v.corners.iter().map(|c| Vector2::new(c[0], c[1])).collect();
    d.set("corners", &corners);
    d.set("category", &GString::from(v.category));
    d.set("locked", v.locked);
    d.set("origin", &GString::from(v.origin));
    // A sign's face as {text, ink, paper}; items with no face leave the key out.
    if let Some([text, ink, paper]) = &v.face {
        let mut face = VarDictionary::new();
        face.set("text", &GString::from(text));
        face.set("ink", &GString::from(ink));
        face.set("paper", &GString::from(paper));
        d.set("face", &face);
    }
    d.set("canShowImage", v.can_show_image);
    // The picture a sign shows, by its file name; others leave the key out.
    if let Some(image) = &v.image {
        d.set("image", &GString::from(image));
    }
    // A custom item's mesh id; other items leave the key out.
    if let Some(asset) = &v.asset {
        d.set("asset", &GString::from(asset));
    }
    d
}

/// Placed structure queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The Decor categories' save names, in listing order.
    #[func]
    fn decor_category_names() -> PackedStringArray {
        names(Session::decor_category_names())
    }

    /// The Decor categories' words, in listing order.
    #[func]
    fn decor_category_labels() -> PackedStringArray {
        names(Session::decor_category_labels())
    }

    /// The save names of the kinds in category `category`, in listing order.
    #[func]
    fn decor_kind_names(category: GString) -> PackedStringArray {
        names(Session::decor_kind_names(&category.to_string()))
    }

    /// The words for the kinds in category `category`, in listing order.
    #[func]
    fn decor_kind_labels(category: GString) -> PackedStringArray {
        names(Session::decor_kind_labels(&category.to_string()))
    }

    /// The most characters a sign's text may have.
    #[func]
    fn sign_max_chars() -> i64 {
        Session::sign_max_chars() as i64
    }

    /// Whether `text` can be put on a sign: short enough and every character drawable.
    #[func]
    fn sign_text_ok(text: GString) -> bool {
        Session::sign_text_ok(&text.to_string())
    }

    /// The lettering of `text` as `{lines, width}`: each line a `PackedVector2Array` in
    /// glyph heights (x right, y down, 0 to 1 tall), and the whole text's width.
    #[func]
    fn sign_strokes(text: GString) -> VarDictionary {
        let strokes = Session::sign_strokes(&text.to_string());
        let mut lines = VarArray::new();
        for line in &strokes.lines {
            let points: PackedVector2Array =
                line.iter().map(|p| Vector2::new(p[0], p[1])).collect();
            lines.push(&points.to_variant());
        }
        let mut d = VarDictionary::new();
        d.set("lines", &lines);
        d.set("width", strokes.width);
        d
    }

    /// Sets what sign `id` says and its colours. Returns "" or the reason.
    #[func]
    fn set_structure_face(
        &mut self,
        id: GString,
        text: GString,
        ink: GString,
        paper: GString,
    ) -> GString {
        outcome(self.session.set_structure_face(
            &id.to_string(),
            &text.to_string(),
            &ink.to_string(),
            &paper.to_string(),
        ))
    }

    /// Locks or unlocks item `id` against Auto-place. Returns "" or the reason.
    #[func]
    fn set_structure_locked(&mut self, id: GString, locked: bool) -> GString {
        outcome(self.session.set_structure_locked(&id.to_string(), locked))
    }

    /// What Auto-place would do for `category` (a category name, or `all`) with `seed`:
    /// `{error, kept, replaced, added, skipped}`. Changes nothing.
    #[func]
    fn auto_place_plan(&self, category: GString, seed: i64) -> VarDictionary {
        summary_dict(
            self.session
                .auto_place_plan(&category.to_string(), seed_of(seed)),
        )
    }

    /// Runs Auto-place as one undo step; returns what it did, as `auto_place_plan` does.
    #[func]
    fn auto_place_apply(&mut self, category: GString, seed: i64) -> VarDictionary {
        summary_dict(
            self.session
                .auto_place_apply(&category.to_string(), seed_of(seed)),
        )
    }

    /// The category name that stands for every category in the Auto-place calls.
    #[func]
    fn auto_place_all_name() -> GString {
        GString::from(ALL_CATEGORIES)
    }

    /// The structure kinds' save names, in chooser order.
    #[func]
    fn structure_kind_names() -> PackedStringArray {
        names(Session::structure_kind_names())
    }

    /// The structure kinds' words, in chooser order.
    #[func]
    fn structure_kind_labels() -> PackedStringArray {
        names(Session::structure_kind_labels())
    }

    /// The structure numbers' names, in inspector order.
    #[func]
    fn structure_field_names() -> PackedStringArray {
        names(Session::structure_field_names())
    }

    /// The least and most structure number `name` may be, as (x, y); (0, 0) for an unknown name.
    #[func]
    fn structure_field_range(name: GString) -> Vector2 {
        let (low, high) = Session::structure_field_range(&name.to_string()).unwrap_or_default();
        Vector2::new(low as f32, high as f32)
    }

    /// Every structure as `{id, number, kind, at, rotationDeg, widthM, depthM, heightM,
    /// corners}`, in the order added.
    #[func]
    fn structures(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.structures() {
            list.push(&structure_dict(&v).to_variant());
        }
        list
    }

    /// The id of the structure map position `at` is over (within `margin_m` of it), or "".
    #[func]
    fn structure_at(&self, at: Vector2, margin_m: f64) -> GString {
        self.session
            .structure_at(map(at), margin_m)
            .map_or_else(GString::new, |id| GString::from(&id))
    }

    /// Adds a structure of kind `kind` at map position `at`; returns `{id, error}` (one is empty).
    #[func]
    fn add_structure_at(&mut self, kind: GString, at: Vector2) -> VarDictionary {
        let (id, error) = match self.session.add_structure_at(&kind.to_string(), map(at)) {
            Ok(id) => (id, String::new()),
            Err(e) => (String::new(), e),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Moves structure `id` to map position `at`. Returns "" or the reason.
    #[func]
    fn move_structure(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_structure(&id.to_string(), map(at)))
    }

    /// Sets number `field` of structure `id`. Returns "" or the reason.
    #[func]
    fn set_structure_number(&mut self, id: GString, field: GString, value: f64) -> GString {
        outcome(
            self.session
                .set_structure_number(&id.to_string(), &field.to_string(), value),
        )
    }

    /// Changes structure `id` to kind `kind`. Returns "" or the reason.
    #[func]
    fn set_structure_kind(&mut self, id: GString, kind: GString) -> GString {
        outcome(
            self.session
                .set_structure_kind(&id.to_string(), &kind.to_string()),
        )
    }

    /// Sets whether cars collide with structure `id`. Returns "" or the reason.
    #[func]
    fn set_structure_collides(&mut self, id: GString, collides: bool) -> GString {
        outcome(
            self.session
                .set_structure_collides(&id.to_string(), collides),
        )
    }

    /// Sets whether structure `id` stands on the road surface (a bridge deck, the pit
    /// road) instead of the ground. Returns "" or the reason.
    #[func]
    fn set_structure_on_road(&mut self, id: GString, on_road: bool) -> GString {
        outcome(self.session.set_structure_on_road(&id.to_string(), on_road))
    }

    /// Sets structure `id`'s library model, or with "" clears it, and snaps it to the
    /// model's surface (T-252). Returns "" or the reason.
    #[func]
    fn set_structure_model(&mut self, id: GString, model: GString) -> GString {
        let model = model.to_string();
        let model = (!model.is_empty()).then_some(model.as_str());
        outcome(self.session.set_structure_model(&id.to_string(), model))
    }

    /// The library's model ids that suit a structure of `kind`, in listing order.
    #[func]
    fn models_for_kind(kind: GString) -> PackedStringArray {
        StructureKind::from_name(&kind.to_string())
            .map(|k| {
                library::models_of(k)
                    .iter()
                    .map(|m| GString::from(m.id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Removes structure `id`. Returns "" or the reason.
    #[func]
    fn remove_structure(&mut self, id: GString) -> GString {
        outcome(self.session.remove_structure(&id.to_string()))
    }
}
