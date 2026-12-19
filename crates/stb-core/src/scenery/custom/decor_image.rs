//! A picture the person put on a sign (T-277): a hoarding or banner shows their own PNG
//! or JPEG instead of lettering. Kept inside the track as a checked PNG, so it opens
//! anywhere, and shared by every sign that shows it. The person is responsible for
//! having the right to the pictures they load.

use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use super::image::to_png;
use super::loader::LoadError;
use super::mesh::MAX_MESH_FILE_BYTES;

/// Most pictures one track may carry, which bounds the file's size.
pub const MAX_DECOR_IMAGES: usize = 16;
/// Prefix of picture ids (`i1`, `i2`, ...).
pub const DECOR_IMAGE_ID_PREFIX: &str = "i";

/// A picture with the id signs refer to it by. Cloning shares the bytes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "SavedImage")]
pub struct DecorImage {
    /// Unique id within the document (`i1`, `i2`, ...).
    pub id: String,
    /// The file's name, shown in the card.
    pub name: String,
    /// The picture as a PNG file.
    pub png: Arc<Vec<u8>>,
}

/// A picture as saved.
#[derive(Serialize, Deserialize)]
struct SavedImage {
    /// The picture's id.
    id: String,
    /// The file's name.
    name: String,
    /// The PNG file, base64.
    png: String,
}

impl DecorImage {
    /// A picture called `id` from the file `name` holding `bytes` (PNG or JPEG).
    ///
    /// # Errors
    /// [`LoadError::TooLarge`] for a huge file, [`LoadError::Unreadable`] when it is
    /// not a good PNG or JPEG.
    pub fn from_file(id: &str, name: &str, bytes: &[u8]) -> Result<Self, LoadError> {
        if bytes.len() > MAX_MESH_FILE_BYTES {
            return Err(LoadError::TooLarge);
        }
        let png = to_png(bytes).map_err(LoadError::Unreadable)?;
        Ok(Self {
            id: id.to_owned(),
            name: name.to_owned(),
            png: Arc::new(png),
        })
    }
}

impl TryFrom<SavedImage> for DecorImage {
    type Error = LoadError;

    /// Decodes the PNG and checks it reads, so nothing unchecked comes out of a save file.
    fn try_from(saved: SavedImage) -> Result<Self, LoadError> {
        let png = STANDARD
            .decode(&saved.png)
            .map_err(|_| LoadError::Invalid("saved picture is not base64"))?;
        let image = Self::from_file(&saved.id, &saved.name, &png)?;
        Ok(image)
    }
}

impl Serialize for DecorImage {
    /// Packs the PNG next to the id and name.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        SavedImage {
            id: self.id.clone(),
            name: self.name.clone(),
            png: STANDARD.encode(self.png.as_slice()),
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
mod tests;
