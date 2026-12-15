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

## 2026-12-15: racing line port (Racing line PRs 1/3 to 3/3)

- **Ported the line from this repo's `src/core/line`, not straight from racing-line-simulator.** Why: it is a near-verbatim copy of the legacy generator (only the AI-line helper differs), already wired to this repo's geometry, and its vitest snapshot gives the Rust port an exact reference (`tests/line_reference.rs`, matching to about 1e-11 m). Input simulation was left out, as Matt asked. Reverse: none needed.
- **One fixed edge margin, 1.05 m (`line::DEFAULT_EDGE_MARGIN_M`), as the web app.** The track builder has no car to take a width from. Reverse: make it a whole-track field.
- **`ai/fast_lane.ai` follows the racing line, starting at the line point nearest the road's start line.** Edge distances come from the line's offset. The oval CLI export (no layout, so no line) still writes the centreline. Reverse: pass the road centreline as the AI line.
- **`pit_lane.ai` and `data/ideal_line.ai` are not written yet.** The builder has no pit lane geometry, and `ideal_line.ai` is an undecoded version 3 format, so neither was "easy". Both stay open follow-ups.
- **Racing line edits are first-class in the editor model** (`Document::line_edits`, one undo step per drag), read from and written to the web app's `lineEdits` and `addedPoints` save fields. A field that does not parse is kept as read, as before.
