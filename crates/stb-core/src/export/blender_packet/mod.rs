//! The Blender Toolkit work packet (T-244): the files the Blender project needs to
//! start from a track, in one folder. The contract document, its height grid, the
//! schema it follows, the AC1 export as a zip, the photo-free save the packet was built
//! from, a README and the SHA-256 of each, so a copy can be checked.

mod readme;
mod sums;
mod zipper;

use serde_json::Value;

pub use readme::readme_text;
pub use sums::{sha256_hex, sums_text};
pub use zipper::zip_files;

use super::{
    ExportError, HEIGHTMAP_FILE, Intermediate, SCHEMA_VERSION, TrackFile, TrackFiles, write_files,
};
use crate::editor::BuiltTrack;
use std::path::{Path, PathBuf};

/// The schema the packet's document follows, copied into the packet so it is self-contained.
const SCHEMA_TEXT: &str =
    include_str!("../../../../../docs/schema/stb-intermediate/0.1.1/schema.json");
/// Suffix of the packet's folder name after the track id.
pub const PACKET_FOLDER_SUFFIX: &str = "_blender";
/// Suffix of the contract document's name after the track id.
pub const DOCUMENT_SUFFIX: &str = ".stb-intermediate.json";
/// Suffix of the AC1 zip's name after the track id.
pub const ZIP_SUFFIX: &str = "_ac.zip";
/// Suffix of the photo-free save's name after the track id.
pub const SAVE_SUFFIX: &str = "_photofree.stbtrack";
/// Name of the README.
pub const README_NAME: &str = "README.md";
/// Name of the checksum list, in the format `sha256sum -c` reads.
pub const SUMS_NAME: &str = "SHA256SUMS";

/// The name the packet gives the schema file: `stb-intermediate.schema.<version>.json`.
#[must_use]
pub fn schema_name() -> String {
    format!("stb-intermediate.schema.{SCHEMA_VERSION}.json")
}

/// Every file of the packet for track `built`, in the order they are listed in the
/// checksums: the contract, the height grid when there is one, the schema, the AC zip
/// and the photo-free save, then the README and `SHA256SUMS`, which describe those.
///
/// `source_save` is the text of the photo-free `.stbtrack` the packet was built from.
///
/// # Errors
/// [`ExportError::Io`] when the zip cannot be made, [`ExportError::Verify`] when the
/// document cannot be written as text.
pub fn packet_files(
    built: &BuiltTrack,
    contract: &Intermediate,
    source_save: &str,
) -> Result<Vec<TrackFile>, ExportError> {
    let id = &built.files.id;
    // Step 1: the data files, which the README and the checksums describe.
    let mut files = vec![TrackFile {
        path: format!("{id}{DOCUMENT_SUFFIX}"),
        bytes: document_bytes(&contract.document)?,
    }];
    if let Some(heights) = &contract.heights {
        files.push(TrackFile {
            path: HEIGHTMAP_FILE.to_owned(),
            bytes: heights.clone(),
        });
    }
    files.push(TrackFile {
        path: schema_name(),
        bytes: SCHEMA_TEXT.as_bytes().to_vec(),
    });
    files.push(TrackFile {
        path: format!("{id}{ZIP_SUFFIX}"),
        bytes: zip_files(&built.files)?,
    });
    files.push(TrackFile {
        path: format!("{id}{SAVE_SUFFIX}"),
        bytes: source_save.as_bytes().to_vec(),
    });
    // Step 2: the README says what the data files hold.
    let readme = readme_text(&contract.document, &files);
    files.push(TrackFile {
        path: README_NAME.to_owned(),
        bytes: readme.into_bytes(),
    });
    // Step 3: the checksums cover everything above, the README included.
    let sums = sums_text(&files);
    files.push(TrackFile {
        path: SUMS_NAME.to_owned(),
        bytes: sums.into_bytes(),
    });
    Ok(files)
}

/// The document as compact JSON text with a final newline.
fn document_bytes(document: &Value) -> Result<Vec<u8>, ExportError> {
    let mut text = serde_json::to_string(document)
        .map_err(|e| ExportError::Verify(format!("the contract document: {e}")))?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// Writes the packet for `built` into `<out_dir>/<id>_blender/`, returning that folder.
///
/// # Errors
/// See [`packet_files`]; [`ExportError::Io`] when a file cannot be written.
pub fn write_packet(
    out_dir: &Path,
    built: &BuiltTrack,
    contract: &Intermediate,
    source_save: &str,
) -> Result<PathBuf, ExportError> {
    let files = TrackFiles {
        id: format!("{}{PACKET_FOLDER_SUFFIX}", built.files.id),
        files: packet_files(built, contract, source_save)?,
    };
    write_files(out_dir, &files)
}

#[cfg(test)]
mod tests;
