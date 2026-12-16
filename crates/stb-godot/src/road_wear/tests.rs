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
    assert_eq!(
        WearJob::new(editor, SIDE).run(),
        editor.road_macro_image(SIDE)
    );
    assert!(WearJob::new(&Editor::default(), SIDE).run().is_none());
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
