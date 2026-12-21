//! Tests for kerbs, walls and tree bands.

use super::*;
use crate::export::intermediate::test_support::rich;

#[test]
fn every_kerb_has_its_stations_and_the_range_it_was_built_over() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = kerbs(&b.editor, &laps, &b.detail.spec).expect("kerbs");
    let doc = b.editor.document();
    // Step 1: one per kerb, in the document's order.
    assert_eq!(out.len(), doc.kerbs().len());
    assert!(!out.is_empty());
    // Step 2: each carries its id, shape and both ends.
    for (json, kerb) in out.iter().zip(doc.kerbs()) {
        assert_eq!(json["id"], kerb.id.as_str());
        assert_eq!(json["widthM"], kerb.width_m);
        assert_eq!(json["start"]["element"], kerb.start.element.as_str());
        assert_eq!(json["end"]["element"], kerb.end.element.as_str());
        assert_eq!(json["sRange"].as_array().unwrap().len(), 2);
    }
}

#[test]
fn walls_keep_their_kind_side_and_offset() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = walls(&b.editor, &laps).expect("walls");
    let doc = b.editor.document();
    assert_eq!(out.len(), doc.walls().len());
    assert!(!out.is_empty());
    for (json, wall) in out.iter().zip(doc.walls()) {
        assert_eq!(json["id"], wall.id.as_str());
        assert_eq!(json["offsetM"], wall.offset_m);
        assert_eq!(json["heightM"], wall.height_m);
        let side = json["side"].as_str().unwrap();
        assert!(["left", "right"].contains(&side));
    }
}

#[test]
fn a_layered_metal_barrier_carries_its_layers_and_ad_and_others_carry_neither() {
    let b = rich();
    // Step 1: layer the first metal barrier of a copy of the fixture's editor.
    let mut editor = b.editor.clone();
    editor
        .set_wall_layers("w4", (2, true), 0)
        .expect("w4 is a metal barrier");
    let laps = Laps::new(&editor, &b.detail.road);
    let out = walls(&editor, &laps).expect("walls");
    // Step 2: it carries both keys; an unlayered wall carries neither.
    let layered = out.iter().find(|w| w["id"] == "w4").expect("w4");
    assert_eq!(layered["layers"], 2);
    assert_eq!(layered["adSurface"], true);
    let plain = out.iter().find(|w| w["id"] == "w5").expect("w5");
    assert!(plain.get("layers").is_none() && plain.get("adSurface").is_none());
}

#[test]
fn tree_bands_keep_their_rules_and_species_mix() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = scenery(&b.editor, &laps).expect("scenery");
    let doc = b.editor.document();
    assert_eq!(out.len(), doc.tree_bands().len());
    assert!(!out.is_empty());
    for (json, band) in out.iter().zip(doc.tree_bands()) {
        assert_eq!(json["id"], band.id.as_str());
        assert_eq!(json["seed"], band.seed);
        assert!(json["mix"]["broadleaf"].is_number());
    }
}

#[test]
fn placed_structures_carry_their_tag_transform_and_meshes() {
    let b = crate::export::intermediate::test_support::with_structures();
    let kn5 = crate::export::intermediate::markers::read_track_kn5(&b.built).expect("kn5");
    let out = structures(&b.editor, &kn5);
    // Only the one standing on ground is listed; the far one was left out of the export.
    assert_eq!(out.len(), 1);
    let s = &out[0];
    assert_eq!(
        (s["id"].as_str(), s["kind"].as_str()),
        (Some("s1"), Some("grandstand"))
    );
    assert_eq!(s["meshes"].as_array().unwrap().len(), 3);
    assert_eq!(s["widthM"], 60.0);
    assert_eq!(s["collides"], true);
    // The base height is the height read back from the meshes, a finite number.
    assert!(s["position"][1].as_f64().unwrap().is_finite());
}

