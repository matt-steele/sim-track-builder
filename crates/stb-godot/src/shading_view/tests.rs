//! Unit tests for the preview's shading lookups.

use super::*;
use stb_core::shading::ShaderVariant;

#[test]
fn preview_parts_stand_for_export_surfaces() {
    // The road, the land as grass, and each drivable area kind as its export surface.
    assert_eq!(part_surface(ROAD_PART), Some(Surface::Road));
    assert_eq!(part_surface(LAND_PART), Some(Surface::Grass));
    assert_eq!(part_surface(KERB_PART), Some(Surface::Kerb));
    assert_eq!(part_surface("asphalt"), Some(Surface::Runoff));
    assert_eq!(part_surface("gravel"), Some(Surface::Gravel));
    assert_eq!(part_surface("grass"), Some(Surface::Grass));
    assert_eq!(part_surface("sand"), Some(Surface::Sand));
    assert_eq!(part_surface("lava"), None);
}

#[test]
fn part_shading_follows_the_export_material() {
    // The road is multilayer: its macro image, asphalt detail and fresnel shine;
    // an unknown part has none.
    let road = part_shading(ROAD_PART).unwrap();
    assert!(
        road.textures
            .contains(&("tx_diffuse", "road_macro.dds".to_owned()))
    );
    assert!(
        road.textures
            .contains(&("tx_detail_r", "road.dds".to_owned()))
    );
    assert_eq!(road.float("use_fresnel_specular"), Some(1.0));
    let gravel = part_shading("gravel").unwrap();
    assert_eq!(gravel.textures[0].1, "gravel.dds");
    let kerb = part_shading(KERB_PART).unwrap();
    assert_eq!(kerb.textures[0].1, "kerb.dds");
    assert!(part_shading("lava").is_none());
}

#[test]
fn texture_images_come_from_the_procedural_set() {
    // Each exported texture name gives its image at the asked size; others give none.
    let image = texture_image("sand.dds", 16).unwrap();
    assert_eq!((image.width(), image.height()), (16, 16));
    assert_eq!(image, SurfaceTexture::Sand.image(16));
    assert!(texture_image("missing.dds", 16).is_none());
    assert_eq!(PREVIEW_TEXTURE_SIDE, DEFAULT_TEXTURE_SIDE);
}

#[test]
fn every_wall_look_has_a_part_with_its_own_material_and_texture() {
    // Part names round-trip to their look and shade with the export's wall material.
    for kind in WallLook::ALL {
        let part = wall_part(kind);
        assert!(part.starts_with(WALL_PART_PREFIX));
        assert_eq!(part_wall(&part), Some(kind));
        let shading = part_shading(&part).unwrap();
        assert_eq!(shading.textures[0].1, wall_texture_name(kind));
        // The texture behind that name is the kind's picture.
        let image = texture_image(&wall_texture_name(kind), 16).unwrap();
        assert_eq!(image.width(), 16);
    }
    assert_eq!(wall_part(WallLook::TyreWall), "wall_tyrewall");
    assert_eq!(wall_part(WallLook::CrashAd), "wall_crashad");
    assert_eq!(part_wall("road"), None);
    assert_eq!(part_wall("wall_lava"), None);
    // The catch fence is alpha-tested, so it draws with a cut-out shader; concrete does not.
    let fence = part_shading(&wall_part(WallLook::CatchFence)).unwrap();
    let concrete = part_shading(&wall_part(WallLook::Concrete)).unwrap();
    assert_ne!(fence.variant, concrete.variant);
}

#[test]
fn paint_parts_use_the_export_paint_materials_and_textures() {
    // Each colour has a part name that reads back, a material and a solid-colour texture.
    assert_eq!(paint_part(Paint::Yellow), "paint_yellow");
    assert_eq!(part_paint("paint_white"), Some(Paint::White));
    assert_eq!(part_paint("paint_red"), None);
    let shading = part_shading("paint_yellow").unwrap();
    assert_eq!(shading.textures[0].1, "paint_yellow.dds");
    let image = texture_image("paint_white.dds", 8).unwrap();
    assert_eq!(image, paint_image(Paint::White, 8));
}

#[test]
fn the_trees_part_uses_the_export_tree_material_and_atlas() {
    // Cut out like the export's ksTree material, sampling the one fixed-size atlas.
    let shading = part_shading(TREE_PART).unwrap();
    assert_eq!(shading.textures[0].1, TREE_TEXTURE);
    assert_eq!(shading.variant, ShaderVariant::of(&tree_material()));
    let atlas = texture_image(TREE_TEXTURE, 16).unwrap();
    assert_eq!(&atlas, tree_atlas_image());
}

#[test]
fn only_the_grass_textures_follow_the_ground_material() {
    use stb_core::texture::GroundMaterial;
    let on = |name, ground| texture_image_on(name, 16, ground).unwrap();
    assert_ne!(
        on("grass.dds", GroundMaterial::DryDirt.into()),
        on("grass.dds", GroundMaterial::Lawn.into())
    );
    assert_ne!(
        on("grass_nm.dds", GroundMaterial::Scrub.into()),
        on("grass_nm.dds", GroundMaterial::Lawn.into())
    );
    assert_eq!(
        on("sand.dds", GroundMaterial::Scrub.into()),
        on("sand.dds", GroundMaterial::Lawn.into())
    );
    assert_eq!(
        texture_image("grass.dds", 16).unwrap(),
        on("grass.dds", GroundMaterial::Lawn.into())
    );
}

#[test]
fn the_ground_textures_are_the_grass_and_its_normal_map() {
    assert_eq!(ground_texture_names(), vec!["grass.dds", "grass_nm.dds"]);
}

#[test]
fn the_photo_land_table_names_a_detail_per_layer() {
    // The mask's channel order: grass, then the photo's three classes.
    let table = photo_land_textures();
    let at = |uniform: &str| {
        table
            .iter()
            .find(|(name, _)| *name == uniform)
            .map(|(_, file)| file.as_str())
    };
    assert_eq!(at("tx_detail_r"), Some("grass.dds"));
    assert_eq!(at("tx_detail_g"), Some("land_dirt.dds"));
    assert_eq!(at("tx_detail_b"), Some("land_scrub.dds"));
    assert_eq!(at("tx_detail_a"), Some("land_gravel.dds"));
}

#[test]
fn the_photo_lands_extra_details_are_made_at_half_the_side() {
    // A grey square, half the preview side as the export makes it, one per class.
    for name in ["land_dirt.dds", "land_scrub.dds", "land_gravel.dds"] {
        let image = texture_image(name, 32).unwrap();
        assert_eq!((image.width(), image.height()), (16, 16), "{name}");
        assert!(
            image
                .rgba()
                .chunks_exact(4)
                .all(|p| p[0] == p[1] && p[1] == p[2])
        );
    }
    // And they are not on the list of textures that follow the ground material.
    assert!(!ground_texture_names().contains(&"land_dirt.dds"));
}

#[test]
fn a_picked_ground_colour_changes_the_grass_texture_only() {
    use stb_core::texture::{GroundLook, GroundMaterial};
    let red = GroundLook::new(GroundMaterial::Tarmac, Some([200, 30, 30]));
    let plain = GroundLook::from(GroundMaterial::Tarmac);
    assert_ne!(
        texture_image_on("grass.dds", 16, red),
        texture_image_on("grass.dds", 16, plain)
    );
    assert_eq!(
        texture_image_on("sand.dds", 16, red),
        texture_image_on("sand.dds", 16, plain)
    );
}
