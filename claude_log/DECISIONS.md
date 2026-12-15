# Decision log

Reversible choices threads made on their own, for Matt to review. Newest last.
Format: date, decision, why, and how to reverse it.

## 2026-12-15: top-down editor slice (PRs #15, #17)

- **Editor model in `stb-core::editor`, not in `stb-godot`.** Why: it stays engine-free and falls under the core's 100% function coverage gate. The parked draft's Rust editor kept it in `stb-godot`. Reverse: move the module; the API is unchanged.
- **Two stacked PRs, not three.** The Godot bridge and the screen landed together in #17, because the old oval UI could not run against the new bridge on its own. Reverse: none needed.
- **GDScript tests use the repo's own runner (`godot/tests/run_tests.gd`), not GUT.** Why: #12's review set that rule, and it adds no third-party download. The runner now fails a test file that does not parse.
- **Live re-export is off by default.** Turn it on with "Re-export after each change". It runs 0.6 s after editing pauses. Why: an export takes a moment and writes into the chosen folder, so it should be opt-in. Reverse: default the checkbox on.
- **Saving keeps what the editor does not edit yet.** Racing-line edits, the background photo, embedded assets and element ids are carried through `.stbtrack` round trips unchanged. Why: files move between the web app and the desktop app without loss.
- **Lengths can be typed past the length slider's end.** The slider covers 1/3 to 3x the default, like the web app, but circuits need longer straights (the start grid needs about 170 m). Reverse: `FieldInfo::open_ended`.
- **Out-of-range values are not refused at `set_field`.** The layout build clamps them, as the web app does. The review suggested refusing them, and that is still open as a small follow-up.
- **Follow-up branches are named `<thread branch>-2`.** The stacked PR needed a second branch next to this thread's assigned one.

## 2026-12-15: map navigation fixes (after Matt's Mac test)

- **A left drag on the map pans, and a click selects when the button comes up.** Why: on a Mac trackpad, Ctrl-click is the right button and there's usually no middle button, so dragging was only reachable through Ctrl. A press that moves more than 4 px becomes a pan. Reverse: `DRAG_THRESHOLD_PX` and `_on_button` in `ui/track_view.gd`.
- **Two-finger scroll pans and pinch zooms, which is the macOS map convention.** The mouse wheel zooms. View rotation is on Shift+scroll, Alt/Option+drag and Q/E, with R to put north back up, because Godot has no trackpad rotate gesture. A hint line in the map's corner lists the controls.
