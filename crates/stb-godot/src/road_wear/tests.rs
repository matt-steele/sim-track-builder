//! Unit tests for the preview's road wear worker.

use super::*;
use crate::session::tests::stadium;

/// Export side the tests paint for: small, so they run quickly.
const SIDE: u32 = 64;

#[test]
fn a_job_paints_the_editors_wear() {
    // The job's image is the editor's own; an open section has none.
    let session = stadium();
    let editor = session.editor();
    let images = WearJob::new(editor, SIDE).run();
    assert_eq!(images.road, editor.road_macro_image(SIDE));
    // The stadium is on the lawn, so it has no photo macro.
    assert!(images.land.is_none());
    assert_eq!(
        WearJob::new(&Editor::default(), SIDE).run(),
        WearImages::default()
    );
}

#[test]
fn the_queue_hands_back_the_newest_image() {
    // Nothing before a request; the image after finishing; nothing new on a second poll.
    let session = stadium();
    let mut queue = WearQueue::default();
    assert!(!queue.poll());
    assert!(queue.image().is_none());
    queue.request(session.editor(), SIDE);
    assert!(queue.finish());
    assert_eq!(
        queue.image(),
        session.editor().road_macro_image(SIDE).as_ref()
    );
    assert!(!queue.poll());
    // A track with no lap clears it.
    queue.request(&Editor::default(), SIDE);
    assert!(queue.finish());
    assert!(queue.image().is_none());
}

/// The stadium on the site photo ground, with a photo covering it.
fn stadium_on_photo() -> crate::session::Session {
    let mut session = stadium();
    let image = stb_core::texture::Image::new(2, 2, [90, 120, 60, 255].repeat(4)).unwrap();
    let png = stb_core::texture::encode_png(&image).unwrap();
    session.load_photo("image/png", &png, (2, 2)).unwrap();
    session.set_ground_material_id("site_photo").unwrap();
    session
}

#[test]
fn the_queue_hands_back_the_land_macro_for_the_site_photo() {
    let session = stadium_on_photo();
    let mut queue = WearQueue::default();
    assert!(queue.land().is_none());
    queue.request(session.editor(), SIDE);
    assert!(queue.finish());
    let land = queue.land().expect("a photo macro");
    assert_eq!(Some(land), session.editor().land_macro_image(SIDE).as_ref());
    // Back on the lawn the photo macro goes.
    let lawn = stadium();
    queue.request(lawn.editor(), SIDE);
    assert!(queue.finish());
    assert!(queue.land().is_none());
}
