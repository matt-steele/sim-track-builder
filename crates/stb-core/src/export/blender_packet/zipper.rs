//! The AC1 export folder as one zip, files at the root, the way the Blender project's
//! fixtures are packed.

use std::io::{Cursor, Write};

use zip::CompressionMethod;
use zip::write::SimpleFileOptions;

use crate::export::{ExportError, TrackFiles};

/// The folder's files as zip bytes, in path order. The stamp on each entry is fixed, so
/// the same folder always zips to the same bytes.
///
/// # Errors
/// [`ExportError::Io`] when the zip cannot be written.
pub fn zip_files(files: &TrackFiles) -> Result<Vec<u8>, ExportError> {
    // Step 1: a zip in memory, deflated, with the format's default (fixed) timestamp.
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    // Step 2: every file in path order, so the archive does not depend on build order.
    let mut sorted: Vec<_> = files.files.iter().collect();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    for file in sorted {
        writer
            .start_file(file.path.as_str(), options)
            .map_err(std::io::Error::from)?;
        writer.write_all(&file.bytes)?;
    }
    // Step 3: write the central directory and hand back the bytes.
    let done = writer.finish().map_err(std::io::Error::from)?;
    Ok(done.into_inner())
}

#[cfg(test)]
mod tests;
