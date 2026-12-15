//! The built-in preset layouts: the web app's `presets/tracks/*.stbtrack`, compiled
//! in so the app and its tests never depend on files beside the binary.

use super::document::Document;
use super::file::{OpenError, open_file};

/// The preset files, in menu order.
const PRESETS: [&str; 7] = [
    include_str!("../../../../presets/tracks/01-hairpin-onto-long-straight.stbtrack"),
    include_str!("../../../../presets/tracks/02-fast-sweeper-into-chicane.stbtrack"),
    include_str!("../../../../presets/tracks/03-medium-90.stbtrack"),
    include_str!("../../../../presets/tracks/04-decreasing-radius.stbtrack"),
    include_str!("../../../../presets/tracks/05-double-apex.stbtrack"),
    include_str!("../../../../presets/tracks/06-esses.stbtrack"),
    include_str!("../../../../presets/tracks/07-indoor-kart-hairpin.stbtrack"),
];

/// Number of built-in presets.
pub const PRESET_COUNT: usize = PRESETS.len();

/// Opens preset `index` (0 to [`PRESET_COUNT`] - 1), or `None` past the end.
///
/// # Errors
/// [`OpenError`] if a bundled file is damaged (the tests check none is).
#[must_use]
pub fn open_preset(index: usize) -> Option<Result<Document, OpenError>> {
    PRESETS.get(index).map(|text| open_file(text))
}

#[cfg(test)]
mod tests;
