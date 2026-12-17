//! Reversing a track that has curve-drawn drivable areas must still export (T-239).

use stb_core::editor::{Editor, open_file};
use stb_core::export::ExportSpec;

/// A photo-free copy of the Cholla Ridge approval track, with 34 drivable areas.
const CHOLLA: &str = include_str!("fixtures/cholla-reverse-areas.stbtrack");

/// Texture side for the quick exports.
const TEXTURE_SIDE: u32 = 16;

/// Reverses Cholla Ridge and exports it in both directions.
#[test]
fn reversed_cholla_exports() {
    // Open the track and export it as drawn.
    let mut editor = Editor::default();
    editor.open(open_file(CHOLLA).unwrap(), 0).unwrap();
    let mut spec = ExportSpec::new("cholla");
    spec.texture_side = TEXTURE_SIDE;
    editor.build_export(&spec).expect("forward export");
    // Reverse it and export again.
    editor.reverse_direction(1).unwrap();
    editor.build_export(&spec).expect("reversed export");
}
