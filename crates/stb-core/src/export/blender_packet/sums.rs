//! SHA-256 checksums of the packet's files, in the format `sha256sum -c` reads.

use std::fmt::Write;

use sha2::{Digest, Sha256};

use crate::export::TrackFile;

/// The SHA-256 of `bytes` as lower-case hex.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    // Hash the bytes, then spell each of the 32 result bytes as two hex digits.
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// One line per file, `<hash>  <path>` (two spaces, as `sha256sum` writes it).
#[must_use]
pub fn sums_text(files: &[TrackFile]) -> String {
    let mut text = String::new();
    for file in files {
        let _ = writeln!(text, "{}  {}", sha256_hex(&file.bytes), file.path);
    }
    text
}

#[cfg(test)]
mod tests;
