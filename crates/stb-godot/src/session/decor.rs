//! The Decor card's extras (T-267, T-269): the categories and the kinds under each, the
//! sign face and lock edits, and the strokes the live sign preview draws. The placement
//! and move edits are in `structures.rs`; this adds what the categories need.

use stb_core::scenery::{
    DecorCategory, MAX_FACE_CHARS, SignFace, StructureKind, can_draw, text_strokes, text_width,
};

mod auto_place;

pub use auto_place::{ALL_CATEGORIES, AutoPlaceSummary};

use super::{Session, describe_error};

/// One sign's lettering for the preview: every polyline as map-free (x, y) points in
/// glyph heights, and the width of the whole text in glyph heights.
#[derive(Debug, Clone, PartialEq)]
pub struct SignStrokes {
    /// The polylines, laid out left to right from `x = 0`.
    pub lines: Vec<Vec<[f32; 2]>>,
    /// Width of the text, glyph heights.
    pub width: f32,
}

impl Session {
    /// The Decor categories' saved names, in listing order.
    #[must_use]
    pub fn decor_category_names() -> Vec<&'static str> {
        DecorCategory::ALL.iter().map(|c| c.name()).collect()
    }

    /// The Decor categories' words, in listing order.
    #[must_use]
    pub fn decor_category_labels() -> Vec<&'static str> {
        DecorCategory::ALL.iter().map(|c| c.label()).collect()
    }

    /// The saved names of the kinds in category `category` (empty for an unknown one).
    #[must_use]
    pub fn decor_kind_names(category: &str) -> Vec<&'static str> {
        category_kinds(category).iter().map(|k| k.name()).collect()
    }

    /// The words for the kinds in category `category` (empty for an unknown one).
    #[must_use]
    pub fn decor_kind_labels(category: &str) -> Vec<&'static str> {
        category_kinds(category).iter().map(|k| k.label()).collect()
    }

    /// Sets what sign `id` says and its colours (`#rrggbb`). Typing merges into one undo step.
    ///
    /// # Errors
    /// An unknown id, an item that is not a sign, text that cannot be drawn or a bad
    /// colour, as text.
    pub fn set_structure_face(
        &mut self,
        id: &str,
        text: &str,
        ink: &str,
        paper: &str,
    ) -> Result<(), String> {
        // Typing keeps the picture the sign shows, if any.
        let image = self
            .editor
            .document()
            .structures()
            .iter()
            .find(|s| s.id == id)
            .and_then(|s| s.face.as_ref()?.image.clone());
        let face = SignFace {
            text: text.to_owned(),
            ink: ink.to_owned(),
            paper: paper.to_owned(),
            image,
        };
        let now = self.now();
        self.editor
            .set_structure_face(id, face, now)
            .map_err(describe_error)
    }

    /// Locks or unlocks item `id` against Auto-place.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn set_structure_locked(&mut self, id: &str, locked: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_structure_locked(id, locked, now)
            .map_err(describe_error)
    }

    /// The most characters a sign's text may have.
    #[must_use]
    pub fn sign_max_chars() -> usize {
        MAX_FACE_CHARS
    }

    /// Whether `text` fits and every character can be drawn.
    #[must_use]
    pub fn sign_text_ok(text: &str) -> bool {
        text.chars().count() <= MAX_FACE_CHARS && text.chars().all(can_draw)
    }

    /// The lettering of `text` for the live preview.
    #[must_use]
    pub fn sign_strokes(text: &str) -> SignStrokes {
        SignStrokes {
            lines: text_strokes(text)
                .into_iter()
                .map(|line| {
                    line.into_iter()
                        .map(|[x, y]| [x as f32, y as f32])
                        .collect()
                })
                .collect(),
            width: text_width(text) as f32,
        }
    }
}

/// The kinds in the category saved as `name`.
fn category_kinds(name: &str) -> Vec<StructureKind> {
    DecorCategory::ALL
        .into_iter()
        .find(|c| c.name() == name)
        .map(DecorCategory::kinds)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
