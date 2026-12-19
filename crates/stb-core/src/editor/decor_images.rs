//! The pictures hoardings and banners show (T-277): kept in the document, saved inside
//! the track under [`IMAGES_FIELD`] so it opens anywhere, and shared by every sign that
//! shows one. Only pictures some sign still shows are written.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::scenery::custom::{DECOR_IMAGE_ID_PREFIX, DecorImage, MAX_DECOR_IMAGES};

/// Save field holding the sign pictures.
pub const IMAGES_FIELD: &str = "decorImages";

/// Takes the pictures out of a save's extra fields when they all read and check, and are
/// within [`MAX_DECOR_IMAGES`] with distinct ids. Otherwise the field stays an extra untouched.
pub(super) fn take_images(extras: &mut Map<String, Value>) -> Vec<DecorImage> {
    let Some(value) = extras.get(IMAGES_FIELD) else {
        return Vec::new();
    };
    let Ok(list) = serde_json::from_value::<Vec<DecorImage>>(value.clone()) else {
        return Vec::new();
    };
    let mut ids: Vec<&str> = list.iter().map(|i| i.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if list.len() > MAX_DECOR_IMAGES || ids.len() != list.len() {
        return Vec::new();
    }
    extras.remove(IMAGES_FIELD);
    list
}

impl Document {
    /// The sign pictures, in the order they were added.
    #[must_use]
    pub fn images(&self) -> &[DecorImage] {
        &self.images
    }

    /// The picture with id `id`, if there is one.
    #[must_use]
    pub fn image(&self, id: &str) -> Option<&DecorImage> {
        self.images.iter().find(|i| i.id == id)
    }

    /// Writes the pictures some sign shows into a save; with none, no field at all.
    pub(super) fn write_images(&self, save: &mut Map<String, Value>) {
        let shown = |id: &str| {
            self.structures
                .iter()
                .filter_map(|s| s.face.as_ref()?.image.as_deref())
                .any(|shown| shown == id)
        };
        let used: Vec<&DecorImage> = self.images.iter().filter(|i| shown(&i.id)).collect();
        if !used.is_empty() {
            save.insert(IMAGES_FIELD.to_owned(), json!(used));
        }
    }

    /// A fresh picture id: one past the largest `i<number>` in use.
    fn next_image_id(&self) -> String {
        let used = self.images.iter().filter_map(|i| {
            i.id.strip_prefix(DECOR_IMAGE_ID_PREFIX)?
                .parse::<u64>()
                .ok()
        });
        format!("{DECOR_IMAGE_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Makes sign `sign` show the picture in file `name` holding `bytes`, replacing the
    /// lettering (which is kept, to come back when the picture is taken off).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown or plain item, a file that is not a good
    /// picture, or at the limit on pictures.
    pub fn set_sign_image(
        &mut self,
        sign: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<(), EditError> {
        if self.images.len() >= MAX_DECOR_IMAGES {
            return Err(EditError::BadField(format!(
                "a track can have at most {MAX_DECOR_IMAGES} pictures"
            )));
        }
        let id = self.next_image_id();
        let image = DecorImage::from_file(&id, name, bytes)
            .map_err(|e| EditError::BadField(e.to_string()))?;
        // The picture is kept only when the sign accepts it.
        let mut next = self.clone();
        next.images.push(image);
        next.edit_structure(sign, |s| {
            if let Some(face) = s.face.as_mut() {
                face.image = Some(id);
            }
        })?;
        if next.structure_image(sign).is_none() {
            return Err(EditError::BadField(
                "only a hoarding or banner can show a picture".into(),
            ));
        }
        *self = next;
        Ok(())
    }

    /// Takes the picture off sign `sign`, which shows its lettering again.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown item.
    pub fn clear_sign_image(&mut self, sign: &str) -> Result<(), EditError> {
        self.edit_structure(sign, |s| {
            if let Some(face) = s.face.as_mut() {
                face.image = None;
            }
        })
    }

    /// The picture sign `sign` shows, if any.
    #[must_use]
    pub fn structure_image(&self, sign: &str) -> Option<&DecorImage> {
        let id = self
            .structures
            .iter()
            .find(|s| s.id == sign)?
            .face
            .as_ref()?
            .image
            .as_deref()?;
        self.image(id)
    }
}

impl Editor {
    /// Makes sign `sign` show a picture from a file, as one undo step.
    ///
    /// # Errors
    /// See [`Document::set_sign_image`].
    pub fn set_sign_image(
        &mut self,
        sign: &str,
        name: &str,
        bytes: &[u8],
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_sign_image(sign, name, bytes))
    }

    /// Takes the picture off sign `sign`, as one undo step.
    ///
    /// # Errors
    /// See [`Document::clear_sign_image`].
    pub fn clear_sign_image(&mut self, sign: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.clear_sign_image(sign))
    }
}

#[cfg(test)]
mod tests;