#[test]
fn a_track_without_structures_lists_none() {
    let b = rich();
    let kn5 = crate::export::intermediate::markers::read_track_kn5(&b.built).expect("kn5");
    assert!(structures(&b.editor, &kn5).is_empty());
}

#[test]
fn the_decor_list_adds_signs_and_the_fields_that_describe_every_item() {
    let b = crate::export::intermediate::test_support::with_structures();
    let kn5 = crate::export::intermediate::markers::read_track_kn5(&b.built).expect("kn5");
    // The structures list is as before; the decor list also holds the board.
    assert_eq!(structures(&b.editor, &kn5).len(), 1);
    let out = decor(&b.editor, &kn5);
    assert_eq!(out.len(), 2);
    let stand = &out[0];
    assert_eq!(stand["category"], "structures");
    assert_eq!(stand["origin"], "hand");
    assert_eq!(stand["locked"], false);
    assert!(stand.get("face").is_none());
    let board = &out[1];
    assert_eq!(board["kind"], "brakingBoard");
    assert_eq!(board["category"], "signs");
    assert_eq!(board["face"]["text"], "100");
    assert_eq!(board["meshes"].as_array().unwrap().len(), 2);
}

#[test]
fn a_track_without_decor_lists_none() {
    let b = rich();
    let kn5 = crate::export::intermediate::markers::read_track_kn5(&b.built).expect("kn5");
    assert!(decor(&b.editor, &kn5).is_empty());
}

#[test]
fn a_custom_item_lists_its_meshes_its_mesh_name_and_never_collides() {
    let b = crate::export::intermediate::test_support::with_custom();
    let kn5 = crate::export::intermediate::markers::read_track_kn5(&b.built).expect("kn5");
    // It is decor but not one of the four structure kinds.
    assert!(structures(&b.editor, &kn5).is_empty());
    let out = decor(&b.editor, &kn5);
    assert_eq!(out.len(), 2);
    let item = &out[0];
    assert_eq!(item["kind"], "custom");
    assert_eq!(item["category"], "custom");
    assert_eq!(item["asset"]["id"], "a1");
    assert_eq!(item["asset"]["name"], "wedge.fbx");
    assert_eq!(item["collides"], false);
    assert_eq!(item["meshes"][0], "STRUCT_custom_s1_1");
    assert_eq!(item["heightM"], 3.0);
}

#[test]
fn a_sign_with_a_picture_names_it_and_keeps_its_one_mesh() {
    let b = crate::export::intermediate::test_support::with_custom();
    let kn5 = crate::export::intermediate::markers::read_track_kn5(&b.built).expect("kn5");
    let sign = &decor(&b.editor, &kn5)[1];
    assert_eq!(sign["kind"], "hoarding");
    assert_eq!(sign["face"]["image"]["name"], "logo.png");
    assert_eq!(sign["face"]["image"]["id"], "i1");
    assert_eq!(sign["meshes"].as_array().unwrap().len(), 1);
    // The picture is the texture of that mesh in the .kn5.
    assert!(kn5.textures.iter().any(|t| t.name == "sign_i1.dds"));
    assert!(sign.get("asset").is_none());
}

#[test]
fn a_library_model_names_itself_its_swap_distance_and_low_meshes() {
    use crate::editor::{Document, FileMeta};
    use crate::pit::test_support::{ids, stadium_spec};
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let mut s = Structure::new("s1", StructureKind::Grandstand, 0.0, 0.0);
    let mut plain = serde_json::json!({});
    describe(&s, &doc, &mut plain);
    assert!(plain.get("model").is_none());
    s.model = Some("grandstand".into());
    let mut entry = serde_json::json!({});
    describe(&s, &doc, &mut entry);
    assert_eq!(entry["model"]["id"], "grandstand");
    assert_eq!(entry["model"]["swapDistanceM"], 250.0);
    assert_eq!(
        entry["model"]["lowMeshes"][0],
        "STRUCT_grandstand_s1_lod1_1"
    );
}
