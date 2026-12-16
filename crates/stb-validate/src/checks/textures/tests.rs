use super::*;
use crate::testing::{Fixture, mentions};

#[test]
fn the_exported_oval_passes() {
    // Our DDS textures and PNG images all load, and map.png matches map.ini.
    assert_eq!(Fixture::oval("oval").run(&Textures), Vec::<String>::new());
}

#[test]
fn a_corrupt_embedded_texture_is_an_error() {
    // Truncated DDS data inside the kn5.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        let len = kn5.textures[0].data.len();
        kn5.textures[0].data.truncate(len - 10);
    });
    let found = fx.errors(&Textures);
    assert!(mentions(&found, "DDS needs"), "{found:?}");
}

#[test]
fn png_textures_warn_and_junk_fails() {
    // PNG inside a kn5 is AC-only for now; random bytes are not a texture.
    let fx = Fixture::oval("oval");
    let png = fx.read(MAP_PNG);
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.textures[0].data = png;
        kn5.textures[1].data = b"junk".to_vec();
    });
    let found = fx.run(&Textures);
    assert!(mentions(&found, "is PNG, not DDS"));
    assert!(mentions(&found, "too short for a DDS header"));
}

#[test]
fn skin_files_are_checked() {
    // Loose DDS files anywhere in the folder.
    let fx = Fixture::oval("oval");
    fx.write("skins/default/flag.dds", b"DDS nope");
    assert!(mentions(
        &fx.errors(&Textures),
        "error: skins/default/flag.dds: too short"
    ));
}

#[test]
fn images_must_decode_and_match_map_ini() {
    // A broken preview, then a map.ini that disagrees with map.png's size.
    let fx = Fixture::oval("oval");
    fx.write(PREVIEW_PNG, b"not a png");
    assert!(mentions(&fx.errors(&Textures), "error: ui/preview.png"));
    fx.write(MAP_INI, "[PARAMETERS]\r\nWIDTH=10\r\nHEIGHT=355\r\n");
    let found = fx.run(&Textures);
    assert!(
        mentions(
            &found,
            "warning: map.png: is 854x355 but data/map.ini says WIDTH=10"
        ),
        "{found:?}"
    );
}

#[test]
fn map_size_needs_a_readable_map_ini() {
    // No map.ini, or one without the section, means nothing to compare.
    let fx = Fixture::oval("oval");
    fx.write(MAP_INI, "[OTHER]\r\nX=1\r\n");
    assert!(fx.run(&Textures).is_empty());
    fx.remove(MAP_INI);
    assert!(fx.run(&Textures).is_empty());
}

#[test]
fn textures_over_the_budget_warn() {
    // One texture padded past the budget; the exported oval itself stays under it.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        let size = usize::try_from(DEFAULT_TEXTURE_BUDGET_BYTES).unwrap();
        kn5.textures[0].data.resize(size, 0);
    });
    let found = fx.run(&Textures);
    assert!(mentions(&found, "over the 40 MiB budget"), "{found:?}");
}
