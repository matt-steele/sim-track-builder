//! The background photo in the document (TRK-13, T-015): reading it from a file and
//! writing it back in the web app's format, and the edits the editor offers (add or
//! replace, move, turn, scale by a drag or by two marks, opacity, lock, hide,
//! remove). The photo lives in the world, so layout edits never touch it. Every
//! edit checks its arguments first, so a refused edit changes nothing.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::layout::PlanPoint;
use crate::photo::{
    ImageAsset, MAX_WIDTH_M, MIN_OPACITY, MIN_WIDTH_M, PhotoError, Placement, PlanBox,
};

/// Save field holding the photo's placement, as the web app names it.
pub const PHOTO_FIELD: &str = "background";
/// Field of an embedded asset holding its data URL, as the web app names it.
const DATA_URL_FIELD: &str = "dataUrl";

/// The background photo: where it lies, and its image. The image is `None` when the
/// file named one it did not hold (the web app shows nothing until it turns up).
#[derive(Debug, Clone, PartialEq)]
pub struct BackgroundPhoto {
    /// Where the photo lies and how it is drawn.
    pub placement: Placement,
    /// The image, shared between undo snapshots.
    pub image: Option<ImageAsset>,
}

impl From<PhotoError> for EditError {
    /// A photo refusal as an edit refusal, keeping its message.
    fn from(error: PhotoError) -> Self {
        Self::BadField(error.to_string())
    }
}

/// Takes the photo out of a save's extra fields, and its image out of the file's
/// `assets`, when the placement reads and is usable. Otherwise both stay where they
/// are, so saving writes them back as read.
pub(super) fn take_photo(
    extras: &mut Map<String, Value>,
    assets: &mut Option<Value>,
) -> Option<BackgroundPhoto> {
    // Step 1: the placement, made safe as the web app reads it.
    let raw = extras.get(PHOTO_FIELD)?;
    let placement = serde_json::from_value::<Placement>(raw.clone())
        .ok()?
        .sanitised()?;
    extras.remove(PHOTO_FIELD);
    // Step 2: its image, when the file embeds a usable one; the asset then moves out.
    let image = assets
        .as_ref()
        .and_then(|a| a.get(&placement.asset_id))
        .and_then(|asset| asset.get(DATA_URL_FIELD))
        .and_then(Value::as_str)
        .and_then(|url| ImageAsset::from_data_url(&placement.asset_id, url));
    if image.is_some() {
        take_asset(assets, &placement.asset_id);
    }
    Some(BackgroundPhoto { placement, image })
}

/// Removes asset `id` from the file's assets, dropping the map once it is empty.
fn take_asset(assets: &mut Option<Value>, id: &str) {
    if let Some(Value::Object(map)) = assets {
        map.remove(id);
        if map.is_empty() {
            *assets = None;
        }
    }
}

/// Checks that every number is usable.
fn finite(values: &[f64], what: &'static str) -> Result<(), PhotoError> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(PhotoError::BadNumber(what))
    }
}

impl Document {
    /// The background photo, if the track has one.
    #[must_use]
    pub fn photo(&self) -> Option<&BackgroundPhoto> {
        self.photo.as_ref()
    }

    /// Writes the photo's placement into a save, when there is one.
    pub(super) fn write_photo(&self, save: &mut Map<String, Value>) {
        if let Some(photo) = &self.photo {
            save.insert(PHOTO_FIELD.to_owned(), json!(photo.placement));
        }
    }

    /// The file's `assets`: those kept as read, plus the photo's image.
    pub(super) fn assets_value(&self) -> Option<Value> {
        // Start from the kept assets, then add the photo's own.
        let image = self.photo.as_ref().and_then(|p| p.image.as_ref());
        let Some(image) = image else {
            return self.meta.assets.clone();
        };
        let mut assets = match &self.meta.assets {
            Some(Value::Object(map)) => map.clone(),
            _ => Map::new(),
        };
        assets.insert(
            image.id().to_owned(),
            json!({ DATA_URL_FIELD: image.data_url() }),
        );
        Some(Value::Object(assets))
    }

