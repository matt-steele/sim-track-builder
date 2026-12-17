//! Exporting as seen from `GDScript` (T-051). Every export runs off the UI thread
//! through [`crate::background_export::BackgroundExport`]: `start_export` queues
//! the layout as it is now, and the Export card calls `poll_export` until the
//! result arrives. Like `lib.rs` this only converts types and runs inside Godot,
//! so the `GDScript` unit tests and smoke test in `godot/tests/` cover it.

use std::path::Path;

use godot::prelude::*;

use crate::TrackSession;
use crate::background_export::ExportOutcome;

/// Exports for the Export card.
#[godot_api(secondary)]
impl TrackSession {
    /// Starts exporting the layout as it is now to `<dir>/<id>/` in the background,
    /// in place of any export still waiting. Returns an empty string once queued,
    /// else why it could not start.
    #[func]
    fn start_export(&mut self, dir: GString, id: GString) -> GString {
        let started =
            self.exports
                .start(&self.session, Path::new(&dir.to_string()), &id.to_string());
        match started {
            Ok(_) => GString::new(),
            Err(reason) => GString::from(&reason),
        }
    }

    /// Starts building the Blender Toolkit packet into `<dir>/<id>_blender/` in the
    /// background, in place of any export still waiting. Returns an empty string once
    /// queued, else why it could not start.
    #[func]
    fn start_blender_export(&mut self, dir: GString, id: GString) -> GString {
        let started =
            self.exports
                .start_blender(&self.session, Path::new(&dir.to_string()), &id.to_string());
        match started {
            Ok(_) => GString::new(),
            Err(reason) => GString::from(&reason),
        }
    }

    /// True while the newest export waits or runs.
    #[func]
    fn export_busy(&self) -> bool {
        self.exports.is_busy()
    }

    /// The newest export's result, once: `{ready, ok, message, note}`. `ready` is
    /// false until it finishes; then `message` is the folder written or the reason
    /// it failed, and `note` is extra advice for the user, or empty.
    #[func]
    fn poll_export(&mut self) -> VarDictionary {
        export_reply(self.exports.poll())
    }

    /// Every problem that would fail an export, as an array of
    /// `{kind, id, message, has_place, x, y}`; `x` and `y` are the map position
    /// (metres, x east and y south) to centre on when `has_place` is true.
    #[func]
    fn export_problems(&self) -> VarArray {
        let mut out = VarArray::new();
        for view in self.session.problem_views() {
            let mut d = VarDictionary::new();
            d.set("kind", view.kind);
            d.set("id", view.id.as_str());
            d.set("message", view.message.as_str());
            d.set("has_place", view.at.is_some());
            let [x, y] = view.at.unwrap_or_default();
            d.set("x", x);
            d.set("y", y);
            out.push(&d.to_variant());
        }
        out
    }
}

/// An export outcome (or `None` for "not yet") as the dictionary `poll_export` returns.
fn export_reply(outcome: Option<ExportOutcome>) -> VarDictionary {
    let (ready, ok, message, note) = match outcome {
        None => (false, false, String::new(), String::new()),
        Some(Ok(report)) => (true, true, report.folder, report.note.unwrap_or_default()),
        Some(Err(reason)) => (true, false, reason, String::new()),
    };
    let mut reply = VarDictionary::new();
    reply.set("ready", ready);
    reply.set("ok", ok);
    reply.set("message", &GString::from(&message));
    reply.set("note", &GString::from(&note));
    reply
}
