use super::listing::{MAX_DEPTH, MAX_FILES};
use super::load::{MAX_FILE_BYTES, read_capped};
use super::*;
use crate::testing::Fixture;

#[test]
fn lists_files_with_forward_slashes() {
    // Nested files are listed relative to the folder.
    let fx = Fixture::empty("t");
    fx.write("a.kn5", b"x");
    fx.write("skins/default/flag.dds", b"y");
    let track = fx.track();
    assert_eq!(track.id(), "t");
    assert_eq!(track.root(), fx.root.as_path());
    assert_eq!(
        track.files().collect::<Vec<_>>(),
        ["a.kn5", "skins/default/flag.dds"]
    );
    assert!(track.has("a.kn5") && !track.has("A.kn5"));
    assert_eq!(
        track.find_ignoring_case("SKINS/default/FLAG.dds"),
        Some("skins/default/flag.dds")
    );
    assert_eq!(track.read("a.kn5").unwrap(), b"x");
    assert_eq!(track.read("nope"), Err(LoadError::Missing));
}

#[cfg(unix)]
#[test]
fn links_are_not_followed() {
    // A link back to the folder would loop forever if followed.
    let fx = Fixture::empty("t");
    std::os::unix::fs::symlink(&fx.root, fx.root.join("loop")).unwrap();
    assert_eq!(fx.track().files().count(), 0);
}

#[test]
fn deep_or_crowded_folders_are_refused() {
    // A wrong path such as a whole drive fails fast.
    let fx = Fixture::empty("t");
    let deep = (0..=MAX_DEPTH)
        .map(|i| format!("d{i}"))
        .collect::<Vec<_>>()
        .join("/");
    fx.write(&format!("{deep}/f"), b"");
    assert!(
        matches!(TrackFolder::open(&fx.root), Err(LoadError::Io(m)) if m.contains("nests too deeply"))
    );
    let crowded = Fixture::empty("c");
    for i in 0..=MAX_FILES {
        std::fs::write(crowded.root.join(i.to_string()), b"").unwrap();
    }
    assert!(
        matches!(TrackFolder::open(&crowded.root), Err(LoadError::Io(m)) if m.contains("more than"))
    );
}

#[test]
fn opening_a_missing_folder_fails() {
    // Both a path that does not exist and one with no name.
    assert!(matches!(
        TrackFolder::open(Path::new("/no/such/track")),
        Err(LoadError::Io(_))
    ));
    assert!(TrackFolder::open(Path::new("/")).is_err());
}

#[test]
fn reads_are_capped() {
    // A sparse file just over the cap is refused without reading it.
    let fx = Fixture::empty("t");
    let path = fx.root.join("huge.kn5");
    std::fs::File::create(&path)
        .unwrap()
        .set_len(MAX_FILE_BYTES + 1)
        .unwrap();
    assert_eq!(
        read_capped(&path),
        Err(LoadError::TooLarge(MAX_FILE_BYTES + 1))
    );
    assert!(matches!(
        read_capped(&fx.root.join("absent")),
        Err(LoadError::Io(_))
    ));
}

#[test]
fn load_errors_describe_themselves() {
    // One line each.
    assert_eq!(LoadError::Missing.to_string(), "file is missing");
    assert!(LoadError::TooLarge(5).to_string().contains("5 bytes"));
    assert!(
        LoadError::Io("denied".into())
            .to_string()
            .contains("denied")
    );
    assert_eq!(LoadError::Parse("line 3".into()).to_string(), "line 3");
    let kn5 = LoadError::Kn5(stb_core::kn5::Kn5Error::BadMagic);
    assert!(kn5.to_string().contains("sc6969"));
}

#[test]
fn parses_the_exported_oval() {
    // Every cached accessor reads our own export.
    let fx = Fixture::oval("oval");
    let track = fx.track();
    let models = track.models().as_ref().unwrap();
    assert!(models.listed);
    assert_eq!(models.files, ["oval.kn5"]);
    assert_eq!(track.kn5s().len(), 1);
    assert!(track.kn5s()[0].kn5.is_ok());
    assert!(
        track
            .surfaces()
            .as_ref()
            .unwrap()
            .section("SURFACE_0")
            .is_some()
    );
    assert!(track.ui().as_ref().unwrap().is_object());
    assert!(track.fast_lane().as_ref().unwrap().len() > 100);
    assert_eq!(track.pit_lane().as_ref().unwrap_err(), &LoadError::Missing);
}

#[test]
fn models_fall_back_to_the_folder_name() {
    // Without models.ini AC loads <id>.kn5.
    let fx = Fixture::oval("oval");
    fx.remove(MODELS_INI);
    let track = fx.track();
    let models = track.models().as_ref().unwrap();
    assert!(!models.listed);
    assert_eq!(models.files, ["oval.kn5"]);
}

#[test]
fn bad_files_become_errors_not_panics() {
    // A broken models.ini leaves no models; broken kn5, json and ai files report parse errors.
    let fx = Fixture::oval("oval");
    fx.write("oval.kn5", b"sc6969");
    fx.write(UI_JSON, b"{");
    fx.write(FAST_LANE, b"\x07\0\0\0");
    let track = fx.track();
    assert!(matches!(track.kn5s()[0].kn5, Err(LoadError::Kn5(_))));
    assert!(matches!(track.ui(), Err(LoadError::Parse(_))));
    assert!(matches!(track.fast_lane(), Err(LoadError::Parse(_))));
    fx.write(MODELS_INI, b"junk");
    let track = fx.track();
    assert!(track.models().is_err());
    assert!(track.kn5s().is_empty());
}