    /// Adds a background photo, or replaces the one there is, sized to cover `track`
    /// (see [`Placement::starting`]). `aspect` is the image's height over width.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unusable aspect.
    pub fn set_photo(
        &mut self,
        image: ImageAsset,
        aspect: f64,
        track: Option<PlanBox>,
    ) -> Result<(), EditError> {
        let placement = Placement::starting(image.id(), aspect, track)?;
        self.photo = Some(BackgroundPhoto {
            placement,
            image: Some(image),
        });
        Ok(())
    }

    /// Removes the background photo.
    ///
    /// # Errors
    /// [`EditError::BadField`] when there is none.
    pub fn remove_photo(&mut self) -> Result<(), EditError> {
        self.photo
            .take()
            .map(|_| ())
            .ok_or(PhotoError::NoPhoto.into())
    }

    /// Runs `change` on a copy of the placement and keeps it. `placing` edits (move,
    /// turn, scale) are refused while the photo is locked.
    fn edit_photo(
        &mut self,
        placing: bool,
        change: impl FnOnce(&Placement) -> Result<Placement, PhotoError>,
    ) -> Result<(), EditError> {
        let photo = self.photo.as_mut().ok_or(PhotoError::NoPhoto)?;
        if placing && photo.placement.locked {
            return Err(PhotoError::Locked.into());
        }
        photo.placement = change(&photo.placement)?;
        Ok(())
    }

    /// Moves the photo's centre to plan point `centre`.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no photo, while locked, or for a bad number.
    pub fn move_photo(&mut self, centre: PlanPoint) -> Result<(), EditError> {
        self.edit_photo(true, |p| {
            finite(&[centre.0, centre.1], "centre")?;
            Ok(Placement {
                centre_x: centre.0,
                centre_y: centre.1,
                ..p.clone()
            })
        })
    }

    /// Turns the photo to `rotation_rad`, counter-clockwise.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no photo, while locked, or for a bad number.
    pub fn turn_photo(&mut self, rotation_rad: f64) -> Result<(), EditError> {
        self.edit_photo(true, |p| {
            finite(&[rotation_rad], "rotation")?;
            Ok(Placement {
                rotation_rad,
                ..p.clone()
            })
        })
    }

    /// Scales the photo to `width_m` about its centre.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no photo, while locked, or for a width outside
    /// [`MIN_WIDTH_M`]..=[`MAX_WIDTH_M`].
    pub fn scale_photo(&mut self, width_m: f64) -> Result<(), EditError> {
        self.edit_photo(true, |p| {
            finite(&[width_m], "width")?;
            if !(MIN_WIDTH_M..=MAX_WIDTH_M).contains(&width_m) {
                return Err(PhotoError::WidthOutOfRange(width_m));
            }
            Ok(Placement {
                width_m,
                ..p.clone()
            })
        })
    }

    /// Scales the photo so marks `a` and `b` are `distance_m` apart (T-015); see
    /// [`Placement::scaled_by_marks`].
    ///
    /// # Errors
    /// [`EditError::BadField`] with no photo, while locked, or for bad marks.
    pub fn scale_photo_by_marks(
        &mut self,
        a: PlanPoint,
        b: PlanPoint,
        distance_m: f64,
    ) -> Result<(), EditError> {
        self.edit_photo(true, |p| p.scaled_by_marks(a, b, distance_m))
    }

    /// Sets how solid the photo is drawn, [`MIN_OPACITY`] to 1. Allowed while locked.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no photo or for an opacity out of range.
    pub fn set_photo_opacity(&mut self, opacity: f64) -> Result<(), EditError> {
        self.edit_photo(false, |p| {
            if !(MIN_OPACITY..=1.0).contains(&opacity) {
                return Err(PhotoError::BadNumber("opacity"));
            }
            Ok(Placement {
                opacity,
                ..p.clone()
            })
        })
    }

    /// Locks or unlocks moving, turning and scaling the photo.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no photo.
    pub fn set_photo_locked(&mut self, locked: bool) -> Result<(), EditError> {
        self.edit_photo(false, |p| {
            Ok(Placement {
                locked,
                ..p.clone()
            })
        })
    }

    /// Hides or shows the photo; it keeps its place while hidden.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no photo.
    pub fn set_photo_hidden(&mut self, hidden: bool) -> Result<(), EditError> {
        self.edit_photo(false, |p| {
            Ok(Placement {
                hidden,
                ..p.clone()
            })
        })
    }
}

#[cfg(test)]
mod tests;
