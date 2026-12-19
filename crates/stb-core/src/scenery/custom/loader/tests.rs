//! Unit tests for the parent module.
use super::*;

#[test]
fn the_loader_is_chosen_by_extension_ignoring_case() {
    assert!(loader_for("tower.fbx").is_ok());
    assert!(loader_for("TOWER.FBX").is_ok());
    assert!(loader_for("a.b.Fbx").is_ok());
}

#[test]
fn other_extensions_and_none_are_unsupported() {
    assert_eq!(
        loader_for("tower.obj").err(),
        Some(LoadError::UnsupportedFormat("obj".into()))
    );
    assert_eq!(
        loader_for("tower").err(),
        Some(LoadError::UnsupportedFormat(String::new()))
    );
}

#[test]
fn every_error_has_words() {
    let errors = [
        LoadError::UnsupportedFormat("obj".into()),
        LoadError::TooLarge,
        LoadError::Unreadable("bad".into()),
        LoadError::Empty,
        LoadError::Invalid("why"),
    ];
    for error in errors {
        assert!(!error.to_string().is_empty());
    }
    assert!(
        LoadError::UnsupportedFormat("obj".into())
            .to_string()
            .contains(".obj")
    );
}

#[test]
fn the_extension_list_is_every_loaders_extensions() {
    let mut all: Vec<&str> = LOADERS
        .iter()
        .flat_map(|l| l.extensions())
        .copied()
        .collect();
    all.sort_unstable();
    let mut listed = EXTENSIONS.to_vec();
    listed.sort_unstable();
    assert_eq!(all, listed);
}
