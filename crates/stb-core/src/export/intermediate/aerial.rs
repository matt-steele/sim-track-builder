//! The aerial (site) photo: the image the author traced the track over, written as a
//! file beside the contract document, and the placement that lets the Blender side
//! drape it over the terrain.

use serde_json::{Value, json};

use super::numbers::{POSITION_DIGITS, round};
use crate::editor::Editor;
use crate::export::TrackFile;

/// Suffix of the image file's name after the track id; the extension follows.
pub const AERIAL_SUFFIX: &str = "_aerial";
/// Media types the photo may have, with the file extension each is written with.
const EXTENSIONS: [(&str, &str); 3] = [
    ("image/jpeg", "jpg"),
    ("image/png", "png"),
    ("image/webp", "webp"),
];

/// Decimals kept for the photo's turn, radians.
const ROTATION_DIGITS: i32 = 6;

/// The aerial photo's description for the contract and its image file, when the track
/// has a photo whose image is held in the save. A photo whose image the save did not
/// hold has nothing to hand over, so it is left out.
#[must_use]
pub fn aerial_photo(editor: &Editor, track_id: &str) -> Option<(Value, TrackFile)> {
    // Step 1: the photo, its image bytes and the extension its type is written with.
    let photo = editor.document().photo()?;
    let image = photo.image.as_ref()?;
    let bytes = image.bytes()?;
    let media_type = image.media_type();
    let extension = EXTENSIONS
        .iter()
        .find(|(known, _)| *known == media_type)
        .map(|(_, ext)| *ext)?;
    // Step 2: the file, named after the track.
    let file = format!("{track_id}{AERIAL_SUFFIX}.{extension}");
    // Step 3: where it lies on the plan, as the editor draws it.
    let p = &photo.placement;
    let value = json!({
        "file": file,
        "mediaType": media_type,
        "centreM": [round(p.centre_x, POSITION_DIGITS), round(p.centre_y, POSITION_DIGITS)],
        "widthM": round(p.width_m, POSITION_DIGITS),
        "heightM": round(p.width_m * p.aspect, POSITION_DIGITS),
        "rotationRad": round(p.rotation_rad, ROTATION_DIGITS),
    });
    Some((value, TrackFile { path: file, bytes }))
}

#[cfg(test)]
mod tests;
