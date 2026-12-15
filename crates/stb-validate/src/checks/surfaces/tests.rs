use super::*;
use crate::testing::{Fixture, mentions, mesh};
use stb_core::kn5::Node;

/// Renames every mesh whose name starts with `from` so it starts with `to` instead.
fn rename_meshes(fx: &Fixture, from: &str, to: &str) {
    fx.edit_kn5("oval.kn5", |kn5| {
        fn walk(node: &mut Node, from: &str, to: &str) {
            if let Some(rest) = node.name.strip_prefix(from) {
                node.name = format!("{to}{rest}");
            }
            for child in &mut node.children {
                walk(child, from, to);
            }
        }
        walk(&mut kn5.root, from, to);
    });
}

#[test]
fn the_exported_oval_passes() {
    // ROAD and GRASS are defined, and every chunk uses one of them.
    assert_eq!(Fixture::oval("oval").run(&Surfaces), Vec::<String>::new());
}

#[test]
fn a_misnamed_collision_mesh_is_an_error() {
    // "01RAOD1" matches nothing: AC would treat it as an unknown surface.
    let fx = Fixture::oval("oval");
    rename_meshes(&fx, "01ROAD", "01RAOD");
    let found = fx.errors(&Surfaces);
    assert!(
        mentions(&found, "match no surface key: oval.kn5:01RAOD"),
        "{found:?}"
    );
}

#[test]
fn builtin_surfaces_warn_once() {
    // A wall uses AC's own WALL surface: one warning, not one per mesh.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.root.children.push(Node::mesh("1WALL", mesh(3)));
        kn5.root.children.push(Node::mesh("2WALL_B", mesh(3)));
    });
    let found = fx.run(&Surfaces);
    assert_eq!(found.len(), 1);
    assert!(mentions(&found, "built-in WALL with no section"));
}

#[test]
fn something_must_be_drivable() {
    // Only grass counts as off track; with no collision meshes at all, cars fall through.
    let fx = Fixture::oval("oval");
    rename_meshes(&fx, "01ROAD", "01GRASS");
    rename_meshes(&fx, "02ROAD", "02GRASS");
    let road_left = fx.track().kn5s()[0]
        .kn5
        .as_ref()
        .unwrap()
        .root
        .walk()
        .iter()
        .any(|n| n.name.contains("ROAD"));
    if !road_left {
        assert!(mentions(&fx.errors(&Surfaces), "IS_VALID_TRACK=1"));
    }
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.root
            .children
            .retain(|n| !n.name.starts_with(|c: char| c.is_ascii_digit()));
    });
    assert!(mentions(&fx.errors(&Surfaces), "no collision meshes"));
}

#[test]
fn only_drivable_grass_still_fails() {
    // A track whose only collision surface is not valid track.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.root
            .children
            .retain(|n| !n.name.starts_with(|c: char| c.is_ascii_digit()));
        kn5.root.children.push(Node::mesh("1GRASS", mesh(3)));
    });
    assert!(mentions(
        &fx.errors(&Surfaces),
        "no collision mesh uses a surface with IS_VALID_TRACK=1"
    ));
}

#[test]
fn builtin_road_is_drivable() {
    // No sections at all, but a built-in ROAD mesh: drivable, with the built-in warning.
    let fx = Fixture::oval("oval");
    fx.write(SURFACES_INI, "; empty\r\n");
    let found = fx.run(&Surfaces);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(mentions(&found, "built-in GRASS, ROAD"));
}

#[test]
fn sections_are_checked() {
    // Missing key, duplicate key, bad friction, bad flag, odd section name.
    let fx = Fixture::oval("oval");
    fx.write(
        SURFACES_INI,
        "[SURFACE_0]\r\nKEY=ROAD\r\nFRICTION=0.99\r\n[SURFACE_1]\r\nKEY=ROAD\r\nFRICTION=3\r\nIS_PITLANE=yes\r\n[SURFACE_2]\r\nFRICTION=1\r\n[EXTRA]\r\nX=1\r\n",
    );
    let found = fx.run(&Surfaces);
    assert!(mentions(&found, "KEY=ROAD is defined twice"));
    assert!(mentions(&found, "[SURFACE_1] FRICTION must be"));
    assert!(mentions(
        &found,
        "[SURFACE_1] IS_PITLANE=yes must be 0 or 1"
    ));
    assert!(mentions(&found, "[SURFACE_2] has no KEY"));
    assert!(mentions(
        &found,
        "warning: data/surfaces.ini: [EXTRA] is not"
    ));
}

#[test]
fn skips_when_its_inputs_are_broken() {
    // No surfaces.ini, or a kn5 that does not parse: other checks report those.
    let fx = Fixture::oval("oval");
    fx.write("oval.kn5", b"junk");
    assert!(fx.run(&Surfaces).is_empty());
    fx.remove(SURFACES_INI);
    assert!(fx.run(&Surfaces).is_empty());
}

#[test]
fn builtin_keys_are_known() {
    // 1WALL is one of AC's own surfaces: a built-in warning, not an unknown mesh. (Our
    // exports define PIT and, since T-020, KERB themselves, so they are no examples.)
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.root.children.push(Node::mesh("1WALL_A", mesh(3)));
    });
    let found = fx.run(&Surfaces);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(mentions(&found, "built-in WALL with no section"));
}

#[test]
fn physics_id_zero_is_not_collision() {
    // 0XYZ would be an unknown surface if it were physical; ID 0 makes it graphics only.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.root.children.push(Node::mesh("0XYZ", mesh(3)));
    });
    assert_eq!(fx.run(&Surfaces), Vec::<String>::new());
}

#[test]
fn two_keys_in_one_name_warn() {
    // 1GRASS_road names GRASS and ROAD: one warning quoting the mesh.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.root.children.push(Node::mesh("1GRASS_road", mesh(3)));
    });
    let found = fx.run(&Surfaces);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        mentions(
            &found,
            "warning: data/surfaces.ini: 1 collision mesh(es) name more than one surface key, so AC may pick the wrong one: oval.kn5:1GRASS_road (ROAD)"
        ),
        "{found:?}"
    );
}
