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

#[test]
fn a_picked_colour_shows_in_the_look_and_clears_to_the_materials_own() {
    let mut session = Session::default();
    assert!(!session.ground_colour_is_picked());
    assert_eq!(session.ground_look_key(), "lawn");
    let own = session.ground_colour_shown();
    assert_eq!(own.len(), 6);
    // A pick shows as itself and joins the key the preview follows.
    session.set_ground_colour_hex("336699").unwrap();
    assert!(session.ground_colour_is_picked());
    assert_eq!(session.ground_colour_shown(), "336699");
    assert_eq!(session.ground_look_key(), "lawn#336699");
    // Bad text is refused and changes nothing; empty goes back to the material's own.
    assert!(session.set_ground_colour_hex("blue").is_err());
    assert_eq!(session.ground_colour_shown(), "336699");
    session.set_ground_colour_hex("").unwrap();
    assert_eq!(session.ground_colour_shown(), own);
    assert_eq!(session.ground_look_key(), "lawn");
}
