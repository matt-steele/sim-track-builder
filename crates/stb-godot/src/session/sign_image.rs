//! Sign pictures in the Decor card (T-277): putting the person's own PNG or JPEG on a
//! hoarding or banner, taking it off again, and the picture the inspector previews.

use std::path::Path;

use stb_core::scenery::custom::MAX_MESH_FILE_BYTES;

use super::{Session, describe_error};

/// The bytes of the picture file at `path` and its name, when it is an ordinary file
/// small enough to read.
fn read_picture(path: &str) -> Result<(String, Vec<u8>), String> {
    let path = Path::new(path);
    let cannot = |e: std::io::Error| format!("cannot open the file: {e}");
    let meta = std::fs::metadata(path).map_err(cannot)?;
    // Only an ordinary file, checked before reading (a pipe or a device could block).
    if !meta.is_file() {
        return Err("cannot open the file: it is not an ordinary file".to_owned());
    }
    if meta.len() > MAX_MESH_FILE_BYTES as u64 {
        return Err("the file is too large".to_owned());
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    Ok((name, std::fs::read(path).map_err(cannot)?))
}

impl Session {
    /// The picture file extensions the card offers, lower case without the dot.
    #[must_use]
    pub fn sign_image_extensions() -> Vec<&'static str> {
        vec!["png", "jpg", "jpeg"]
    }

    /// Makes sign `id` show the picture in the file at `path` (one undo step).
    ///
    /// # Errors
    /// The reason, as text: an unreadable or unsupported file, or a sign that cannot show one.
    pub fn set_sign_image_file(&mut self, id: &str, path: &str) -> Result<(), String> {
        let (name, bytes) = read_picture(path)?;
        let now = self.now();
        self.editor
            .set_sign_image(id, &name, &bytes, now)
            .map_err(describe_error)
    }

    /// Takes the picture off sign `id`, which shows its lettering again (one undo step).
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn clear_sign_image(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .clear_sign_image(id, now)
            .map_err(describe_error)
    }

    /// The PNG file of the picture sign `id` shows; empty when it shows none.
    #[must_use]
    pub fn sign_image_png(&self, id: &str) -> Vec<u8> {
        self.editor
            .document()
            .structure_image(id)
            .map_or_else(Vec::new, |image| image.png.as_ref().clone())
    }
}

#[cfg(test)]
mod tests;
