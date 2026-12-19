//! Unit tests for the parent module. Slots and images are exercised with real models in
//! the FBX loader's tests; the rest is here.
use super::*;

#[test]
fn the_file_name_loses_its_folders_with_either_slash() {
    assert_eq!(base_name("..\\art\\red.png", "x.png"), "red.png");
    assert_eq!(base_name("art/red.png", "x.png"), "red.png");
    assert_eq!(base_name("", "C:\\a\\b.png"), "b.png");
    assert_eq!(base_name("red.png", ""), "red.png");
}

#[test]
fn the_fallback_is_made_once_and_is_grey() {
    let mut table = Materials::new(&|_| None);
    let first = table.fallback();
    assert_eq!(table.fallback(), first);
    let (materials, images, warnings) = table.into_parts();
    assert_eq!(materials.len(), 1);
    assert_eq!(materials[0].colour, DEFAULT_COLOUR);
    assert!(images.is_empty() && warnings.is_empty());
}
