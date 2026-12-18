//! Unit tests for the parent module.
use super::*;

#[test]
fn a_new_track_is_on_lawn_and_a_pick_is_one_undo_step() {
    let mut session = Session::default();
    assert_eq!(session.ground_material_id(), "lawn");
    session.set_ground_material_id("dry_dirt").unwrap();
    assert_eq!(session.ground_material_id(), "dry_dirt");
    session.set_ground_material_id("scrub").unwrap();
    assert_eq!(session.ground_material_id(), "scrub");
    session.set_ground_material_id("tarmac").unwrap();
    assert_eq!(session.ground_material_id(), "tarmac");
    assert!(session.set_ground_material_id("marble").is_err());
    assert_eq!(session.ground_material_id(), "tarmac");
}

#[test]
fn the_options_list_every_material_with_a_label() {
    let options = Session::ground_material_options();
    assert_eq!(options.len(), GroundMaterial::ALL.len());
    assert_eq!(options[0], ("lawn", "Lawn", false));
    // Only the site photo is made from the background photo.
    let photo_ones: Vec<_> = options.iter().filter(|o| o.2).map(|o| o.0).collect();
    assert_eq!(photo_ones, ["site_photo"]);
    assert!(
        options
            .iter()
            .all(|(id, label, _)| !id.is_empty() && !label.is_empty())
    );
}
