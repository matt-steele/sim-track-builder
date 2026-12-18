# Decision log (frozen 18 Dec 2026)

**New decisions go in the slice's own file, `claude_log/decisions/<slice slug>.md`**, written with
`scripts/slice.sh decision "<Feature>: <outcome>" "<choice>.** Alternatives: ... Why: ..."`. One file per
slice stops parallel slices from conflicting here (40 catch-up merges did since 15 Dec). Matt chose this
on 18 Dec. `scripts/context.sh <word>` searches both. Nothing more is added below.

Reversible choices threads made on their own, for Matt to review. Newest last.
Format: date, decision, why, and how to reverse it.

**Review status:** Matt reviewed and approved every entry up to and including 2026-12-16 (his message of 2026-12-16 17:29 UTC). Entries added after that are still to review.

## 2026-12-15: top-down editor slice (PRs #15, #17)

- **Editor model in `stb-core::editor`, not in `stb-godot`.** Why: it stays engine-free and falls under the core's 100% function coverage gate. The parked draft's Rust editor kept it in `stb-godot`. Reverse: move the module; the API is unchanged.
- **Two stacked PRs, not three.** The Godot bridge and the screen landed together in #17, because the old oval UI could not run against the new bridge on its own. Reverse: none needed.
- **GDScript tests use the repo's own runner (`godot/tests/run_tests.gd`), not GUT.** Why: #12's review set that rule, and it adds no third-party download. The runner now fails a test file that does not parse.
- **Live re-export is off by default.** Turn it on with "Re-export after each change". It runs 0.6 s after editing pauses. Why: an export takes a moment and writes into the chosen folder, so it should be opt-in. Reverse: default the checkbox on.
- **Saving keeps what the editor does not edit yet.** Racing-line edits, the background photo, embedded assets and element ids are carried through `.stbtrack` round trips unchanged. Why: files move between the web app and the desktop app without loss.
- **Lengths can be typed past the length slider's end.** The slider covers 1/3 to 3x the default, like the web app, but circuits need longer straights (the start grid needs about 170 m). Reverse: `FieldInfo::open_ended`.
- **Out-of-range values are not refused at `set_field`.** The layout build clamps them, as the web app does. The review suggested refusing them, and that is still open as a small follow-up.
- **Follow-up branches are named `<thread branch>-2`.** The stacked PR needed a second branch next to this thread's assigned one.

## 2026-12-15: AC1 export validator slice (PRs #16, #18, #19 and the CI PR)

- **A separate crate (`stb-validate`) that reads folders from disk**, rather than extending `stb-core::export::verify` (which checks files in memory before writing). Why: it must also judge folders we did not make (Mugello, hand-edited exports, other tools), and the CI job runs it as a separate binary. Reverse: fold the checks into `stb-core`.
- **Time Attack checks are warnings, not errors.** The cause of the crash is unconfirmed, so a missing `pit_lane.ai` or `ideal_line.ai` must not fail CI yet. Reverse: change their severity in `checks/time_attack.rs` once AC testing confirms the cause.
- **AC's built-in surfaces are assumed to be ROAD, GRASS, KERB, SAND and WALL** (from memory; Mugello relies on ROAD and WALL). Meshes using them with no `surfaces.ini` section get one warning, because Formula Libre may not define them. Reverse: edit `BUILTIN_KEYS`.
- **Placement limits are calibrated on Mugello and the oval** (grid within 20 m of the AI line and 3 m of its height, facing within about 45 degrees; pits within 40 m; lap within 5% of `ui_track.json`; AI steps up to 25 m; pit lane ends within 15 m of the fast lane). Each is a named constant next to its Mugello measurement.
- **Block-compressed DDS must have sides that are multiples of 4**, as Direct3D 11 requires. All 112 Mugello textures pass.
- **The external-loader protocol is stdout lines** starting with `error:` or `warning:`, plus the exit code, with a 5-minute timeout. Why: a loader in any language can join with no Rust code. Reverse: none needed; it is additive.
- **Presets are exported and checked automatically once they export.** Today all 7 are open sections, so CI lists them as skipped.
- **Stack branches are named `<thread branch>-2`, `-3` and `-4`**, following the editor slice's convention.

## 2026-12-15: Editor UI polish ("Calm Cards" look, split layout)

- **Matt picked mockup A's look with C's layout idea**: whole-track panels (file, elements, track, export) in the left column, only the selected element's attributes in a right inspector, map in the middle. The three mockups were published as an artifact (source kept in project files `mockups/ui-polish/`). Reverse: edit `_build_ui` in `main.gd`.
- **One code-built `Theme` (`ui/editor_theme.gd`)** instead of a `.tres`: every colour, radius and spacing is a named constant, and it is unit tested. Reverse: export it to a resource.
- **Cards are `PanelContainer`s wrapped around the existing panels** by `main.gd`, so panel classes and their public names are unchanged.
- **Section headings are upper-cased in code** (small-caps look) rather than using a font feature.

## 2026-12-15: map navigation fixes (after Matt's Mac test)

- **A left drag on the map pans, and a click selects when the button comes up.** Why: on a Mac trackpad, Ctrl-click is the right button and there's usually no middle button, so dragging was only reachable through Ctrl. A press that moves more than 4 px becomes a pan. Reverse: `DRAG_THRESHOLD_PX` and `_on_button` in `ui/track_view.gd`.
- **Two-finger scroll pans and pinch zooms, which is the macOS map convention.** The mouse wheel zooms. View rotation is on Shift+scroll, Alt/Option+drag and Q/E, with R to put north back up, because Godot has no trackpad rotate gesture. A hint line in the map's corner lists the controls.

## 2026-12-15: the track holds still while it is edited (after Matt's Mac test)

- **After each edit, the whole layout is moved by the turn and shift that best match the layout from before the edit** (a weighted least-squares fit over 8 points per element shared by id, weighted by element length). Before, elements chained from a fixed start, so changing one element swung everything after it, and changing the first swung the whole track. Now the track's overall position and heading hold, and the change spreads around it. Why this approach: it takes every element into account and has no special cases. A centroid with a principal axis is ambiguous for round or square tracks and can flip by 180°. A fixed anchor element would just move the problem to another element. Reverse: use `Placement::AsEdited` for every edit in `editor/state.rs`.
- **One drag matches the layout from where the drag started**, so a slider dragged back to its first value puts the track exactly where it was. Each new gesture (a different key, a pause past the 1 s merge window, or an undo) takes the current layout as its reference.
- **Rotating and opening a file or preset are placed as they are**, so a rotation is not undone and a file keeps its saved placement. Adding at the open end, or in front of the first element, already leaves every other element in place, so the fit changes nothing there.
- **The fit is stored in the document's start pose; the rotation setting is unchanged.** The export, the preview and saved files therefore all use the same placement. Saves now round-trip floats exactly (serde_json `float_roundtrip`), so a reopened file matches bit for bit.

## 2026-12-15: racing line port (Racing line PRs 1/3 to 3/3)

- **Ported the line from this repo's `src/core/line`, not straight from racing-line-simulator.** Why: it is a near-verbatim copy of the legacy generator (only the AI-line helper differs), already wired to this repo's geometry, and its vitest snapshot gives the Rust port an exact reference (`tests/line_reference.rs`, matching to about 1e-11 m). Input simulation was left out, as Matt asked. Reverse: none needed.
- **One fixed edge margin, 1.05 m (`line::DEFAULT_EDGE_MARGIN_M`), as the web app.** The track builder has no car to take a width from. Reverse: make it a whole-track field.
- **`ai/fast_lane.ai` follows the racing line, starting at the line point nearest the road's start line.** Edge distances come from the line's offset. The oval CLI export (no layout, so no line) still writes the centreline. Reverse: pass the road centreline as the AI line.
- **`pit_lane.ai` and `data/ideal_line.ai` are not written yet.** The builder has no pit lane geometry, and `ideal_line.ai` is an undecoded version 3 format, so neither was "easy". Both stay open follow-ups.
- **Racing line edits are first-class in the editor model** (`Document::line_edits`, one undo step per drag), read from and written to the web app's `lineEdits` and `addedPoints` save fields. A field that does not parse is kept as read, as before.
- **Line editing in the Godot editor is a "Racing line" card plus the map.** The racing line is always drawn (red); its entry, apex and exit points show only while "Edit points" is on. Pressing a point claims the drag (so it moves the point, not the map); a new entry, apex or exit is placed with "Add point" and then a click on the road; Delete or "Remove point" removes the selected point; "Reset line" goes back to the generated line. Reverse: UI only.
- **A point past a closed circuit's start line is not drawn.** The legacy generator ignores edits to points outside 0 to the lap length (the closed-lap padding puts some exits there), and the web app hides them, so the port does too rather than showing a point that cannot move. Follow-up: wrap such points onto the lap in the generator, which needs a new reference case.
- **One export sequence for the CLI and the app (`Editor::build_export`).** Centreline, prepare, racing-line AI, build and verify run in one place, so `stb-export` and the Godot app cannot drift (review nit on PR 28). `ExportError` gained `Layout` and `Centreline` variants for it.

## 2026-12-15: resizable window and antialiasing

- **Content scaling is `disabled`** (was `canvas_items`), so maximizing keeps the side panels at 360 px and only the map grows. Reverse: set `display/window/stretch/mode` back.
- **Antialiasing uses 4x MSAA for 2D plus antialiased line and circle drawing.** Polygon fills rely on MSAA. Reverse: lower `msaa_2d` if it is slow on weak GPUs.
- **Window minimum is 960x600** so the two fixed panels never squeeze the map to nothing.

## 2026-12-15: the track stays fully static while it is edited (Matt's second Mac note)

- **Replaces the best-fit approach above (PR #26).** The best fit spread each change around the whole track, so the track still turned a little as a slider moved. Now an edit puts back the longest stretch of elements it did not touch exactly where it was: same id, same settings, and still joined to the same neighbour. The edited element and the shorter side move around that stretch. The stretch's shape is unchanged, so it neither moves nor turns. For example, editing the first corner leaves everything after it in place.
  - Why not a fixed anchor element: whichever element is chosen, editing that one would swing the rest.
  - The fallback is a best fit over every element, used only when every element changed (the all-widths control).
  - Reverse: `Anchor::held_run` in `editor/anchor.rs`. Return an empty run there to get the PR #26 behaviour back.
- **Points along an element are interpolated between samples, not snapped to the nearest one.** Sample spacing changes with the total length, so snapping made an untouched element look up to about 0.1 m off.

## 2026-12-15: antialiasing fallback for the Compatibility renderer

- **Band fills get an antialiased outline in their own colour.** Why: Matt's Mac log says 2D MSAA is not supported on GLES3 (the Compatibility renderer), so PR 29's setting does nothing there; antialiased lines work on every renderer. The MSAA setting stays for renderers that support it. Reverse: remove the two `draw_polyline` calls in `fill_band`, or switch renderer.

## 2026-12-15: AC track-building guide folded in (validator follow-up)

Source: the assettocorsamods.net "Build your first track" guide Matt linked. It is community lore, not a spec, so new rules are warnings, never errors, until Formula Libre or AC confirms them.

- **New validator warnings:** a folder name over 32 characters or outside `[a-z0-9_]`; collision mesh names that mention a second surface key (any case); zero-padded markers such as `AC_PIT_01`, which AC ignores (they no longer count towards pit boxes or numbering); timing gates past `AC_TIME_2`. Reverse: delete the helper (`track_id`, `extra_keys`, `ignored`).
- **A mesh whose physics ID is 0 (`0ROAD`) is visual, not collision**, as the guide says only IDs above 0 are physical. Mugello has none, so its result is unchanged.
- **`PIT` joins the built-in surface keys** (ROAD, GRASS, KERB, SAND confirmed by the guide; WALL and PIT also built in). Only ROAD still counts as drivable for the "something drivable" check.
- **Skipped an `AC_POBJECT` count limit**: the guide's "about 15" is too vague to check.
- **CI preset export ids are lowercased and cut to 32 characters** in `scripts/validate-exports.sh`, so our own exports meet the new rule.
- **Exporter and feature gaps went to the tracker, not this PR:** the exporter still allows uppercase, `-` and `.` in track ids; point-to-point (A-to-B) tracks; spawn height; pit lane surface; walls; optional data files; multi-layout folders.

## 2026-12-15: automated visual checks in CI (T-060)

- **Pictures come from our own `.kn5` reader, drawn in Godot, not from an AC or Formula Libre loader.** Godot cannot read `.kn5`, so `stb-godot` gets a `Kn5Scene` class (engine-free flattening in `render_scene.rs`, unit tested). Alternative: a Rust software rasteriser, rejected because the point is to exercise Godot's Compatibility (GLES3) renderer, which is what the Mac uses. Reverse: delete `godot/visual/` and the `visual` CI job.
- **Flat unlit colour per surface, no textures, no lighting, no MSAA.** Why: pictures stay stable across Mesa versions and GPUs, so the tolerance can be tight. Textures are checked by the validator (`stb-validate`), not by pictures.
- **Tolerances: 12/255 per channel, 0.2% of pixels for tracks, 2% for editor screenshots.** Goldens are drawn by software GL (llvmpipe) on Linux, so CI should match closely; text in editor shots is allowed more drift. If CI differs from goldens made elsewhere, regenerate from the CI artifact.
- **Goldens live in `godot/tests/golden/` (about 200 KB).** Two tracks (the oval and the square circuit), two views each, and two editor states.
- **Linux only.** The Mac and Windows jobs do not render: their GL stacks differ and macOS runners are scarce. The check runs the Compatibility renderer, which is the one that matters for Matt's Mac.
- **The job proves it can fail** by checking a wrong track under the oval's golden name.
- **One branch, one PR.** This thread may only push to its own branch, so the planned two-PR stack (Rust `Kn5Scene`, then GDScript and CI) is one PR with two commits.

## 2026-12-15: Mac test environment fixes

- **`scripts/build-godot.sh` deletes the old library before copying the new one.** On macOS, copying over a signed `.dylib` in place keeps a stale cached code signature, and Godot is killed on load (exit 137, no output). Reverse: none needed.
- **2D MSAA is off (`msaa_2d` removed from `project.godot`).** The app uses the Compatibility renderer everywhere, which does not support 2D MSAA and warned about it on every start. The edge antialiasing in `fill_band` (PR 33) does the job instead. This supersedes the MSAA lines in the two antialiasing entries above. Reverse: set `msaa_2d` again only if the app moves to Forward+ or Mobile.

## 2026-12-15: short start straights export with a smaller grid (Matt's Mac export failure)

- **Export fits as many grid slots and pit boxes as the straightest stretch holds**, up to the default 12, instead of failing. Slots and boxes shrink together so every car on the grid has a pit box, and `ui_track.json` lists the boxes actually placed. The export message tells the user how many fit and how long a straight the full count needs (172 m for 12 since the grid was staggered, see T-073 below). Why: short club and kart layouts (Matt's 499 m test track has 42 to 48 m straights) should still export, and the start line was already placed automatically on the straightest stretch. Reverse: call `start_on_straight` instead of `fit_markers` in `export/prepare.rs`.
- **The error that remains says how long a straight must be.** Only a layout with no straight stretch of 40 m (one slot plus one box) still fails, and the message gives that length. Choosing the start/finish element, and laying the pit boxes alongside the grid rather than ahead of it to fit more on a short straight, are open follow-ups.


## 2026-12-15: preferences and restore-on-launch

- **Preferences are a `ConfigFile` at `user://preferences.cfg`** (path is a constructor argument), holding the last open, save and export folders, the export track id, the map camera and the window size, position and maximised flag. Panels only call `get_text`, `folder` and `set_text`, so storage can be swapped. Reverse: replace `ui/preferences.gd`.
- **The track is autosaved to `user://autosave.stbtrack`**, one second after each edit and again when the window closes, never to a user-chosen path. It is restored on launch; with no autosave the view fits the default track. Why: a crash loses at most a second, and the user's own files are never overwritten.
- **Tests must never touch the real user's state**: `AppState.enabled` is a static switch that the three test entry points (`run_tests.gd`, `smoke.gd`, `visual_check.gd`) turn off.
- **A saved window position that is on no screen is ignored** (unplugged monitor); size is kept and clamped to the minimum.
## 2026-12-15: Gizmo3D and Terrain3D spike (T-054, Spike PRs 1/3 to 3/3)

Full findings: [`spikes/T-054-gizmo-terrain.md`](spikes/T-054-gizmo-terrain.md).

- **Replace Gizmo3D with our own handles** (`stb-core::handle` and `godot/ui/preview3d/height_handle.gd`). Gizmo3D is MIT and runs on 4.7.2, but it edits node transforms rather than model values, leaks an `Object` on every selection, needs the editor's class cache (which our project avoids), and is a single untested 1,632-line file. Reverse: vendor it under `godot/addons/` with its MIT and Godot notices, and drive it through its `_edit_translate` hook.
- **Replace Terrain3D with core-owned terrain** (`stb-core::terrain`). Terrain3D is MIT and runs on 4.7.2 (built from source), but it renders its own clipmap instead of our export meshes, bakes single meshes far over the kn5 vertex limit, would be a second store of heights, and adds an 18 MB native binary per platform with unsigned macOS builds. Reverse, or add later for very large terrain: feed it the Rust heightfield as a display layer through its image import.
- **Terrain edits are non-destructive**: the core keeps the sculpted "natural" ground and shows it conformed to the current road (2 m shoulder, 20 m blend). Why: moving the road must not lose sculpting, and sculpting must never cover the road. Reverse: conform once and store the result.
- **Square terrain tiles of 64 × 64 cells** (4,225 vertices), sharing border nodes. Why: they stay well under the 65,535 limit, cull well, and let a drag rebuild only its own tiles. Reverse: `TerrainMeshSpec::DEFAULT_TILE_CELLS`.
- **The preview's terrain uses 4 m spacing and a 200 m margin, and sits 0.25 m under the road; the camera's near plane is 1 m.** Why: coarse enough to rebuild while dragging, and the road no longer flickers at a distance. The core default sink stays 5 cm for the export. Reverse: constants in `terrain_session.rs` and `preview_view.gd`.
- **The 3D preview sits behind a Map / 3D preview switch above the map** (`ui/map_area.gd`), and the map stays the default. Why: the 2D schematic is the home base (VIZ-12). It is the smallest change to `main.gd`, which the racing-line slice also edits. Reverse: show both side by side.
- **Spike limits kept on purpose:** the road is level and drawn as a strip from the map edges, and terrain edits have no undo and are not saved. Each is listed as a follow-up in the spike write-up.
- **The UI goldens (`ui_default`, `ui_preset_selected`) were refreshed** for the new Map / 3D preview switch row above the map; the track renders are unchanged.
- **`terrain_api.rs` joins `lib.rs` and `glue.rs` outside llvm-cov**, since it only runs inside Godot. `test_terrain_preview.gd` covers it.


## 2026-12-15: choosing the start/finish straight (T-073)

- **Any straight can be pinned as the start/finish; with none chosen, export still uses the straightest stretch.** The choice is stored by element id in the save's `startElement` field, which the web app ignores. It only counts while that element exists and is a straight. Deleting the straight or turning it into a corner falls back to automatic placement, and undo brings the choice back. Why: the choice follows the straight through other edits and can never point at a corner. Reverse: `editor/start.rs`.
- **On a chosen straight the start line is a draggable part of it**, kept as metres from the straight's start (`startLineM`). The grid fits behind the line and the pits ahead, both inside the straight, shrinking together to what fits. A line dragged too near an end is moved to where one slot and one box still fit. With no drag, the line goes where the most fit, with the spare room shared evenly. Choosing another straight resets the line. Under 40 m (one slot plus one box), export fails with an error that names the start/finish straight. Corners can't be chosen because markers are placed by distance on straight road.
- **The map shows the start/finish even with no straight chosen**: the checkered line and grid boxes sit where export will put them, on the straightest stretch of a closed circuit. It's drawn the same way, but can't be dragged until a straight is chosen.
- **Grid count UI: option C (on the map)**, Matt's pick from the mockups. Grid slots are drawn as on a real grid (a white front bar with legs running back, plus a yellow position line), with a small badge for the count.
- **Grid slots are staggered, as on a real grid**: each slot sits 4 m behind the one before on the other column, so slots in the same column stay 8 m apart (they used to sit side by side in 8 m rows). A dozen now need 64 m behind the line (172 m of straight with 12 pit boxes, was 168 m). The map draws each box like Matt's photo: a 2 m white front bar, 3 m legs running back, and yellow lines carrying the bar on to either side, stopped at the road edge and the middle so they stay on narrow roads. Why: Matt asked for the markers to match a real grid. Reverse: `SLOT_STAGGER_M` in `scene/markers.rs`, drawing in `godot/ui/start_painter.gd`.
- **The start line is dragged on the map, not typed in**: a press within 10 px of the checkered line on a chosen straight claims the drag (ahead of panning), and the line snaps to the nearest point on that straight. The "Start/finish here" switch sits in the element inspector, on straights only. Why: Matt asked for a draggable subcomponent of the straight.

## 2026-12-15: preferences log fix and flaky heading test

- **`Preferences.get_value` checks `has_section_key` first.** `ConfigFile.get_value` logs an error for a missing key when the default is null (seen on a Mac first launch).
- **The "no heading jumps" property test now allows 1.25x `maxCurvature * step` instead of 1.01x.** Why: curvature is sampled only at points, so it can peak between two samples. A shrunk fast-check counterexample (seed 1035041649) showed the old bound failing by a hair, and 600 random tracks reach about 1.10. A real jump is many times larger. Reverse: tighten `HEADING_STEP_TOLERANCE` if the sampler gains a curvature bound.

## 2026-12-15: pit lane authoring (T-039, concept A, PRs "Pit lane 1/5" onward)

- **Matt picked concept A (the pit lane as its own element chain) plus extras.** Pitch: project file `mockups/pit-lane/index.html`. Extras: merges on either side of the track, merges draggable along the track, blend control points like the racing line, a body that can be any shape and size.
- **"Profile curves" read as: the body uses the full element set** (straights, corners, chicanes with width change), so its shape, length and width profile are free. Body widths use the main track's 5 to 20 m range. Reverse: add a separate width-profile curve to `PitLaneSpec` if Matt meant a cross-section.
- **Every place on the main track is an element id plus a fraction** (`TrackPoint`), like the start/finish line. Why: edits elsewhere never move the pit lane. Reverse: store centreline distances instead.
- **Merge attributes are side, place, taper length and blend points.** The taper is how far the lane runs along the track edge before turning away. More attributes (such as an exit angle) can be added to `Merge` without breaking saves.
- **A merge on the other side from the body is allowed in the model** (`crosses_track`) but needs elevation to build. Until the 3D work lands, the editor warns and export refuses it.
- **Defaults:** a new pit lane goes on the inside of the circuit (net corner turn), beside 40% of the chosen element, 12 m off the track, 10 m wide, 12 boxes 12 m apart, 60 km/h with the limiter starting 10 m before the body and ending 10 m after it. All of these are constants in `pit/defaults.rs`.
- **Body element ids are `p1`, `p2`, ... and blend point ids `n1`, `n2`, ... per blend**, so they never clash with main-track `e` ids.
- **Removing the element a pit lane sits beside rehomes the lane** onto the nearest remaining element rather than deleting it. Why: one track edit should not silently lose the pit lane. Reverse: drop the lane instead.
- **A pit lane that no longer builds is kept in the save** and flagged in the editor, instead of being dropped. Why: saves never lose work; the user fixes or removes it.
- **Pit lane settings are edited by JSON pointer** (`/entry/widthM`, `/exit/at/side`, ...), one core call for every field, so new attributes need no new glue. Alternatives: one setter per field.
- **Merge drags stay within a window around their element**, like the start line, so a drag can't jump to the other leg of a hairpin.
- **Merges have their own width** (default the pit lane's 10 m, same 5 to 20 m range), and the blend eases from the merge width to the body width with a smootherstep by distance. Why: Matt asked for entry and exit widths that differ from the lane and blend properly.
- **`PIT` is always defined in `surfaces.ini`** (`IS_PITLANE=1`, otherwise like ROAD), even with no pit lane. Why: one fixed surface table is simpler to test and harmless when unused.
- **The pit road sits 2 cm above the ground** (`PIT_LIFT_M`) so it never z-fights the grass where they overlap.
- **`pit_lane.ai` leaves the racing line 50 m before the entry and rejoins 50 m after the exit** (`AI_LEAD_M`), with the limiter speed as a cap between the limiter lines. The fast lane and pit lane share one encoder (`Ends::Closed`, `Ends::Open`). Reverse: `pit/export.rs`.
- **With a pit lane, the pit boxes are the lane's own** and are not cut to the start straight; `ui_track.json` `pitboxes` follows them.
- **A pit lane that crosses the track is refused at export** (and a lane with no room for boxes), until the 3D crossing work lands.
- **The pit lane follows the main road's heights**: each lane, box and AI point takes the road surface's height at its nearest station, with the sideways offset held to the road edge. Agreed with the elevation thread. Reverse: give the pit lane its own elevation points.

## 2026-12-15: 3D preview navigation matches the map (after Matt's Mac test)

- **The 3D preview steers like the top-down map**: two-finger scroll or a left drag pans, pinch or the wheel zooms, and Option/Alt+drag, a right (two-finger click) drag or Shift+scroll turns and tilts. Cmd/Ctrl+scroll zooms. A left click that does not move places the handle, and a press on the knob drags it. Why: a Mac trackpad has no wheel or middle button, so the first version could only rotate there. Reverse: `godot/ui/preview3d/orbit_controls.gd`.
- **Grabbing and placing the handle are separate core calls** (`grab`, `place`; `pick` still does both), so a press can wait to see whether it becomes a pan before it moves the handle.

## 2026-12-15: showing and reversing the driving direction

- **Direction arrows are painted on the road on the map**: white chevrons every 40 m along the centreline (which runs in driving order), spaced wider when zoomed out so they never crowd closer than 90 px, and never drawn smaller than 7 px. Why: Matt asked for arrows on the surface. Reverse: `godot/ui/direction_painter.gd`, called from `track_view.gd`.
- **"Reverse direction" (Track card) drives the same road the other way, as one undo step.** Elements run in the opposite order, each mirrored so the road is unchanged: a corner turns the other way, its radius-change slider flips sign, it starts at the width it used to end at and its width change becomes the inverse ratio; straights and chicanes read the same both ways (a left-right chicane stays left-right). An open layout starts where it used to end; a circuit keeps its start point, facing back. Element ids are kept, so the selection, the start/finish choice and each element's remembered kinds follow their elements, and the start line keeps its spot on the straight. The grid, pits and export follow automatically because they are built from the layout. Reversing twice gives the original back, except for a corner narrowing by more than about 23 %, which would need more than the slider's 30 % widening and is clamped. Width fades at joins sit on the downstream side, so they move to the other side of each join; the centreline itself is exact. Reverse: `editor/reverse.rs`.
- **Racing line edits move with the road**: the default line is rebuilt for the new direction; an added point keeps its spot (entry and exit swap); a moved or removed default point is matched to the nearest default point of the mirrored kind within 15 m and moved to the same spot, otherwise dropped. Reverse: `editor/reverse_line.rs`.
- **A track with a pit lane is not reversed yet**: the button explains that the pit lane must be removed first. Why: the pit lane is mid-build in its own thread (T-039), and reversing it swaps entry and exit and flips the body; that belongs with the pit lane work.

## 2026-12-15: path-solver property test measures at the handle's pinned row

- **"Default points sit on the line" is checked at the control row each handle is pinned to, not at the handle's own distance**, against the line's offset interpolated between output samples, with a bound of the B-spline's own smoothing there (a sixth of the line's second difference across neighbouring rows) plus 0.075 m. Why: the old test (nearest sample, 0.25 m) was flaky. The line is a cubic B-spline over control rows about 1 m apart and the solver pins each handle to its nearest row, so at the handle's own distance the line is off by up to half a row times its slope (0.3 to 0.55 m on chicanes). At the pinned row the miss is only the spline's smoothing; across 30,000 random handles the excess peaked near 0.04 m, and 15,000 property runs (including seed 2092004728) pass. The row is rounded exactly as the solver rounds, since a handle half way between rows otherwise lands on the wrong one. Handles within 3 rows of another handle (a double apex) or of either end are skipped, because there the spline deliberately smooths kinked pins (up to about 0.45 m). Alternatives: interpolation with a wider fixed bound (0.3 m still failed) or changing the generator's test data to put handles on rows (hides the real snap). `CONTROL_STEP_M` is now exported from `src/core/line/generator.ts` for the test. Reverse: `src/core/line/path-solver.test.ts`.
- **Known behaviour, not fixed** (legacy TypeScript line code): a default handle is drawn at its own distance but pinned to the nearest 1 m row, so on steep chicane lines the dot can sit up to about half a metre off the drawn line, and a double apex a metre apart is smoothed by up to about 0.45 m.

## 2026-12-15: single grid slots and pit boxes (T-090, PRs for Grid slots 1/3 to 3/3)

- **Moves are stored as nudges from the design's own place** (`slotNudges`, `boxNudges`), not absolute positions. Alternative: absolute positions per slot. Why: the grid's rules (row gap, columns, road width) keep working and moved markers keep their offset; the design stays `Copy`. Reverse: replace the arrays with absolute places in `grid/nudge.rs`.
- **Add appends, remove renumbers.** Numbers follow list position so `AC_START_n` and `AC_PIT_n` stay contiguous, as AC needs. Alternative: free-form numbering.
- **Edit mode is a switch in the Grid and pits card**, so clicks on the map are not grabbed when it is off. Details in `decisions/grid.md`.

## 2026-12-15: pit boxes beside the grid are a negative first-box distance (T-074)

- **Choice:** `pitFirstM` may go down to -150 m instead of adding a switch; the start straight's reach takes the further of grid and pits on each side. **Alternatives:** a "beside the grid" toggle, or a centre-on-grid button. **Why:** one field, no save-format change, default exports unchanged. Details in `decisions/grid.md`.

## 2026-12-15: replay cameras dropped (T-040)

- **Replay cameras (`cameras.ini`) are not built here.** Matt: they will be handled in the Formula Libre sim application itself. PRs #131 and #132 (writer, planner, export wiring) were merged and then reverted; #133 (validator, docs) was closed unmerged. Why: the sim owns its replay cameras. Reverse: re-apply the reverts of #131 and #132 (the work is in git history). The other optional data files in T-040's description (`crew.ini`, `lighting.ini`, `audio_sources.ini`, `AC_POBJECT`/`AC_AUDIO` dummies) were never started and stay unscheduled.
## 2026-12-15: walls in the 3D preview (T-022 follow-up)

- **Picked "walls in the 3D preview" as the next slice**: the tracker is in private files this thread could not read, so I took a named "still to do" from the log that needs no AC test. Reverse: none needed; pick another item next.
- Other choices (ground, materials, golden) are in [`decisions/walls.md`](decisions/walls.md).


## 2026-12-15: tool and panel access (design only)

- **Matt picked "C+"** (floating, canvas-first, with a menu bar) from four clickable directions. Spec: [`designs/panel-access.md`](designs/panel-access.md); mockup source in project files `mockups/panel-access/`.
- **Export moves out of the tools into File**, with "Export to" listing export modules so more simulators can join later. Why: Matt's call; export is a file action, not an editing tool.
- **Units preference is display-only**; `.stbtrack` files and exports keep metres. Why: files stay portable between users and the web app. Reverse: none needed until a slice builds it.
- **One active tool at a time** replaces the per-card "Edit on map" switches, so handles on the map always belong to the open tool. Reverse: let tools stack again in the dock state.
- **Tool shortcut keys avoid Q, E, F and R**, which the map already uses. The exact letters are a proposal for the building slice to confirm.

## 2026-12-15: start/finish slides along a whole run of straights

- **Choice**: the start/finish straight is the whole run of consecutive straight elements around the chosen one (`Document::start_run`). The start line slides along all of it, and export fits the grid and pit boxes to the combined length. `startLineM` is now measured from the run's start (identical to before when the chosen straight has no straight neighbours; a save that pinned an element inside a longer run reads from the run's start instead).
- **Alternatives**: keep it per element and let the line cross element ends (compatible saves, but a clunky coordinate); merge elements in the data (loses the user's structure).
- **Limits**: a run does not wrap across the lap origin (last plus first element count as two runs). Automatic placement already works on heading, so it was never limited to one element. Reverse: restore `start_straight` to the single element's length.
- Choosing another element of the same run keeps the line where it is; every element of the run shows the start mark.

## 2026-12-15: C+ editor layout built (menu bar, floating tools, palette, units)

- **Choice:** one command list drives the menus, shortcuts and Ctrl+K palette; menus show keys but never run them. Export modules are scripts in `ui/shell/export_targets.gd` (Assetto Corsa first). Opening a tool turns its map editing on and hides the old "Edit on map" switches. The inspector anchors to the clicked map point and docks top-right when there is none. Units are one app-wide display setting; text from the core is converted by rewriting "<number> m". **Alternatives and details:** [`decisions/panel-access.md`](decisions/panel-access.md).

## 2026-12-15: Safe tool switching and selection (usability slice B: B-04, B-07, U-36)

- **Choice:** a map click never switches the open tool. A road click selects an element only in the Elements tool (or with no tool open); in any other tool a click that misses that tool's own objects clears the selection. Opening, switching or closing a tool clears every selection and hides the inspector. B-07 (selection changing on tool switch) is covered by the same rule, as the selection is now always empty after a tool change.
- **Alternatives:** ignore road clicks entirely in other tools (keeps a stale selection); require Alt/Ctrl to select across tools (hidden gesture). Clearing on a miss matches what a click on empty canvas does elsewhere.
- **Not done:** view changes (2D, Elevation, 3D) do not clear the selection; U-36 and Matt's note name the tool. Easy to add if wanted.

## 2026-12-15: Slice A, cards stay where the screen puts them (B-01, U-01, U-08, U-21)

- **Choice**: the inspector and the tool card are anchored to the screen, never to the map. The inspector docks top-right (left of the view column) every time and no longer follows the selection or the map; the pin button is gone because docked is now the only default. Both cards drag by their header, clamp inside the canvas, remember their place per card (`card_positions` in preferences) and reopen there; double-clicking a header puts a card back. Alternatives: keep "follow the selection" as an opt-in (more code and a setting for a behaviour that caused the bug), one remembered place per tool (more places to lose track of).
- **U-08 / U-21**: the Elements list grows with the track (10 to 60 rows, the card scrolls past the window); the Add/Insert/Delete row now sits above it. Status labels in tool cards reserve two lines, and Timing's list moved below all its buttons, so primary buttons stay at a fixed y.
- **Not in this slice**: global dialogs (Matt items 3 and 5, U-30/U-31) get the same movable rule in their own slice; they are separate windows.
- Reverse: `ui/shell/floating_card.gd`, `floating_inspector.gd`, `card_layout.gd`.

## 2026-12-15: usability review slices and tracker ids

- **Matt approved every item of the usability review** (including his own notes U-30 to U-37 and B-10), so slices A to O are queued from the report in `usability-review/` (project files). Chicane removal (slice O) must keep old and web-app files opening by converting each chicane into straights and corners.
- **Never reuse a tracker id for different work.** Cited ids in PRs, logs and tests would silently change meaning. New work gets a new id; a dropped task keeps its id marked dropped (as T-040).

## 2026-12-15: Slice K, global dialogs movable and distinct (U-30, U-31)

- **Choice**: every global dialog (Preferences, Export settings, Open, Save as, photo and export-folder choosers, Keyboard shortcuts, About) is wrapped by `ui/shell/global_dialog.gd`. It reopens where the user last closed it (`dialog_positions` in preferences, pulled back inside the window if it shrank) and the dialog's own title bar drags it. Looks: a `GlobalDialog` theme variation (accent outline and accent title text) plus a dimmed backdrop over the window while one is open. Tool cards stay plain dark floating panels with a tool icon.
- **Alternatives**: our own drag code on the title (more code; Godot's embedded windows already drag); a different title-bar fill (the title bar is part of the border style, so only the outline and text colour change cleanly); one shared backdrop node (needs the three panels to share an owner, so each dialog owns its backdrop instead).
- **Not stored**: dialog size (position only). Reverse: delete `global_dialog.gd` and restore `popup_centered`.

## 2026-12-15: Slice L, dock order and larger view icons (U-32 to U-34)

- **Choice**: dock order is now Track then Elements, and Pit lane then Grid and pits; the Track and Elements keys swapped too (Track 1, Elements 2) so the key order matches the icon order, as the review suggested. Pit lane and Grid keys stay P and G. The view icons are 35 px in 63 px buttons (75% over 20 and 36), set by constants in `view_column.gd`.
- **Alternatives**: keep keys 1 and 2 on their old tools (key order would disagree with icon order); scale through the theme (the buttons share the dock's icon style).
- **Reverse**: swap the entries back in `tools.gd` and restore the constants.

## 2026-12-15: Slice L goldens regenerated locally

- **Choice**: the six UI visual goldens changed by the new dock order and larger view icons were regenerated with `scripts/visual-check.sh --update` (Mesa software GL under xvfb) because the CI artifact host is not reachable from the dev container. CI's visual check stays the arbiter.
- **Alternatives**: download the CI artifact (blocked by network policy); ask the reviewer to fetch it.
- **Reverse**: replace the goldens with the CI run's `visual-checks` artifact pictures.
## 2026-12-15: Test runners fail on engine errors (slice N, B-10)

- **Choice:** `scripts/run-godot-tests.sh` runs the smoke and unit suites and fails on any `SCRIPT ERROR`, `ERROR:`, parse error, missing function or invalid-window line, not just on the exit code. CI uses it. Lines a test provokes on purpose (garbage image bytes) or the `--headless` dummy renderer causes are listed with reasons in `godot/tests/expected-engine-errors.txt`; the broken-test case is covered in `scripts/tests/test-godot-log.sh`.
- **Alternatives:** fail on every line (the unit run has deliberate bad-image tests and headless render limits); skip those tests (loses coverage of the failure paths).
- **Follow-up for Matt:** the unit run still reports exit-time leaks of DPITexture and FontFile instances held by static theme/icon caches (allowlisted, smoke run is clean). Worth a cleanup slice.
- Repaired: `smoke.gd` used a removed `preview_button` (now `show_view`); `test_track_session` called `export_track` on the Rust session (now `start_export`/`poll_export`); also fixed a test opening two exclusive dialogs and a test cleaning a folder before it existed.
## 2026-12-15: Pit entry and exit roads (T-102, T-103)

- **Choice:** entry/exit roads keep their width until a new per-merge `areaTaperM` (default 20 m, also for old files) and ease into the pit area only there; a new `leaveDeg` (0 to 30°, default 0) turns the road off the track edge at an angle. Details in [`decisions/pit-roads.md`](decisions/pit-roads.md).
- **Alternatives:** default the taper to the whole blend (the old look); auto-shorten the taper to hide the leave-angle corner; a draggable tension handle (later).
- **Reverse:** set `areaTaperM` to 500 for the old uniform taper and `leaveDeg` to 0.

## 2026-12-15: Godot import abort fixed by the 4.7 API feature

- **Choice:** removed the "`--import` aborts on exit" known issue from `crates/README.md`: building with `api-4-7` (#153) fixed it; Matt's Mac ran `--import` six times, including a fresh import, all exit 0. **Open item:** the exit-time DPITexture/FontFile leak noise in the unit run (see slice N entry) needs a tracker ticket (the tracker is in Matt's private files, so the coordinator adds it).

## 2026-12-15 Slice M: per-tool views (U-35)
- **Done when:** choosing a tool never changes the view (Map, Elevation, 3D preview) unless the tool cannot work in it, and the view comes back when the tool closes or is replaced.
- **Choice:** `ui/shell/tool_views.gd` lists the views each tool works in. Map-only: every tool except Elevation (Elevation view or 3D preview, Elevation view preferred), Drivable areas and Land terrain (Map or 3D preview, Map preferred). A tool opens in the showing view if it works there; otherwise it takes its preferred view and remembers the view it left, which returns on close or when another tool replaces it. Picking a view yourself cancels the return and, when the open tool works there, becomes that tool's preferred view (saved as `tool_views` in preferences; also set on Preferences > Editor). This removes the old "Elevation editing opens the 3D preview" jump (pressing H on the map).
- **Alternatives:** always jump to the preferred view on open (disorienting, the tester's complaint); never return the view on close (leaves the user in a view the tool forced on them); let Kerbs, Walls and others work in Elevation or 3D (they edit on the map only).

## 2026-12-15 Slice C: layout editing basics (PRs #157, #159, #160 and C 4/4)
- **Done when:** one Track tool holds the track settings and the elements list, a corner's radius is typed in metres, typing a length unticks Automatic, the view follows adds and length changes, and elements can be split, duplicated and reordered.
- **Track and Elements are one tool (T-100).** The dock's Track tool opens one card: track settings on top, the Elements list below. Elements is no longer a tool, and key 2 is free; Track keeps key 1. Alternatives: keep two tools in one icon with a tab strip (more clicks); merge the two panels' code (they stay separate, stacked by `ui/track_card.gd`).
- **Corner radius in metres without a save change (U-04).** The field is a virtual `radiusM`: it reads the corner's centreline radius and writes the `tightness` that gives that radius at the corner's width (the exact inverse). Saves still hold `tightness`, so web files open unchanged. Radii past either end clamp to it, so a sweeper cannot go wider than `5 x width + 10` m yet (the old slider's own limit). Changing the width moves the radius (the tightness is what is kept), and the slider's ends print "Hairpin 5 m" and "Fast 50 m" for the width. Alternative: store the radius in the save (breaks the web app's files, and a width change would need a rule anyway).
- **Straight length slider is fixed and logarithmic (U-03).** 1 m to 1,000 m for every straight, with `exp_edit` so short values stay reachable; longer values can still be typed. Chicanes are gone (slice O); the pit lane's corners keep a size-based range. Alternative: no slider for straights.
- **U-02 needed no change.** Typing or dragging a length already sets it and clears Automatic (the refresh unticks the box); a new test pins that. The report's "greys out" was an earlier build.
- **Camera follow (U-05).** After an edit made in the Elements list or the element inspector, if the selected element's edges reach within 12 px of the view's edge or past it, the map refits the whole layout (the F key's behaviour). A view you zoomed into on purpose also refits when the edit pushes the element out of it. Other tools' edits never move the view.
- **Duplicate, Up and Down are buttons; no drag to reorder (U-06).** The report proposed drag to reorder; a list drag is fiddly in Godot's `ItemList` and buttons cover it. Reverse: add `_get_drag_data` to the list later. A duplicate goes straight after the original with a new id and no features; a move takes the element's id with it, so its kerbs, walls and so on follow it (the road reshapes, and a closed loop may open).
- **Split here (U-06, needed by slice O).** Straights only. The marker starts mid-straight, drags along the road (it claims the left press like the start line) or takes a typed distance; "Split" cuts there. Both halves get explicit lengths that add up to the original; each must be at least 1 m. Every feature anchored to the straight goes to the half holding its place, so the road and everything on it stay put. Cutting a straight that was on "automatic length" fixes both halves' lengths.
## 2026-12-15 T-110: terrain gap on steep roads
- **Done when:** the 3D preview's ground meets a steep road's edge with no gap, and a steep circuit exports and passes `stb-validate`.
- **Choice:** neighbouring road segments count as one road in `conform_to_road`'s tie-break (nearer centre wins); only non-neighbours (crossings) take the lower road. Export unchanged (it had no gap). Details in `decisions/steep-terrain.md`.
- **Alternatives:** a height-difference threshold (fragile on steep roads); a slope-limited wide blend for the export land (tried, steps between roads at different heights, dropped).
- **Why:** the lower neighbour pulled the ground about 1 m under a 45% road at its edge. For Matt: if a gap shows in an exported model, send the track.


## 2026-12-15 T-127: gentle embankment beside high roads
- **Done when:** terrain beside a very high road (and between roads at different heights) meets the road with no gap and falls away gently with no height steps, in the preview and the export; a steep circuit passes `stb-validate`.
- **Choice:** every seam in reach shapes the ground (inverse-distance weighted, sharp beside a seam, linear between seams), and the blend widens with the height difference (target grade 0.6, 20 to 100 m). Shared `terrain::blend` used by the export land and the preview. Details in `decisions/steep-terrain.md`.
- **Alternatives:** nearest seam only (steps between roads); one fixed exponent (either off-height shoulders or a cliff at the midline); fixed wider blend (loses the crisp edge on flat circuits).
## 2026-12-15 Slice O (U-37): remove the chicane element
- **Done when:** "chicane" is gone from every Add/Insert menu, kind list, preset and default, and an older `.stbtrack` with a chicane opens as the equivalent straight and corner elements with its kerbs, walls, elevation points and sector lines still in place, and the export passes `stb-validate`.
- **Choice:** the typed model has only `straight` and `corner` (`ElementSpec::Chicane`, `ElementKind::Chicane`, the chicane fields, the chicane line smoothing and `Shape::Chicane` are deleted). Old files are converted on load by `layout::migrate_chicanes` (`layout/legacy.rs`), which works on the save's JSON before the typed read, in both file readers. A chicane becomes a corner, a straight link (only where the old one had one, the tight setting) and the opposite corner. Its first part keeps the old id, the others take the next free `e<N>`; places anchored to it (elevation points, profile slices, kerbs, walls, areas, sector lines, pit attachments) move to the part holding that fraction of its length. The pit lane body is converted the same way. Pit lane element ids come out as `p<N>`.
- **Radius, turn and length keep the old road.** Each corner turns the old lobe angle (25° to 65°) at the old radius, set through the corner's radius slider. Where the old chicane had a custom length, the radius stretches with it; a radius past the slider's fast end (60 m at 10 m wide) is held at the slider's end, and one under the old minimum is held at that minimum. The converted road matches the web app's chicane geometry within 1e-4 m on every reference track (`layout_reference.rs`).
- **Alternatives:** keep `Chicane` as a read-only legacy variant in the typed model (rejected: every `match` keeps a dead arm and the UI could re-create it); convert in each reader after the typed parse (rejected: stations are checked against ids while reading, so ids must be final first).
- **Known effects:** (1) a racing line over a converted chicane is the generic corner-complex line, not the old "least bend" chicane path, so it differs slightly, and racing-line edits are keyed to corner numbers, which shift after a converted chicane, so an old edit may land on another point or none; (2) the legacy web app (`src/`) still has the element, so the TS fixtures keep a chicane case, which the Rust tests convert (layout) or skip (line); (3) preset 02 now holds the two corners (same road); its file name still says chicane. Reverse: restore the deleted variant from git history (`git revert` of the slice).
- **Also:** B-02's trigger is gone; U-06 is just split, duplicate and move (done in slice C). New CI fixture `legacy-chicane-circuit.stbtrack` (the review circuit saved with a chicane, plus kerbs, walls, elevation, areas, sector lines and a pit lane) is exported and validated.

## 2026-12-15 Slice F 1/3: track details in Export settings (B-09)
- **Done when (slice F):** Export settings has a Track details group that lands in `ui_track.json`; the error toast clears itself and has a close x; Save shows "Saved" and an unsaved dot; moving Start/finish warns about a far pit lane and keeps sector lines on the road.
- **Choice:** the details (display name, country, city, description, tags, author, version) live in the document (`stb-core::details::TrackDetails`, saved as `trackDetails` only when something is set, with undo), not in preferences, so each track keeps its own and the export of a saved track is repeatable. An empty field keeps the old default (display name = file name, country and city "Unknown", tag `circuit`); author and version are left out of `ui_track.json` when empty. Text is limited to 500 characters; up to 12 tags of 32 characters, typed comma separated. The field list and hints come from the extension (`TrackSession.track_details`); the panel sends a field on Enter or when it loses focus, so one edit is one undo step.
- **Alternatives:** store them with the export settings (lost on a new track, not in the file); a free-form `ui_track.json` editor; emit empty `author` and `version` keys always (Mugello has none, so omitted).
- **Not done:** geotags and `url` (the report did not ask for them); the Export settings dialog now scrolls because the group makes it taller.

## 2026-12-15 Slice F 2/3: toast clears itself, "Saved" and the unsaved dot (B-05, U-28)
- **Choice:** the status card is now a `StatusToast`: it clears itself after 6 s (messages and errors alike), has a close "×" button, and keeps every message in a bounded history (100) shown by Help > Message history. A save shows "Saved <file>". The menu bar's file name gets a "● " before it while the track has unsaved edits. "Unsaved" is the session comparing the document with the one last opened, saved, or started as new or from a preset, so undoing back to the saved state clears the dot (`Session::is_modified`).
- **Alternatives:** a dirty flag set on every edit (never clears on undo, and misses edits that skip the panels); errors that stay until dismissed (the report's complaint); a status bar history panel on screen (a dialog costs no space).
- **Note:** the shown file name now updates right after Save as (before, it caught up on the next edit).

## 2026-12-15 Slice F 3/3: far pit lane warning and sector lines (B-08)
- **Choice:** when the user has chosen a start/finish and the track has a pit lane, the Track card warns "Pit lane is N m from the start line." once it is more than 500 m away (`PIT_FAR_M`, measured along the lap the short way, from the start line to the stretch between the lane's entry and exit; zero inside it), with a "Move pit lane to the start" button. The button slides the lane's entry, exit and body anchor by the same distance so its middle sits at the start line (one undo step; refused with a reason if an open section's end would be passed or the lane's own checks fail). Nothing moves by itself.
- **Sector lines already stay on the road.** A placed sector line is a station (element and fraction), and export measures its share of the lap from the export's start line, so moving the start never moves the line on the ground (a new test pins it). Only automatic timing (no lines placed) is a fixed third and two thirds of whatever lap is exported, so it shifts with the start by design.
- **Alternatives:** move the pit lane automatically with the start (surprising, and the user may want it elsewhere); warn at a smaller distance (a pit lane beside the grid is normally within 300 m; 500 m leaves room for long pit lanes); no automatic-sector change (the report only asked for placed lines).
- **Not done:** no warning when the start is automatic (the pit lane and start are not tied by the user then).

## 2026-12-15 Slice E (U-14, U-15): map layers and visibility
- **Done when:** a Layers popover (View menu and view column) switches kerbs, walls, land terrain, drivable areas, racing line, pit lane and sector lines on and off on the map, terrain points show muted outside their tool, and a drivable area's boundary points show only for the selected area.
- **Choice:** one `MapLayers` object (`godot/ui/map_layers.gd`), saved in the preferences (`map_layers`), all layers on by default. A layer whose tool is open is always drawn, whatever its switch says, so editing never works on something invisible. Kerbs and walls were already drawn outside their tools in the current build, so for them this slice adds the switch; terrain points were the layer that was truly hidden, and now show as a muted ring and small dot (no number) while their tool is closed.
- **U-15:** area handles (anchors and boundary points) are drawn and pickable only for the selected area; click an area's fill to select it. The fill was already drawn at 0.9 opacity, so it is unchanged. Alternatives: dim other areas' handles (rejected: still clutter).
- **Not done (deferred):** the "simplify" button for bands (8 m spacing); it needs a core change and is a separate small slice. The background photo keeps its own show/hide in its card, so it is not in the Layers list.
- **Goldens:** the seven `ui_*` goldens were regenerated locally (new Layers button under the view icons), as in slice L; CI's visual check stays the arbiter.
## 2026-12-15 Slice H (U-23, U-16): 3D preview framing, relief and wording
- **Done when:** the 3D preview opens framed on the track (and F re-frames it), zoom stops short of ground level, hills show with a relief overlay and optional height exaggeration, and the land terrain list says "radius" like its inspector.
- **Choice:** the frame uses the road and drivable areas, not the whole ground square (that was why the track looked like a thin line and F seemed to do nothing; F was also not wired to the 3D view at all, so View > Fit view now frames it). Zoom limits follow the framed size (closest 4% of the framed distance, never under 20 m; farthest 6 times it). Relief is a preview-only shader pass (`shaders/preview_relief.gdshader`: hillshade, faint height tint, contours every 5 m) chained onto a copy of the land material, so the export shader and the shared material are untouched. Height exaggeration (1×, 2×, 3×, 5×) stretches a `world` node that holds all track geometry; mouse rays and camera distances are mapped back into true track space, so picking and drags stay correct. A Relief switch and a Height choice sit bottom-left of the preview.
- **U-16:** the land terrain list row now reads "N · +H m · R m radius" (was "2R m across"), matching the inspector.
- **Alternatives:** exaggeration inside the vertex shader (rejected: the handle, knobs and picking would not follow); saving the two options in the preferences (not done: they are per-session view settings, easy to add if wanted); a contour interval that follows the exaggeration (rejected: contours should stay at real heights).
- **Known effects:** with exaggeration above 1×, knob and handle shapes are stretched with the world (they still pick correctly). Three preview goldens were regenerated locally (`ui_preview_3d`, `ui_preview_kerbs`, `ui_preview_walls`); CI's visual check stays the arbiter.
- **2026-12-15 Drivable area tools (T-131, T-133, T-134):** Drivable areas are a 2D-only tool (opening from 3D or Elevation brings up the map, the 3D click no longer drops a terrain handle); "Place default areas" replaces all areas with gravel plus asphalt run-off outside every corner (like default kerbs). Details and alternatives in [`decisions/ground-model.md`](decisions/ground-model.md).
- **2026-12-15 Timing tool rework (T-137 to T-140):** optional separate timing line, sectors counted from the timing line, start/finish placed from the Timing card, "Add automatic sectors". Table in [`decisions/timing.md`](decisions/timing.md). The "Start/finish here" checkbox is removed from the Elements inspector. For Matt: the supervised AC check of a separate timing line is still to do.

## 2026-12-15: workflow tooling (scripted chores for threads)

- **Done when:** a thread can read its context, run every CI gate, open a PR, read a stack's state and triage a red check with one tested command each, and CI calls the same scripts.
- **One script per chore over one shared, tested library** (`scripts/lib/gh-pr.sh`, `gates.sh`, `context.sh`). Alternatives: one do-everything script (rejected: Matt asked for one per chore, and small commands are easier to allow and to read); logic repeated in each script (rejected: drift). Reverse: delete the scripts; nothing else depends on them.
- **The scripts live in the repo, not only in skills.** Why: every thread that clones the repo has them, they are reviewed and tested like other code, and a skill then only has to name its command. Skills (dev slice, review and merge) are proposed to Matt separately and stay thin.
- **CI calls the scripts** (`scripts/lint-scripts.sh`, `scripts/coverage.sh`), so the local gate and CI cannot drift; `scripts/tests/test-gates.sh` fails if a gate command is no longer in a workflow. The shellcheck list is now every `scripts/**/*.sh` (was a hand-kept subset).
- **Godot bridges are exempt from Rust coverage by name (`*_api.rs`)**, not by a hand-kept list. Why: 6 of the 24 failed CI jobs in the last 72 failed runs were the coverage gate, and the list needed a hand edit for every new bridge. It matches the same 19 files as before. Risk: logic could hide in a file named `*_api.rs`; the reviewer checklist covers it. Reverse: restore the list in `scripts/coverage.sh`.
- **`pr-stack.sh merge` refuses unless the PR is open, on the default branch, free of conflicts and green on every required check**, and always uses a merge commit. macOS checks are optional (as `continue-on-error` in CI), via `STB_OPTIONAL_CHECKS`.
- **`claude_log` was not restructured.** `scripts/context.sh` selects from the existing files instead. Why: slices in flight edit the Status section, and moving it would conflict with them. Reading the rules plus an index is about 10 KB against 106 KB for the two files. Alternative for later: split Status into per-feature files.
- **`DECISIONS.md` merges by union** (`.gitattributes`), so two slices appending to it do not conflict in local merges. It can leave a line under the wrong heading, so check the end of the file after such a merge. GitHub's own merge button does not use it, so a conflict there is still resolved by merging main locally.
- **The visual golden check is not in `check-all.sh`.** CI is the only source of goldens (the manual refresh workflow), so a local render proves nothing.
- **The legacy web PR template was replaced** (it asked for a Cloudflare preview and phone viewports) with one that carries "Done when", merge order and the current definition of done.
- **macOS jobs run on main pushes and manual runs, not on pull requests** (Matt approved after asking what it changes). Why: most of the last 72 "failed" runs were only a cancelled macOS job, so red meant nothing. Effect: a Mac-only break shows after merge, and a branch's macOS bundle needs a manual run of the Rust workflow. Reverse: remove the two `exclude` entries in `rust.yml`.
- **The legacy web jobs are skipped when no web file changed**, by a `changes` job and job-level `if`, not by workflow `paths`. Why: the four web checks are required by the main ruleset, and a workflow that never starts leaves a required check waiting forever, while a skipped job passes it. The fixtures the web tests write for the Rust core count as web files. Reverse: drop the `if` lines in `ci.yml`.
- **`check-all.sh` adds the Godot and web gates from the changed files** (`scripts/lib/areas.sh`, the same table CI uses). Why: Godot smoke and unit tests were 12 of the 24 failed CI jobs and only ran in CI. `--no-auto` turns it off; an unknown base runs both.
- **The Godot CI job works out its platform from the runner** (launcher, archive type), replacing the per-platform matrix `include`, because `include` entries would bring an excluded macOS back.
- **Actions updated** to `checkout@v7`, `setup-node@v7`, `upload-artifact@v7` (GitHub warned about Node 20). `release.yml` keeps its `upload-artifact`/`download-artifact` pair on v4: its publish job only runs on a tag, so a new pair could not be tested here.
- **Runs on main are never cancelled** (each gets its own concurrency group). Why: all 19 of the latest Rust runs on main had been cancelled by the next merge, so main never finished a run: no macOS build (they now come from main only) and no saved build cache for branches to start from. PR runs still cancel on a new push. Reverse: restore `group: rust-${{ github.ref }}`.
- **Each slice writes its status to `claude_log/slices/<slice>.md`; the Status list and Changelog in `PROJECT_CONTEXT.md` are frozen.** Why: every slice appended to the same two lists, so parallel slices conflicted (this thread hit one) and the file grew to 46 KB. Alternatives: union merge for that file (rejected: an edited entry would be kept twice); moving the old entries now (deferred: open PRs still append there, and the move is mechanical). Decisions stay in `DECISIONS.md`, as the project instructions say. Reverse: unfreeze the list and delete the notes folder.
- **`scripts/coverage.sh` prints a digest, not llvm-cov's per-file table** (reviewer feedback: `ci-failures.sh` showed the whole table). It lists each file with an untested function, then the totals; `STB_COVERAGE_TABLE=1` brings the table back. A failing run is now about 3 lines instead of about 2,100. If no table was produced (build or test failure), the last 40 lines are shown.

## 2026-12-15: Dev tooling: readable work units

- **Done when:** a person can read any slice, thread or PR title and know which part of the product it is about, and the tracker, the log and PR titles use the same words.
- **One hierarchy: Milestone > Feature > Slice > PR, with tickets attached to slices** (`WORK_UNITS.md`). Matt asked for a way to merge how people divide the work with how agents do. The feature is the level people already use ("the pit lane"); the slice stays the agent-sized unit.
- **A slice is named `<Feature>: <outcome>`**, replacing letters ("Slice I") and loose theme names ("Pit slice"). Alternatives: keep the letters with a legend (rejected: nobody should need a legend); number slices within a feature (rejected: a number says nothing either); put the milestone in the name (rejected: it is already a tracker column and slices sometimes move).
- **A fixed list of 20 features** (`features.txt`), by what a user sees, not by the requirement codes (TRK, VIZ, SURF), which stay in the tracker's Category column. `Editor` and `Dev tooling` catch shell and process work. Reverse: edit the list.
- **PR titles are `<slice name> (N/M): <what>`**, so the brackets keep the count apart from the two colons. Old titles (`M2 3/8: ...`, `Reverse with a pit lane 1/3: ...`) are not rewritten; `WORK_UNITS.md` maps old names to new.
- **`scripts/slice.sh` enforces the name** (known feature, an outcome, at most 60 characters) and creates the slice note, so the scheme is checked by a tool, not by memory.
- **All 142 tickets were mapped to a feature and the 18 existing slices renamed**; the tracker thread applies the backfill (a Feature column, the renamed Slice values, a new legend).
- **2026-12-16: `Duplicate`, `Superseded` and `Dropped` tickets are never picked for dev** (Matt's rule, with the tracker's new statuses and pointer column). Written into `WORK_UNITS.md`, `CLAUDE.md` and the process notes; a slice checks its tickets' status before it starts.
- **2026-12-16: the golden refresh starts `ci.yml` as well as `rust.yml` on the commit it pushes.** Its bot push starts no workflows, and only `rust.yml` was dispatched, so the four web required checks were missing on that commit and the PR stayed blocked until someone pushed again (seen on #208). `ci.yml` gained `workflow_dispatch`; a manual run compares the branch with the default branch to decide whether the web jobs run. No new permissions (`actions: write` was already granted for the Rust dispatch).
- **2026-12-16: CI's goldens go to a side branch (`ci-goldens/pr-<N>`) and the thread pushes them (`scripts/goldens.sh request|adopt`).** This replaces the line above. The dispatched runs passed on the refresh commit of #228, yet the merge was refused with all 10 required checks "expected": GitHub had created the commit's own pull request runs in the state "waiting for approval" because the workflow's token pushed it. Alternatives: a token or GitHub App secret for the push (needs a secret; Matt's call), approving the held runs from the workflow (that approval is a human gate, not ours to automate), an empty commit after each refresh (noise, and easy to forget). Why this: a push by the thread starts normal checks, no secret is needed, and the refresh job loses `actions: write`. `adopt` refuses goldens rendered from another commit. `ci.yml` lost the `workflow_dispatch` trigger added for the old way. Reverse: push to the PR branch again once a token exists.

## 2026-12-15: CI refreshes visual goldens

- **A `workflow_dispatch` workflow (`refresh-visual-goldens.yml -f pr=N`), not a PR label trigger.** Why: a dispatch is explicit, needs write access by construction, and takes the PR number as the only input; labels can be set by anyone with triage and would run on every relabel. Reverse: add a `pull_request: labeled` trigger.
- **Same-repo, open PRs only; write token only in the refresh job; one run per PR at a time.** Why: no fork code ever runs with `contents: write`. Reverse: none needed.
- **The refresh dispatches `rust.yml` on the branch after pushing** (added `workflow_dispatch` to `rust.yml`). Why: pushes made with `GITHUB_TOKEN` trigger nothing, so without it the PR would have no checks on the golden commit. It is also what prevents loops. Reverse: use a bot PAT or GitHub App token instead and drop the dispatch.
- **Shared composite action `.github/actions/visual-setup`** for the build/download steps used by the check and the refresh. Why: the two can never render with different tooling. Reverse: inline the steps again.
- **The refresh pushes goldens even if the diff is large; review them in the PR diff.** Why: CI is the source of truth; a human or the reviewer decides whether the change is intended.
- **Known: a refresh rewrites every golden CI renders, so near-identical pictures show as changed binaries.** The dry run (PR 176, since closed) changed 9 files though only one was deliberately wrong; all still pass within tolerance. Why accepted: CI is the source of truth and the pictures are within tolerance. Follow-up if the noise bothers review: commit only goldens whose actual differs beyond tolerance.

## 2026-12-15: slice J, small editor polish

Checked each report item against the current code first. None of the ten items was fully fixed already (U-20 had only a note). The Editor Preferences page now holds the preferred views (U-35), so only the empty Export and Appearance pages went; the report's candidate pages (export folder, snap sizes, UI scale) were not added.

- **Kerb labels say "Element N", not "T2 apex".** Why: corners have no names in the model, only element numbers; the same label text (`KerbPanel.row_text`) feeds the list and the Ctrl+K palette. Reverse: add corner names to the layout and use them there.
- **Default kerbs skip corners turning under 15 degrees** (`MIN_CORNER_DEG`), taken from a new `CornerFeature::turn_deg`. Why: the report's 5 degree artefact corner and chicane slivers. Not done: "Place default kerbs on the selected corners only" (needs a multi-select of corners that does not exist yet); left for a later slice.
- **The automatic start line is draggable without a tick.** The first drag chooses the straight under the pointer and moves the line in one undo step; a drag that ends on a corner is refused with the usual message. Why: the tool already made a real choice, so Matt can move it. Not done: showing the tick on "Start/finish here" before a drag.
- **Wall gap: the default is now always 3 m, Shift keeps the clicked distance.** `add_wall_between` takes `free_gap`. Not done: showing the gap live while placing.
- **Racing line legend is three coloured dots in the card.** Not done: the racing line colour in the Elevation view.
- **Grid card tabs (Grid, Pit boxes), no Presets row.** Why: the preset values (formation, standing start, rolling) need a design from Matt. With a pit lane the Pit boxes tab hides its settings and links to the Pit lane card (`pit_lane_requested`).
- **File dialogs start in the track's folder, then the last folder, then Documents; the dialogs stay Godot's own.** Why: the global dialog look, backdrop and remembered position (slice K) are built around them; an OS-native dialog would skip all of it. Reverse: set `use_native_dialog` in `FileActions._setup_dialog`.
- **Preferences drops the Export and Appearance placeholder pages.** The page list is `PAGES`; add a page when it has settings. The sidebar duplicate tooltip from the report was not reproducible by reading the code and is left alone.
- **Help gets "Getting started": the report's ten-step build order as a dialog** (`HelpDialogs.START_STEPS`). Not done: linking each tool card's hint to it.

- **2026-12-15 Reversing a track with a pit lane (slice I, B-06, T-081):** reversing turns the pit lane round with the track (entry and exit swap, boxes counted from the other end, limiter and camber mirrored); the body's heading range widens to -180..180. Table in [`decisions/reverse-pit.md`](decisions/reverse-pit.md), design in [`designs/reverse-pit.md`](designs/reverse-pit.md).

## 2026-12-16: Drivable areas and verges: overlapping areas always export

- **Choice:** find outline crossings ourselves (a planar straight-line graph, near points
  merged within 0.1 mm) and give the triangulation only edges that do not cross.
  **Alternatives:** keep `add_constraint_and_split` and catch its panic (leaves the
  triangulation half-built); refuse or trim overlapping areas (Matt: the software must
  resolve the track, never ask the user to change it); swap triangulation crates (no
  maintained alternative with constraints). **Why:** the crash is a numerical edge case
  inside `spade` 2.15.1 (latest) when several constraints cross near one point; with no
  crossings left there is nothing for it to split.
- **Choice:** an edge `spade` still reports as crossing after that (rounding at a
  near-miss) is skipped, not forced. **Why:** a missing constraint can only change which
  surface one sliver triangle takes; forcing it can panic.
## Licence: proprietary (T-008)

- **2026-12-15 The project is proprietary, not open source.** Workspace `license = "MIT"` became `license-file = "LICENSE"` (all rights reserved, no grant); added `THIRD_PARTY_NOTICES.md`, shipped with `LICENSE` in release bundles under `LICENSES/`. Alternatives: keep MIT; source-available licence. Why: Matt's call. Dependency check: no GPL or AGPL; `godot-rust` is MPL-2.0 (file-level, fine unmodified); `r-efi` offers MIT, used as MIT. The GitHub repo is still public (Matt's call whether to make it private); `package.json` was already `private: true`. macOS signing is out of scope (Windows and Linux only).

## 2026-12-16: Pit lane: meets the road with no step

- **Choice:** fit each pit lane sample to the ground on all 25 profile columns (a
  banking between its edges plus the ground's own shape), not to its centre's height.
  **Alternatives:** keep the centre height and raise the lane above the road (moves the
  step to the road's edge); relax the ground-gaps check where an edge is buried under
  another surface (hides real steps). **Why:** at a merge the lane lies on the road's
  crown and edge; only matching the road's shape leaves no step either way.
- **Choice:** the lane's own profile (crown or camber) grows with its clearance from the
  main road, none where it touches it, all of it 3 m clear (`PROFILE_CLEARANCE_M`).
  **Alternatives:** grow it with distance along the lane from the last on-road sample
  (tried: a cambered lane still stood above the road's edge while running close beside
  it); keep the full profile everywhere (a crowned lane stood 7 cm above the road edge).
  **Why:** the land between the two edges then never climbs more than the profile over
  3 m. A lane body built right against the road therefore stays flat; widen the pit gap
  to get its crown.
- **Choice:** `pit::PitGround` is a trait (height and distance off the road); any
  `Fn(f64, f64) -> f64` is ground with no road. **Why:** keeps tests and other callers
  on plain height functions while the editor passes its main road.

## 2026-12-16: Terrain: grade evenly between nearby roads (T-164)

- **Choice:** a gap fill inside the shared blend (`terrain::fill`, used by the 3D
  preview and the export's land). For each of 8 compass directions it keeps the distance
  to the nearest seam that way which faces the point squarely; the narrowest sum of a
  direction and its opposite is the gap the point sits in. In a gap up to the fill width
  the ground is graded straight from one seam's height to the other's (seams weighted by
  length over distance squared, which is a straight line between parallel edges), fading
  back to the ordinary blend over the next half of the width. **Alternatives:** a vector
  "enclosure" sum of seam directions (tried: inside Laguna's hairpins it read only about
  0.5, too close to a single road's 0.36 to tell apart); a screened-Poisson membrane
  solve (the most natural shape, but a grid solve per rebuild and a different build for
  the export's scattered land); just widening the shoulder (plateaus beside every road).
  **Why:** each seam's own pull fades back to the natural ground, so between two raised
  roads both had faded half-way across: up to 9 m troughs on Laguna Seca. Beside a
  single road nothing lies on the other side, so nothing changes there.
- **Choice:** seams seen end-on (far along a straight road, which also lies "east and
  west" of a point beside it) mark no direction. **Why:** otherwise a straight road made
  a gap with itself.
- **Choice:** default fill width 50 m (`DEFAULT_GAP_FILL_M`), fade over the next 25 m.
  **Alternatives:** 60 m with a 15 m fade (tried: where a sharp corner's sides open out
  the fill ended in a 0.9-grade drop). **Why:** gaps up to about 60 m (all of Laguna's
  hairpins and esses) grade almost fully, and the fade is no steeper than an embankment.
  Existing tracks get it with no edits.
- **Choice:** the preview's conform step now works node by node over a per-block segment
  index (`terrain/conform/index.rs`) instead of segment by segment over a per-node array.
  **Why:** the gap fill grew each node's state, and the old array became memory-bound.
  Cost on Laguna Seca (release, this container): preview conform about 0.2 s before,
  about 0.3 s now; export 1.5 s before, 1.8 s now. The node-by-node loop can now be
  split across threads if the edit-performance work wants it.
- **Choice:** the falloff is a per-track setting saved as `landBlend` (`widthM`,
  `maxSlope`, `gapFillM`), written only when it differs from the defaults, edited in the
  Land terrain card's new Falloff section (Falloff width 5 to 100 m, Steepest bank 10 to
  150%, Widest graded gap 0 to 150 m; 0 turns the gap fill off). One undo step per drag.
  **Alternatives:** an app preference (but the land is part of the track and must export
  the same on any machine); per-area or per-stretch settings (more control, much more UI;
  can come later if a track needs it); exposing the shoulder too (rarely wanted).
  **Why:** Matt asked for the falloff to be adjustable; three numbers cover how wide,
  how steep and how far across gaps, and the defaults improve existing tracks unedited.
- **Choice:** the steepest bank shows as a percentage in the card and is stored as rise
  over run. **Why:** grades elsewhere in the app (Elevation card) read as percentages.
- **Choice (T-178):** the Land terrain tool now works in the 3D preview: while it is
  editing, every click there belongs to the terrain points (pins pick a point, Add point
  then a click adds one, both through the Land terrain card so they are undoable and
  deletable), and clicks never drop the old T-054 ground handle, whose sculpting was
  neither saved nor undoable. Points over the road stay allowed: their pins rise above
  the road, so they can be picked and deleted in the preview, and the map already picks
  them. **Alternatives:** refusing points whose centre is on the road (a hill whose radius
  spans the road is a fair thing to want, and the road always keeps its own height);
  retiring the old handle outright (it is still the only way to try sculpting live, so it
  is a follow-up). **Why:** Matt's lost undo and unreachable point both came from the
  preview, where the tool did nothing and the old handle answered the clicks instead.
- **Choice (review):** in the preview the gap fill sees the road as chords of up to 8 m
  (`terrain/conform/road.rs`), while each segment's own blend and the road a node lies
  on still use every 2 m sample; the segment index packs its block lists into one array.
  **Alternatives:** every sample for the fill too (a 27 km test serpentine with legs
  60 m apart took 1.5 s to refit against 0.11 s before the fill); a coarser grid for the
  fill (its sharp easing beside each road is not smooth enough to interpolate).
  **Why:** the fill reaches 75 m, so it tested several times the segments the blend
  does. With chords that track takes 0.48 s; Laguna Seca's worst trough is 0.3 m for
  road edges 40 to 50 m apart and 0.7 m for 50 to 60 m (0.2 m and 0.8 m with every sample).
- **Known difference (review):** the export's land grades between every seam it has
  (both road edges, pit lanes, drivable area boundaries); the preview's conform sees only
  the main road's centre line. So a gap between the main road and a pit lane or an area
  is graded in the export but falls towards the natural ground in the preview. The
  preview has drawn pit lanes and areas over its ground this way since before the fill;
  feeding them to the conform step is a follow-up.
## 2026-12-16: Kerbs: outside the track edge (T-160)

Matt's request: kerbs start at the track edge and extend off the track, not onto the road. This reverses the first choice in [`decisions/kerbs.md`](decisions/kerbs.md).

- **Choice:** a kerb runs from the road edge outward by its width; the road keeps its full width; the grass, the land and every drivable area start at the kerb's outer edge. **Alternatives:** keep kerbs on the road and paint track limits inside them (not what Matt asked); let areas overlap kerbs (two collision surfaces at almost the same height, which AC picks between unpredictably). **Why:** a kerb is then off the track, as on real circuits, and nothing lies on top of anything else.
- **Areas are measured from the kerb's outer edge**, so a 6 m verge is 6 m past the kerb, and an area beside a kerb moves out by the kerb's width. The boundary is laid out from the bare road edge, then each sample moves outward square to the track by the kerb width at its own place (`ground/past_kerbs.rs`). **Alternatives:** keep offsets from the road edge (a point closer than the kerb's width would lie on the kerb); offset only the knots (where a kerb tapers between two knots the boundary crossed the seam, which the kerb circuit fixture showed). **Why:** the area keeps exactly the shape it has beside a bare road.
- **Seams meet exactly at kerb ends.** A kerb's outer edge bends where its width tapers; the export adds a road frame at every bend and thins the road measuring out to the kerb edge, and area seams add a vertex at every bend. **Alternatives:** a smooth (S-curve) taper (still needs vertices closer than 0.5 m to meet within the validator's 5 cm); leave it (ground-gaps found 4 gaps of up to 11 cm). **Why:** the kerb mesh, the area seam and the land then share the bend points, so `ground-gaps` passes on every CI fixture and on Laguna Seca.
- **A kerb's height tapers with its width at the ends.** **Alternative:** full height to the tip (a 15 cm ramp kerb ended in a near-vertical wall a few centimetres wide, which also showed as a 6 cm step against the ground beside it). **Why:** the ends keep the kerb's own slopes; this also looks and drives more like a real kerb end.
- **`MAX_ROAD_SHARE` (40% of the half width) is removed**: off the road, a kerb keeps the width it is given (0.3 to 3 m). **Why:** the limit only existed to keep a lane on the road.
- **Saved tracks change nothing on disk**: kerbs are still side, stations, width, height and profile, so every saved track gets the new placement when opened. An area that built before still builds (every CI fixture and Laguna Seca export and validate).
- **Not done:** wall placement still measures its gap from the road edge, so a wall nearer than a kerb's width stands on it; the 3D preview's ground keeps a 2 m level shoulder from the road edge, so a kerb wider than that can be partly covered in the preview only.
## 2026-12-16: Editor: quick edits on large tracks

- **Choice:** the 3D preview does nothing while hidden; its editing and selection
  setters only mark it out of date, and it redraws when next shown (T-161).
  **Alternatives:** stop `main.gd` passing the state while the map shows (the preview
  would then open with stale knobs unless every caller remembered to resend it); a
  timer that redraws the hidden preview later (work nobody sees). **Why:** the preview
  already rebuilds in full when shown after an edit, so the state costs nothing to
  carry. Measured on Laguna Seca: 430 ms to 28 ms per edit or click on the map.
- **Choice:** a selection or editing-state change redraws the area knobs only, not the
  ground under the areas. **Why:** the ground depends on the track alone; solving it is
  200 ms on Laguna. Reverse: call `_sync_areas()` from the setters again.
- **Choice:** a timed CI step on the map edit (`scripts/time-edit.sh`): over 50 ms
  warns, over 150 ms fails, on the 5 km fixture filled with default kerbs and areas
  (22 ms on the dev machine; 45 ms before the fix). **Alternatives:** commit the Laguna
  save as the fixture (it carries a background photo we should not publish); fail at
  the budget (a shared runner's noise would fail good PRs). **Why:** the limit catches
  a gross regression such as a mesh solve on the edit path; the warning shows drift.
  Reverse: `EDIT_BUDGET_MS`, `EDIT_FAIL_MS`, or drop the step from `rust.yml`.
- **Choice:** the 3D preview's area ground is cached by comparing its input (the areas'
  outlines) with last time's, in a one-entry `Memo` (T-162). **Alternatives:** a
  "dirty" flag set by each edit that touches areas (every new edit, undo and file open
  has to remember to set it; a missed one shows stale ground); a revision counter on
  the document (any edit, such as a kerb, would throw the ground away). **Why:**
  working the outlines out and comparing them is 6 ms against 185 ms for the solve,
  and it cannot go stale. Cost: one extra copy of the outlines and meshes in memory
  (about 1 MB on Laguna). Reverse: call `solve_ground` directly in `runoff_meshes`.
- **Choice:** the preview skips re-uploading the area meshes by a stamp from the core
  (`runoff_ground_stamp`), and redraws only the ground tiles the core lists as changed.
  **Why:** building 30 tile meshes and 11,600 area vertices per edit was the next
  cost after the solve. Reverse: `area_layer.show_ground` and `preview_view._sync_tiles`.
- **Choice:** `TerrainSession::set_road` returns early for the road it already holds.
  This is safe because every change to the natural ground (land points, the brush)
  refits the shown ground at once, so the shown ground always matches the road it has.
- **Choice:** the report lives in `claude_log/perf/edit-performance.md`, with numbers
  from the cloud dev machine. Matt's machines will differ; the ratios should hold.


## 2026-12-16: Road mesh and materials: multilayer texture foundation (T-165)

- **Choice:** our own BC1/BC3 block encoder (principal-axis range fit) instead of the
  proposal's `texpresso`. **Alternatives:** `texpresso` `RangeFit` (wrote one colour per
  block: a broken fast path), `texpresso` `ClusterFit` (about 170 ms per 512 px texture,
  ten times the live re-export budget), `intel_tex_2` (prebuilt native binaries, ruled
  out). **Why:** about 11 ms per 512 px texture, under 2/255 mean error, no dependency.
  Reverse: swap `encode_level` in `texture/dds/format.rs` for a crate.
- **Choice:** BC1 drops alpha (never the punch-through mode); BC3 alpha uses the block's
  own min and max with the 8-value table. **Why:** BC1 is for colour-only textures, and a
  mask or macro that needs alpha goes in BC3.
- **Choice:** our multilayer shader now follows AC's real maths, taken from the Custom
  Shaders Patch recreations of Kunos' shaders (`acc-shaders/recreated`): detail layers
  tile in world X and Z (`multR` is repeats per metre), mask weights are not normalised,
  the colour's alpha scales the highlight, and `ksMultilayer_fresnel*` replaces
  `ksSpecular` with its fresnel term. The lit family's detail map is weighted by
  `1 - diffuse alpha`, as AC's `MultiMap` shaders do. **Alternatives:** keep the T-057
  guesses (UV tiling, normalised mask). **Why:** Mugello measured 20 m per U and 92 m per
  V on its road with `multR` 2, which only makes sense in world space; Formula Libre
  adopts these shaders, so they must match AC. Reverse: none sensible.
- **Choice:** detail normal maps are mapped (`txDetailNM` with `detailNMMult` for
  multilayer, `txNormalDetail` with `detailNormalBlend` for `NMDetail`) with a
  `use_detail_normal_map` switch, and `use_fresnel_specular` marks `_fresnel` shaders.
  **Why:** the gap the texture research found; the switches keep unbound samplers from
  changing the look. In Godot the detail normal is blended over `txNormal` in tangent
  space (a plain mix, as AC's non-reoriented path does).
- **Choice:** the export's road, pit lane and grass use `ksMultilayer_fresnel_nm`, and
  runoff, gravel and sand use `ksPerPixelMultiMap_NMDetail`, with Mugello's sampler names
  and slots (`txDetailNM` in slot 21). Kerbs stay `ksPerPixel`. **Alternatives:**
  `ksMultilayer_fresnel_nm4` (per-layer normal maps; seems to be Custom Shaders Patch
  only), a multilayer for the areas too. **Why:** stock shaders only, so the export works
  in plain AC and in Formula Libre; the areas need one detail, not four layers.
- **Choice:** the mesh UV places the macro image in fixed squares: road and pit lane in a
  1,024 m atlas (the lap, then the pit lane on the next whole piece, one column per
  piece, pieces and columns on whole 4 m tiles), grass under a 4,096 m square centred on
  the road. Ribbon meshes split where the piece changes. **Alternatives:** UV 0..1 over
  each track's own extent (as Mugello's terrain does), per-track sizes. **Why:** fixed
  sizes make `detailNMMult` a constant (256 road, 1,024 grass), so the preview's per-part
  materials stay static; one column per piece gives every metre of road its own pixels
  for slice 2's wear. A road longer than about 40 km reuses the first columns.
- **Choice:** slice 1's layers are neutral: white macros, masks that pick layer R only,
  area diffuse alpha 128 (half grain), fresnel 0.1 rising to 0.25 on the road and none on
  grass. **Why:** the export looks as it did before while the plumbing lands; slice 2
  paints the macros and masks.
- **Choice:** BC3 where alpha means something (area diffuses, road macro, masks), BC1 for
  colour and normal maps, the kerb left uncompressed; plain fills are one 4 px block.
  **Why:** BC1 is half the size of BC3; the kerb's hard stripe edges are what BC1 does
  worst, and it is small.
- **Choice:** a new `materials` validator check: non-finite tiling values are errors; a
  sampler a layered shader reads that is unbound, or names a texture the model lacks, is
  a warning. **Why:** AC draws such a slot black or white with nothing in its log.
- **Choice:** #228 (the multilayer export) merged before its AC check (T-166: detail
  tiling, detail normal Y direction, fresnel look, nothing black or transparent), which
  is verified later in Matt's supervised AC window. **Alternatives:** hold the merge
  until the AC check. **Why:** the coordinator's call, so slice 2 can start; CI and
  stb-validate pass, and #228 is the revert target if T-166 fails.
- **Choice:** the export makes all sixteen procedural textures at once, one thread each,
  into the texture cache before building the scene (`export::prepare_textures`). **Why:** the
  multilayer recipe more than doubled the textures, and made one after another they cost
  about 0.3 s of the 5 km export's time budget (T-029). Measured here: main 1.62 s, this
  branch 1.73 s on a loaded container where main also misses the 1.5 s limit; CI decides.

## 3D preview: driver's-eye camera along the line (2026-12-16)

- **Choice:** the camera rides the racing line at 0.95 m above the road surface, tilted to the
  road's normal (banking and camber lean the view), looking along the line over a 6 m span.
  **Alternatives:** level horizon (hides camber, which was asked for); a car-sized rig with
  suspension (out of scope, no vehicle simulation). **Why:** simplest thing that shows the
  road as a driver sees it. Reverse: `DRIVER_EYE_HEIGHT_M`, `HEADING_SPAN_M`.
- **Choice:** entry is a "Drive the line" button in the preview's option row; keys are
  Space, arrows, `[` `]`, C, Home, Esc; mouse drag looks around and the wheel sets speed
  while driving. **Alternatives:** a menu item or palette command only. **Why:** visible
  without learning keys; the palette can add the same call later.
- **Choice:** the speed box counts in whole km/h (or mph), moved 10 at a time by the keys.
  **Why:** a typed speed is kept as typed. Reverse: `SPEED_BOX_STEP`, `SPEED_STEP_KMH`.
- **Choice:** zoom toward the cursor intersects the cursor ray with the plane through the
  orbit target. **Alternatives:** raycast against the road and ground meshes (slower, and
  misses over sky). **Why:** stable, no mesh query; the point under the cursor stays put on
  flat ground and is close on hills. Reverse: `OrbitCamera.plane_hit`.

## 2026-12-16: Pit lane: placement and merges (T-154, T-155)

- **Choice:** "Add pit lane" sizes the lane to the *straight run* round the chosen element:
  the neighbouring straights and corners turning under 15° (`pit::MAX_KINK_DEG`, the same line
  under which default kerbs skip a corner), wrapping round the lap start on a closed circuit.
  **Alternatives:** the chosen element alone (the old default, 69 m on Laguna); a fixed length.
  **Why:** real front straights are several elements with kinks (Laguna's is five). Reverse:
  `PitLaneSpec::fitted`, `straight_run`.
- **Choice:** the body copies the straight's kinks (`pit::mirrored`): each straight piece is a
  straight, each bend a corner of the road's radius less or plus the lane's offset; a corner
  that cannot have that radius sits between straights that keep the same tangents.
  **Alternatives:** one straight body (drifts 10 m or more off the road past two kinks); a
  polyline body (not an element chain the user can edit). **Why:** the lane stays parallel to
  within centimetres on gentle kinks and stays editable element by element.
- **Choice:** the body is as long as the boxes need (first-box distance at both ends plus the
  spacing between, 150 m by default), centred on the chosen element, and the merges sit a taper
  plus a blend beyond it. Blends aim for a 60 m tightest radius (`pit::BLEND_RADIUS_M`) and
  tighten to 1.5 times the warning radius before the body gives up length; a straight too short
  for a 30 m body keeps the old element-only default. **Alternatives:** fill the whole straight
  (a 530 m lane on Laguna). **Why:** every box fits with no warnings where the straight allows.
- **Choice:** a dragged merge keeps its side until the pointer is past the road's far edge
  (`session::pit::merge_side`). **Alternatives:** take the side the pointer is on (the old way,
  which flipped the Laguna exit across the track when it was slid along the centre); never
  change side by dragging. **Why:** sliding along the road is the common drag; crossing stays
  possible on purpose, and from the inspector's side setting.
- **Choice:** the merge and body drag window wraps round a closed circuit's start line
  (`Layout::position_near`). **Why:** an entry at the lap start could not be dragged back onto
  the last element, where real pit entries usually are.
- **Choice:** changing the lane's "Side of the track" (`/anchor/at/side`) takes the merges on
  the body's old side and boxes facing away from the track with it (`PitLaneSpec::with_body_side`);
  a merge set to cross stays. **Alternatives:** move the body only (the old way, which left the
  lane crossing the road). **Why:** the software resolves the lane instead of the user fixing
  three settings.
- **Choice:** the merge inspector opens with "Joins element N, M m along it". **Why:** the
  review asked for the merge's place in metres; element and metres are what the user can find
  on the map and in the Track card.
## Track layout: safe width and loop edits

- **2026-12-16:** All widths keeps corner radii in metres (re-derives tightness) and pins unset straight lengths. **Alternatives:** warn and offer to keep radii (rejected: the scaling was never wanted); leave straights unpinned (rejected: default length follows width, so the lap still grew). **Why:** a width change must not undo the layout (T-146). Reverse: use `set_width` in `Document::set_all_widths`.
- **2026-12-16:** T-148 is met by pointing a broken loop's message at Auto-close, since Close loop already falls back to it (T-101). **Alternative:** a new dialog (rejected: more UI for the same action).
## 3D preview: sky, sun and overcast light

- **2026-12-16:** The sun's place uses NOAA's solar calculator method (public domain, after Meeus), geometric elevation without refraction, in `stb-core::sky`. Checked against the `astral` package to 0.1 degrees. **Alternatives:** a crate (adds a dependency for 100 lines of maths); with refraction (half a degree at the horizon, invisible here). **Why:** small, exact enough, engine-free and tested.
- **2026-12-16:** The time zone is a saved UTC offset the user sets, suggested from the longitude (`suggested_utc_offset`), not a time zone database. **Alternatives:** bundle tz data (size, and summer time rules change). **Why:** one number the user can see and correct; Laguna in December is UTC-8.
- **2026-12-16:** With no place set, the sun uses 45 N on the Greenwich meridian and the export writes no `geotags`; `lighting.ini` is always written. **Why:** a believable mid-latitude sun by default, and no made-up coordinates in AC's or Content Manager's track list.
- **2026-12-16:** `geotags` are written as `"36.5840 N"`, `"121.7530 W"`, after `tags` as in Mugello. **Why:** Content Manager's parser reads numbers plus a hemisphere letter; plain ASCII avoids degree-sign encoding issues. (Mugello's own geotags are the placeholder `["lat", "lon"]`.)
- **2026-12-16:** `SUN_PITCH_ANGLE` is the sun's noon zenith angle for the latitude and date; `SUN_HEADING_ANGLE` is `-north_deg` from an assumed 0 for a north-up track (`AC_HEADING_AT_PLAN_NORTH_DEG`), whole degrees. **Alternatives:** heading from the chosen time of day (AC picks the time per session, so the file cannot). **Why:** the community docs say pitch 0 is overhead and 90 the horizon, and the heading turns the path to set north; the zero reference is not documented, so it is one constant to correct after the AC check on Matt's PC.
- **2026-12-16:** Plan north is true north unless the saved `northDeg` (clockwise) says otherwise. **Why:** maps and traced photos are north up; a rotated venue can still be set right.
- **2026-12-16:** Weather presets (Clear, Scattered cloud, Overcast) only set cloud cover and haze; the light is worked out from cover and haze (`light_rig`), with overcast blending in from 55% to 95% cover. **Alternatives:** a fixed light per preset (sliders would then do nothing between presets). **Why:** overcast is its own model (direct sun and shadows fade to 8%, the grey sky lights everything evenly, haze thickens, contrast and saturation drop) yet the cover slider moves smoothly into it.
- **2026-12-16:** `EditError` moved to `editor/edit_error.rs` (re-exported from `document`) to keep `document.rs` under 250 code lines after adding the sky field.
- **2026-12-16:** Preview lighting is applied from the core's `LightRig` by `ui/preview3d/sky_rig.gd` (sun, sky shader uniforms, sky ambient, exponential fog, filmic tone mapper with exposure, contrast and saturation). **Alternatives:** constants in GDScript or shaders (Formula Libre would have to copy them). **Why:** one source of truth; Formula Libre can read the same numbers.
- **2026-12-16:** Clouds are five octaves of value noise projected on a dome in `track_sky.gdshader`, drifting slowly, lit by the sun's side. **Alternatives:** cloud textures (app size, tiling); volumetric clouds (cost). **Why:** no assets, works at any time of day, coverage is one number.
- **2026-12-16:** Overcast highlight softening uses a global shader parameter `sky_overcast` (declared in `project.godot`), set by the rig. **Alternatives:** a uniform on every track material (every material would need updating per edit). **Why:** one write, all track shaders follow.
- **2026-12-16:** Haze is calibrated to track scale: visibility from 120 km (clear) to 8 km (haziest), overcast adds 20% of the range. **Why:** the first values (60 km to 2.5 km) washed the whole terrain white under overcast.
- **2026-12-16:** The Sky card lives in the 3D preview (a "Sky" toggle in the options row) and edits the track's settings directly, one undo step per drag. **Alternatives:** a tool card in the editor's left column (more places to find it); preferences (the settings belong to the track). **Why:** the controls sit next to what they change.
- **2026-12-16:** This thread may push only its own branch, so the stack is one PR with several commits (as T-060 did).
## Export: corner names and an editable export

- **2026-12-16:** Corner names live in a map from element id to name (`Document::corner_names`, saved as `cornerNames`), not as a field on the element. **Alternatives:** a `name` on the element spec (rejected: that struct is shared with the web app's file format, and every spec literal would change). **Why:** the name follows the element through reversal and moves with no extra code, the first half keeps it on a split, and removing the element drops it.
- **2026-12-16:** Names are cleaned to at most 40 characters with control characters turned to spaces (`clean_corner_name`). **Why:** a line break would split an ini line, and AC's timing screen has little room.
- **2026-12-16:** `data/sections.ini` is written only when at least one element is named, each named element as one section from its start to its end, shares of the lap from the exported start line. A section that runs over the start line is cut in two (`IN=0.95 OUT=1`, then `IN=0 OUT=0.04`), as Mugello's file does. **Alternatives:** write a section for every corner with a default name (rejected: "Corner 4" adds nothing and hides which ones the user named).

## Start, grid and pit boxes: grid over kinks, stable start

- **2026-12-16:** The start/finish straight is a *run* of straights and gentle kinks (`editor::runs`): a corner turning at most 10 degrees (`KINK_MAX_DEG`) joins the straights either side, and a run's kinks turn at most 20 degrees together (`scene::GRID_MAX_BEND_DEG`); a stretch that turns more is split at its sharpest kink. On a closed circuit a run may wrap past the lap origin; a loop made only of straights and kinks is opened just after its sharpest kink. **Alternatives:** judge straightness by heading along the centreline (the automatic placement's way; it can't tell a kink from the start of a corner and isn't tied to elements the user picks); no cap (a chain of kinks could bend the grid round a corner). **Why:** Laguna's front straight is three straights with 8 and 10 degree kinks, and only 7 of 24 slots fitted on one of them (T-156, L-12). Reverse: `KINK_MAX_DEG = 0`.
- **2026-12-16:** The export's straightness check under the grid allows the same 20 degrees of *total turning* (every turn counted either way, so a +15/-15 chicane is 30 degrees), plus the old 0.6 degree tolerance for sampling (`scene::validate::total_turning`). The grid, pits and hotlap start are placed along the road, so a gentle bend still holds them. The check does not know elements, so the 10 degree limit per kink is the editor's rule only. **Alternatives:** the old stray-from-the-start-heading measure (review of #233: it let a chicane through that runs refuse); a radius limit (kinks can be short and sharp, so it would refuse them). Reverse: `scene/validate.rs`.
- **2026-12-16:** The saved `startLineM` keeps counting from the first of the *plain* straights round the chosen one, as before T-156, and is converted to and from the run. **Alternatives:** count from the run's start (moved Laguna's saved line 254 m back, since its run now wraps onto the straight before the origin); a new save field counted from the chosen element (needs a migration). **Why:** older saves keep their line exactly where it was, with no format change.
- **2026-12-16:** Placing the start on a kink picks its run's first straight; a kink can't be chosen itself, as only straights can be the start/finish element.
- **2026-12-16:** With a pit lane, the start straight only has to hold one pit box beside the road (`Editor::start_wanted`), as the export's own check already counted it; the lane holds the real boxes. **Why:** the 12 unused beside-road boxes were cutting Laguna's grid to 7 even across the kinks. **Alternative:** keep counting them (the grid would shrink for boxes that are never exported).
- **2026-12-16:** The automatic start/finish goes on the circuit's longest run (ties: the one whose kinks turn least, then the first), with the line where the most slots fit (`editor::start_auto`). It no longer depends on how many slots are wanted, so a grid size change keeps it on the same straight (T-157, L-13). Only when every run is too short for one slot and one box does it fall back to the straightest stretch by heading, as before. **Alternatives:** freeze the automatic start into a chosen straight on the first edit (changes saves on any edit, and a frozen line then holds back a bigger grid); remember the last automatic straight in memory (state that undo and reopening would lose). **Why:** the old placement searched for the straightest stretch for the current grid size, so a bigger grid moved it to another straight. Reverse: drop the `auto_start_fit` branches in `start.rs` and `start_marks.rs`.
- **2026-12-16:** Sector lines still where "Add automatic sectors" put them (a third and two thirds of the lap from the timing line, within 0.5 m) move with the timing line through any edit that leaves the lines themselves alone, in the same undo step (`editor::sector_follow`). Once a line is moved by hand, both stay where they are. **Alternatives:** an "automatic" flag saved on each line (a save-format change for something the places already show); move every line by the start's shift (would move lines the user placed on purpose). **Why:** placing the start left S1 81 m past it on Laguna (L-13).
- **2026-12-16:** The Timing card's buttons moved because the sector list's rows ("Sector line 2 · 2420 m from the start/finish") were wider than the card: adding or removing them changed the card's width, every label above re-wrapped, and the buttons below them moved by a line (T-158, L-14, U-21). Rows now clip to the card's width with an ellipsis and show the full text as a tooltip. Every floating card also keeps its scroll bar's room when the bar is hidden (`SCROLL_MODE_RESERVE`), so content growing past the window can't narrow the text either, and status labels reserve the theme's line spacing (a second line had added 3 px). Checked in the real app on the Laguna save: no Timing button moves after any of its actions. **Alternatives:** fix only the row width (the scroll bar would still re-wrap a card that grows past the window); a fixed-width card that cuts any wide control (hides controls instead of fixing them). The card goldens may shift by the scroll bar's width; they are refreshed from CI.
- **2026-12-16:** The automatic start/finish text now reads "Automatic: on the longest straight of the lap", matching the new placement.
## 2026-12-16 Drivable areas and verges: list by corner and verge simplify (T-151, T-130)
- **Done when:** the Drivable areas list groups Laguna Seca's 63 areas under a heading per corner (or by layer), a map click and a list click select the same area, and Simplify drops a verge band's unneeded points without moving its edge.
- **Choice (list):** group by corner with a heading row per corner, ordered along the lap, with "By layer" kept as the other order (Up and Down move the stack, so that order stays one click away). The corner is the layout corner nearest the area's middle, computed on the fly, so nothing is saved and old tracks group on open. The map selecting a row already worked while a tool is open, so the list only gained scrolling the selected row into view.
- **Alternatives:** rename areas after their corner (changes saved names, and breaks when corners change); a filter by surface (not asked, easy later); a tree control (heavier, harder to test).
- **Choice (simplify):** greedy, one point at a time, accepting a drop only when the rebuilt boundary stays within 0.1 m of the original in plan and the area still builds. Points with a height offset (and neighbours) are never dropped, so heights are unchanged. A band along a straight shrinks to the few points its 45 degree ends need; a band round a corner keeps what shapes it.
- **Alternatives:** Douglas-Peucker on offsets only (ignores the corner's curve, so a band could cut a corner); a fixed wider spacing (same problem); making the button band-only (any area works the same way, so it is on every area).


## 2026-12-16 Editor: quick area and road edits on large tracks (T-162, T-163, T-183)
- **Done when:** on the Laguna Seca save with the 3D preview showing, moving a drivable area point shows in under 100 ms (was 283 ms) and changing a straight's length in under 150 ms (was 650 ms), with the terrain fit off the main thread, measured by `scripts/time-edit.sh`.
- **Choice (area ground):** solve the ground one cluster of touching areas at a time (plan boxes grown by the planar graph's merge distance, union-find), side by side on scoped threads, and keep each cluster's ground in the editor by its outlines (`MemoSet`). This is the same ground as one solve, because constraint edges bound each cluster's triangulation and the membrane system has no edge between clusters (tested against the joint solve: the same triangles, heights equal to the solver's tolerance). One behaviour change: a cluster that cannot be solved is left out of the 3D preview while the other clusters still draw; before, one failure hid all the area ground. **Alternatives:** a staggered interior grid like the land's (measured: the triangulation itself was only about 6 ms; the time went to the point-in-ring classification, now box-filtered); incremental re-triangulation of one area (complex, and overlaps tie areas together anyway); a looser solver tolerance (changes heights).
- **Choice (terrain fit, T-183):** split the conform step into row bands on scoped threads, and with the 3D preview run it on a newest-only worker (`ConformQueue` over `LatestWorker`), keeping the old ground until the fit arrives and polling in `_process`. Fits carry a generation number so a stale one is dropped. The first ground on a grid and the old height handle's drag still fit at once (a drag over a pending fit redraws every tile that changed). A fit that panics is logged, leaves the ground marked stale, and the next edit fits again; no automatic retry, since the same input would most likely panic again. **Alternatives:** threads only (road edit still about 240 ms); a cancel flag inside the conform (the newest-only worker already skips superseded jobs, and a running one finishes in about 0.1 s).
- **Choice (per-document caches):** the area outlines and the preview's pit lane are kept in `Memo`s keyed by the whole `Document` (one copy, compared on each read). **Alternatives:** a revision counter on the editor (every mutation path would have to bump it; a forgotten one shows stale data); per-kind revisions (the same risk, more places).
- **Choice (map and cards):** the Kerbs card reuses its list buttons, and the map draws all kerb blocks as one triangle array built in map metres when the kerbs change, under the camera's transform. **Not done:** one refresh per frame for drags. Godot already merges mouse motion to one event per frame by default, so it would save little, and a deferred refresh would change every caller's expectation that `on_edited()` leaves the cards current.
## Track layout: trace a circuit from the photo

- **2026-12-16:** A corner radius past the slider's fast end is saved as a tightness below 0
  (the medium-to-fast line extended), capped at 2,000 m. **Alternatives:** a new optional
  `radiusM` save field that overrides tightness (two ways to say one thing, and 24 struct
  literals to touch); widening the slider's fast end (changes every existing corner).
  **Why:** one representation, old saves unchanged, and width edits already keep radii in
  metres through `tightness_for_radius` (T-147). Reverse: clamp in `tightness_for_radius`.
- **2026-12-16:** The trace fitter cuts the heading-against-distance curve with an exact
  least-squares segmentation (a cost per run), then fits lengths and radii by one linear
  least-squares solve with every piece's turn held. **Alternatives:** Douglas-Peucker on
  the heading (tried: clicks a metre off the centre doubled the element count and left
  errors of 6 to 15 m); a full non-linear fit of turns too (slower, and the linear solve
  already brings Laguna within 6 m). **Why:** robust to click noise, under a second on a
  full lap, and every element is an ordinary editable straight or corner (T-147).
- **2026-12-16:** Review fixes for the trace fitter. Clicks longer than the longest layout
  (a wrong photo scale) and fits past the element limit are refused before the costly
  steps; the solve holds each radius between the tightest corner its width allows and
  2,000 m, re-solving so the others make up; a closed trace along one line is refused and
  `closed` is only kept when the lap shuts. Dense clicks (median spacing 8 m or less) are
  averaged in runs under 12 m before the spline. **Alternatives:** scale the run cost to
  a measured heading noise (tried: it cut elements but left 24 to 39 m errors on 3 m
  clicks, because the noisy turns themselves were wrong); always average (hurt careful
  10 m clicks, 1.5 m to 5 m error). **Why:** Laguna stays within 6.5 m at any click
  spacing from 2 to 40 m, and a 44 km, 2,000-click trace fits in under a second.
- **2026-12-16:** A closed trace starts on its longest straight, not at the first click.
  **Alternative:** start where the user started clicking. **Why:** the start line and grid
  want a straight, and the photo placement does not change either way.
- **2026-12-16:** A trace replaces the whole layout (one undo step) and drops what was
  placed on the old elements. **Alternatives:** re-anchor kerbs, walls and areas to the
  nearest new element (guesswork that would quietly misplace them); refuse to trace over
  a track that has them (blocks the main use, re-tracing a rough first try). **Why:**
  tracing is how a circuit starts, and undo brings everything back.
- **2026-12-16:** The export folder holds the save as `<id>.stbtrack` at its root, written by the app's export job only. **Alternatives:** a `stb/` subfolder (rejected: harder to find in the Open dialog); embedding in `build_export` (rejected: the save needs a timestamp, and the CLI's output should stay deterministic). **Why:** AC ignores unknown files, and File > Open reopens it with no new UI.
- **2026-12-16:** Neighbouring named elements of one name that meet end to start become one section, so a hairpin built from two corners shows once.
## Terrain: overpass fix

- **2026-12-16:** Where the road passes at least 3 m (`OVERPASS_CLEARANCE_M`) over another stretch of itself, that stretch is a bridge deck and shapes no ground: the land and the preview's ground run on under it, shaped by the lower road, and stay 3 m below it. The deck stands clear from the lower road's edge out to a 2 m shoulder plus the fall from the deck at a 0.6 grade (spill-through abutments), and the road either side is ordinary road on its embankment again (T-129). **Alternatives:** keep the lower-road-wins rule with the deck still pulling nearby ground (the old behaviour, which the ticket is about); end the deck at the lower road's shoulder (the embankment then fell straight onto the lower road). **Why:** the ground must follow the lower road and the deck must stand clear, with nothing for the user to edit. Reverse: `terrain/overpass.rs` (return no decks).
- **2026-12-16:** The export's land meets a deck's open edges in one sharp drop: constraint chains under each deck edge at the cleared height, from the deck's last frame on the ground (at deck height) to its first one after. With a 3 m clearance the first segment's middle is at least 1.5 m down, past `ground-gaps`' 1 m step, so the drop reads as another level and not a gap. **Alternatives:** let the land slope up to the deck edge (the check then finds 5 cm to 1 m steps near each end, which are real ledges a wheel could drop off); bridge parapets (needs wall meshes on decks and a validator rule for walled edges; left for 3D bridge work).
- **2026-12-16:** A deck is found per sample, against stretches more than three times its reach away along the road, so a steep road (40% grades in `steep-circuit`) never counts as a bridge over itself. Crossings lower than 3 m keep the old rule (lower road wins on the road), since they cannot be bridges.
- **2026-12-16 (review):** A deck reaches at most twice its plan reach, along the road, from a sample that overlaps the lower road; before, a whole run of samples near a lower road became a deck if any one crossed it, so a leg running on beside the road after a crossing stood clear for 200 m. **Alternative:** cap the run at a fixed length (would not scale with the bridge's height).
- **2026-12-16 (review):** Under a deck and along its edges, the ground is left as it is only where it is at least 3 m below the deck; otherwise it meets the deck as at any road. **Alternatives:** always clamp to 3 m below (the review found a pit about 3 m under the road at each bridge end in the preview, and a 3 to 4 m trench beside a deck at grade in the export); blend the clearance in from the bridge's ends (still digs a trench beside a deck at grade). **Why:** the ground either meets the road or is clearly another level, never a ledge just under it.

## Terrain: shape ground with drawn curves (T-180)

- **2026-12-16:** A terrain curve is its own element (`terrainCurves` in the save: id, points with `x`, `z`, `heightM`, plus `topWidthM` and `falloffM`), not a chain of terrain points. Its shape **adds** to the land like a terrain point's bump, so curves, points and the 0 m plane mix the same way. **Alternatives:** heights as absolute ground levels that override the land (two overlapping curves would then fight); a chain of terrain points (lumpy between points, no per-element falloff). **Why:** Matt asked for one drawn element with its own falloff; adding keeps one rule for the whole land. Reverse: `Landform::height_at`.
- **2026-12-16:** The line is the drivable areas' centripetal Catmull-Rom through the points, sampled every 2 m (`CURVE_STEP_M`); heights ease along it with the elevation work's monotone cubic over distance travelled, so a height never overshoots the points'. Across the line: full height over the flat top, then the terrain points' `1 - smoothstep` falloff over the falloff width; the ends round off the same way. Defaults: 4 m flat top, 40 m falloff (a new terrain point's radius), first point 5 m high. **Alternatives:** straight segments (kinks at every point); linear heights (creases at every point).
- **2026-12-16:** The line's height under a ground node is the segments' heights at their nearest places weighted by inverse distance to the fourth power (faded out with the falloff). **Alternatives:** the nearest segment's height (leaves a step halfway between two legs of a curve that doubles back at different heights); the highest segment's contribution (lifts a sloping crest by up to its grade times the flat top). **Why:** exact on the line and on an even grade, and continuous everywhere, so the land never shows a step.
- **2026-12-16:** Limits: 64 curves, 128 points each, neighbouring points at least 1 m apart, flat top 0 to 200 m, falloff 10 to 2,000 m (a terrain point's radius range), heights ±500 m. A curve keeps at least one point (one point is a round bump with a flat top); removing the curve is its own edit.
- **2026-12-16:** Undo: starting a curve, inserting a point and removing one are one step each; a drag of one point (position or height) or of one curve's two width sliders merges into one step, as for terrain points.
- **2026-12-16:** Curves are edited on the map in the Land terrain card, below the terrain points: **Draw curve** turns map clicks into points added at the end of a new curve, and pressing it again finishes. A press on a curve's line selects it; a press on the line of the selected curve inserts a point there, at its neighbours' mean height; dots drag to move; Delete removes the selected point (or the curve when it has one point). The selected curve's point height, flat top and falloff are in their own inspector card (`curve_inspector.gd`) with Remove point and Remove curve. **Alternatives:** a separate Terrain curves tool (a second edit mode for one kind of land); double-click to finish drawing (hard to discover, and a stray double-click adds a point twice). Adding a terrain point and drawing a curve take turns.
- **2026-12-16:** The map draws each curve as its line over two pale bands, the flat top and the whole reach (flat top plus falloff each side), warm when its heights add up to a raise and cool for a sink; with the tool closed only a muted line shows. The 3D preview shows the shaped ground but no curve markers yet (follow-up).

## Road mesh and materials: better look without photos (T-175)

- **2026-12-16:** This thread delivers T-175's road wear; terrain colour drift and baked
  ambient shadow (the rest of T-175) are left as follow-ups in the slice note. **Why:** the
  wear needs the lap alignment first and is a full stack on its own.
- **2026-12-16 (lap alignment):** the road atlas is laid out from the export's lap start,
  and the preview restarts its circuit there for drawing the road (`lap_frames`), using
  `Editor::export_lap` (the chosen or automatic start line, else the straightest stretch,
  moved to the next sample as `starting_at` does). **Alternatives:** lay the export's atlas
  out from the layout's start (the export's lap wraps through it mid-piece, so a mesh row
  would need a cut and a wrapped UV at the layout start, in both builders); rotate the whole
  preview road (kerbs, walls and areas are measured from the layout's start, so every
  preview part would move). **Why:** one change on the preview side, none in the export.
  The preview also uses the export's lap length for the pit lane's place in the atlas
  (it used the last frame's distance, 2 m short). Reverse: `TerrainSession::set_lap(None)`.
- **2026-12-16 (wear model):** each AI point's load is its combined g, lateral and
  braking added as vectors (the friction circle), against the larger of the line's grip
  and braking; acceleration does not count. Loads are averaged over 30 m round the lap.
  Strength is 0.25 (a faint band on a steady straight) plus 0.75 times the load; the
  band is 2 m wide (about a car's track) plus up to 0.8 m under full braking, with a
  smooth `(1 - t²)²` edge, and the heaviest rubber takes 45% off the road's brightness.
  The band follows the points `fast_lane_points` gives, the same ones `fast_lane.ai`
  holds. **Alternatives:** a weighted sum of lateral and braking g (double counts trail
  braking; the friction circle is what the tyre feels); counting acceleration too (Matt's
  rule names cornering and braking); two wheel tracks instead of one band (finer than a
  half metre texel shows). All are constants in `wear/track.rs` and `wear/paint.rs`.
- **2026-12-16 (macro size):** the road macro is 4 times the export's texture side, at
  most 4,096 px: 2,048 px (half a metre a texel over the 1,024 m atlas) at the default
  512. **Alternatives:** the export's side (2 m a texel at 512: the band would be one
  texel); a smaller atlas (pieces would wrap on a 10 km track, and `detailNMMult` would
  change). **Why:** sharp enough for a 2 m band; 5.6 MB in BC3 with mips.
- **2026-12-16 (encoder):** a block of one colour that repeats the last such block copies
  its encoding instead of encoding again, which halves the macro's encode (most of the
  atlas is white). Output bytes are unchanged. The 4.5 km macro takes about 90 ms on the
  dev container (about 30 ms at CI speed).
- **2026-12-16 (preview wear):** the preview paints the wear on a newest-only worker
  (`RoadWear`, the T-183 pattern) and swaps the shared road material's macro when it
  arrives, so drags stay as fast as before; the road shows the previous wear for a moment
  after an edit. **Alternatives:** paint on the main thread in every redraw (about 90 ms
  a 4.5 km lap on the dev container, too slow for drags); paint only when an edit ends
  (needs a separate "edit finished" signal from every tool). The visual shot of the
  preview now waits for the wear as it waits for the ground.

## 2026-12-16: Pit lane: entry or exit crossing the track (T-086)

- **Over only in this slice; the tunnel (under) is a follow-up.** A merge on the far
  side of the track now crosses it on a bridge. **Alternatives:** a per-merge over/under
  choice now. **Why:** a tunnel also needs the main road to become a deck over the pit
  lane in the export's land, and the 3D preview's ground to dig the cutting (the
  preview's ground does not see the pit lane today, so the lane would vanish
  underground). Reverse: add a `crossing` field to `Merge` (serde default "over").
- **Where it crosses:** a crossing is found in plan, where the lane's centre passes over
  the road's centre line in a blend (`pit::find_crossings`), spanning every sample whose
  footprint, plus a 2 m shoulder (`CROSSING_MARGIN_M`, the terrain's span shoulder),
  overlaps the road. The samples beside or on the road from either end of the lane (the
  merge's taper and the blend until it draws clear) are always held at grade.
  **Alternatives:** trust the merge side (`crosses_track`), which misses a blend that
  crosses and comes back. **Why:** what matters is where the lane actually is.
- **Height:** the deck is level, `clearanceM` (per merge, default 5.5 m, 5 to 20 m:
  the validator's 4.5 m `MIN_CROSSOVER_CLEARANCE_M`, now shared from `stb-core`, plus 0.5 m)
  above the highest road surface under any column of the lane over the crossing, with
  smoothstep ramps either side whose steepest grade is 10% (`MAX_RAMP_GRADE`), so a
  5.5 m bridge needs 82.5 m of ramp each side on level ground. **Alternatives:** a
  straight ramp (a kink at each end); 8% (ramps over 100 m, too long for most blends).
  **Why:** 4.5 m is the validator's crossover clearance; 5.5 m leaves room for the deck
  and a margin; 10% is a steep but ordinary ramp.
- **Too little room refuses export** (changed after review): a lane whose ramps lack
  room shows `NoRoomToCross`, the map draws it as a warning, and export refuses it with
  `PitExportError::NoRoomToCross`. Ramps are limited by the merge's own stretch beside
  the road and by the pit body, so they never lift the boxes.
- **On a bridge the lane carries its own cross-section:** over its first 3 m of rise the
  lane sheds the ground's banking and shape (the road's crown under it), and the rise
  counts as clearance for the lane's own profile.
- **The land passes under the deck by the T-129 rule:** frames raised at least 3 m and
  within the fall to the road's shoulder are a deck (`PitScene::decks`); further out a
  raised lane is an embankment the land meets. The AI line and the boxes follow the
  raised lane.
- **Deck end ties cut into pieces a quarter of the land spacing** (`END_TIE_SHARE`, 1 m on the default grid; applies to the main road's
  bridges too): a land grid point could sit under a metre from the one long tie across a
  deck's end, and the 3 m drop to it stood as a wall that `ground-gaps` reported (0.12 m
  on the new fixture). Every existing fixture still validates.
- **2026-12-16:** The 5 km export went over the 1.5 s CI limit after the wear merged. Fixed by
  speed, not by raising the limit: the land's grid heights (about 40% of the export, from a
  profile) are shaped row by row on all cores, and the road textures (surface cache and worn
  macro) are made on another thread while the scenery builds. The folder is byte for byte the
  same; locally the export went from about 1,670 ms to about 990 ms. **Alternatives:** raise
  the limit (refused: T-029); a faster wear pass only (it is about 65 ms, so too small); a
  thread pool crate such as rayon (a new dependency for two scoped splits the code already
  does elsewhere). **Why:** the same code measured 1,005 to 1,551 ms on different CI runners,
  so the gate needed real headroom, and the land is where the time goes.
- **2026-12-16 (review):** Curves are bounded so a bad or hand-edited save cannot stall the land: at most 10 km per curve and 20 km per track (`MAX_CURVE_LENGTH_M`, `MAX_TOTAL_CURVE_LENGTH_M`, measured point to point), and heights may change by at most 1 m per metre between neighbouring points (`MAX_CURVE_GRADE`). A node now weighs at most about 10,000 segments (under 0.1 ms in the worst packed case) and finds them through a grid over the run boxes (`curve_shape/index.rs`). **Alternatives:** a sample cap (less clear to a user than a length); a nearest-segment search (more code, and the weighting still needs every segment close to the nearest).
- **2026-12-16 (review):** The height weighting is softened by one land grid cell (`1 / (d² + 16 m²)²`). **Why:** with almost no softening a closed or self-crossing curve meeting itself at two heights changed height within centimetres there (a wall on the 4 m grid); now it is a slope over several metres. On the line the height is now within a few centimetres of the eased height where the grade changes, exact on an even grade.
- **2026-12-16 (review):** The app keeps each curve's sampled line while its points are unchanged (`MemoSet` in `session/land_curve.rs`), so a drag resamples only the dragged curve.

## Terrain: procedural terrain (T-042)

- **2026-12-16:** Generated relief is a live layer of the natural ground, saved as four
  settings (`terrainRelief`: seed, height, hill size, roughness) and added in
  `Landform::height_at` beside the terrain points and curves. **Alternatives:** a
  "Generate" button that bakes the noise into terrain points (hundreds of points, slow to
  evaluate, and the settings could not be changed afterwards); a stored height grid (a
  large save, and the grid would not follow a layout moved off it). **Why:** the export
  and the 3D preview already read the natural ground from `Landform`, so both see the
  same hills, the land keeps meeting the road through the track's falloff settings, and
  the settings stay editable and undoable. GeoTIFF import (T-058, next slice) can add a
  sampled grid to the same `Landform`.
- **2026-12-16:** The noise is our own seeded 2D gradient noise (`ground/relief/noise.rs`,
  a splitmix64 hash per lattice corner, quintic fade), summed in layers half as wide each
  time down to 8 m (two land grid cells), at most 6 layers, each layer's lattice turned
  0.6 rad. **Alternatives:** the `noise` or `fastnoise-lite` crates (a dependency whose
  output may change between versions, which would move saved hills); simplex noise
  (patent-free now, but more code for no visible gain at these scales). **Why:** a saved
  track must rebuild exactly the same hills on every machine, and about 40 lines do it.
- **2026-12-16:** "Height" means about the real rise and fall: the summed layers are
  scaled by their usual peak (0.5 of the gradient noise's bound, `TYPICAL_PEAK`) rather
  than their theoretical one. 12 m asked gives roughly 10 m between the lowest and highest
  of 160,000 samples. `Relief::bound_m` (1.41 times half the height) stays a true bound
  for the land's blend reach. **Why:** scaling by the true bound made hills about 60%
  as tall as asked.
- **2026-12-16:** The relief is the same everywhere, including beside the road; the land
  meets the road through the existing falloff (20 m default, widening to keep within the
  steepest bank). **Alternatives:** fade the relief in over a set distance from the road
  (needs the road's distance inside `Landform`, which has no road today). **Why:** the
  falloff already guarantees the land meets the road with no gaps, and the user controls
  it on the same card. Follow-up if cuttings beside the road look too frequent.
- **2026-12-16 (review):** The noise uses no library trigonometry: corner gradients come
  from a written-out table of 16 unit directions and the layer turn from written-out
  cosine and sine, so the hills are bit-identical on Linux, Windows and macOS (a libm
  `sin` can differ in the last bit). Each layer's seed steps by `LAYER_SEED_STRIDE`.
- **2026-12-16 (review):** Settings that would make cliffs are refused: `Relief::steepness`
  (height over each layer's wavelength, weighted by the layers' shares) must be at most
  `MAX_RELIEF_STEEPNESS` (0.6). The steepest 4 m step measured is about 1.2 times it, so
  every accepted setting stays under about a 0.75 grade (the land's banks reach 1:1).
  **Alternatives:** height over hill size alone (misses roughness: fine layers on wide
  hills still made 1.2 grades); clamping the slope in the noise (flat-topped artefacts).
  Before this, 120 m of relief in 50 m hills reached about 6:1.
- **2026-12-16:** Turning relief on or off is always its own undo step; setting changes
  within a moment merge (one slider drag is one step), as with the falloff settings.
- **2026-12-16:** CI exports and validates `relief-circuit.stbtrack` (the terrain circuit
  with 30 m of relief in 300 m hills). The 5 km timing fixture is unchanged; locally it
  takes about 750 ms, and about 840 ms with 30 m of relief added (the land's blend reaches
  further), both under the 1 s requirement.
- **2026-12-16:** The card calls the section "Generated hills" with a "Rolling hills"
  switch, not "relief", because the 3D preview already has a "Relief" overlay switch
  (U-23, hillshade and contours) beside it. The code and save field keep "relief".
- **2026-12-16:** "New seed" picks a random seed other than the current one; the seed box
  also takes a typed number, so a landscape someone liked can be shared as one number.
  While the hills are off the settings are greyed out and show the defaults (turning
  them off drops the settings from the save, so they are not remembered). **Alternative:**
  keep the last settings in the save while off (one more field for little gain).
## Track layout: point-to-point tracks

- **2026-12-16:** Point-to-point is a document setting (`pointToPoint: true` in the save,
  left out when off), not a layout field. Turning it on opens a closed layout; closing the
  loop (the button or Auto-close) turns it off; Auto-close is hidden while it is on.
  **Alternatives:** treat every open layout as point-to-point (would silently change what
  exporting an unfinished open section does, which today says "close the track first");
  a `TrackSpec` field (shared with the web app's format and with 30 literal call sites).
  **Why:** an explicit choice that older saves and the web app read as an unknown field.
  Reverse: `editor/point_to_point.rs`.
- **2026-12-16:** An open road is a `Centreline` with an `open` flag (`Centreline::open`):
  its length is its last frame's distance, `sample_at` holds to the ends instead of
  wrapping, thinning keeps the last frame, and the 3D length, turn radius and map drawing
  stop at the end. **Alternatives:** a separate open-road type (every mesh, kerb, land
  and marker function takes a `Centreline`, so it would double them). **Why:** the pit
  lane already builds open ribbons from a `Centreline`; one flag lets the rest follow.
- **2026-12-16:** A point-to-point export keeps the whole road, from the layout's start to
  its end, and times it with `AC_AB_START_L/R` and `AC_AB_FINISH_L/R` (no `AC_TIME_n`
  gates, so no sector lines). The grid, pit boxes and hotlap start sit round the start
  gate exactly as round a circuit's start line (`place_markers` takes the line's
  distance along the road). `ui_track.json` says `"run": "point-to-point"`, and a track
  still on the default `circuit` tag gets `point-to-point` instead. **Alternatives:**
  keep an `AC_TIME_0` gate on the start as well (some mods do; left out because the
  ticket asks for no lap gate and AC would then count laps); sectors as `AC_TIME_1/2`
  (unknown how AC reads them without gate 0). **Why:** the names the AC track guide and
  rally mods use; the supervised AC check is queued to confirm.
- **2026-12-16:** The automatic start gate of a point-to-point track goes on the run of
  straights holding the first element, the grid behind it, at most 5 m
  (`START_MARGIN_M`) past the room the grid needs; the finish gate is 30 m
  (`FINISH_RUNOUT_M`) before the road's end, so cars can slow down. A straight chosen as
  the start/finish still wins. **Alternatives:** the circuit's longest run (a hillclimb
  starts at the bottom); a draggable finish (a follow-up, with the map work).
  **Why:** fits the common hillclimb and sprint shape with no setup.
- **2026-12-16:** Point-to-point exports refuse a pit lane and a road that passes over
  itself, each with a message (`ExportError::PointToPoint`). **Why:** a pit lane joins
  a lap at both ends and the land's bridge handling assumes a loop; both are follow-ups
  if Matt wants them.
- **2026-12-16:** `ai/fast_lane.ai` on a point-to-point track is the racing line from
  the road's start to its end, written by the open-line writer the pit lane uses (no
  speed limit). **Why:** the writer already handles a line with two ends; the AI-line
  validator accepts an open fast lane only when the track has the A-to-B gates.
- **2026-12-16:** `stb-validate` treats a track as point-to-point when a model has
  `AC_AB_START_L`: it then wants `AC_START_0`, `AC_PIT_0`, `AC_HOTLAP_START_0` and the four
  A-to-B dummies (no `AC_TIME_0`), checks each A-to-B gate crosses the AI line, accepts an
  open `fast_lane.ai` whose length to its end matches `ui_track.json`, and measures
  grades and crests without wrapping. **Alternatives:** read `ui_track.json`'s `run`
  (free text that AC only shows); a command-line flag (third-party tracks would need it
  set by hand). **Why:** the dummies are what AC itself uses to time the run.
- **2026-12-16:** The Track card shows point-to-point as a check box beside the loop
  button, and the map draws the finish line where export puts it, fixed for now.
  **Alternatives:** a "Track kind" drop-down (circuit, open, point-to-point); a draggable
  finish line in this slice. **Why:** a switch is one click and undoes in one step; the
  finish line's place follows the export rule, so drawing it shows what AC will get
  without a new saved field. Dragging it is a follow-up.
- **2026-12-16 (review):** The point-to-point AI line starts from rest and brakes to a
  stop at the road's end (`acdata::write_run`), and the finish gate sits where a car at
  the line's free speed there can still stop at the AI braking rate, at least 30 m from
  the end (`acdata::run_out_m`, measured on the layout's own road so the map and export
  agree). **Alternatives:** a fixed run-out; a run-out setting; extending the road past
  the user's end. **Why:** a fixed 30 m left AI at 49 m/s with nowhere to stop; sizing
  from the speed needs no new setting, and the user's road stays as drawn.
- **2026-12-16 (review):** A point-to-point road whose ends lie within their half widths
  plus 10 m of each other is refused before anything else is built ("the road finishes
  where it starts"). **Alternatives:** clip kerbs and areas at the ends. **Why:** a
  circuit just made point-to-point otherwise failed on a kerb, an area or a false
  overpass with a misleading message, and clipping would still export a run-out over
  the grid.

## 2026-12-16 Scenery: trees along the track (T-043)

- **Done when:** a tree band added with two clicks beside the road scatters seeded tree cards that keep clear of road, areas and walls, follow layout edits, save with undo, show in the 3D preview, and export as `ksTree` chunks that pass stb-validate.
- **Bands save rules, not trees** (`treeBands` in the `.stbtrack`), as the scenery proposal recommends: side, two stations, gap from the road, depth, density per hectare, spacing, unprotected gap, species weights, a height scale and a seed. **Alternatives:** saving every tree's position (large files, trees would not follow layout edits). **Why:** small files and trees that move with the road.
- **One height scale per band instead of a height range.** Each species keeps its own natural range (a shrub is 1.5 to 3 m, a pine 12 to 20 m), and the band scales them all. **Alternatives:** a min and max height per band (meaningless across a mix of shrubs and pines). **Reverse:** add per-species ranges to `SpeciesMix`.
- **Clearance rules** (constants in `scenery::keepout` and `scenery::band`): at least 2 m past the road and its kerbs, the pit lane and drivable areas; 1 m from a wall's faces; never on the road side of a wall on the band's side; with no wall in front, at least the band's unprotected gap (12 m by default, which the user may lower to 2 m). Road from another part of the track (the other leg of a hairpin) always keeps the wider gap, since no wall is known to stand in front of it. **Why:** an unprotected tree beside the racing line is a hazard nobody wants by accident. Slope and "beyond the built land" checks wait for the export's ground (follow-up).
- **Each band scatters on its own**, so editing one band never moves another band's trees, and a tree's id (seed and attempt) stays stable while its band's rules do. Overlapping bands may put trees closer than the spacing. **Alternatives:** one shared spacing grid across bands (any edit would reshuffle every later band).
- **A track holds at most 100,000 trees** (`MAX_TREES_PER_TRACK`, from review): bands take trees in order, so earlier bands keep theirs and their ids, the band that runs the budget out keeps its first trees, and later bands are not scattered. **Alternatives:** a lower per-band cap or fewer bands (still unbounded in product), sharing the budget evenly (every band's trees would change when one is added). **Why:** 128 dense bands asked for 2.56 million trees (a 1.1 GB kn5 at 2.5 GB of memory). Showing "tree limit reached" on the Trees card is a follow-up.
- **Scatter is dart throwing against a spacing grid** (Bridson's 30 tries per tree wanted) over the band's ribbon, with candidates kept in proportion to the ribbon's stretch round a turn so density is even on the ground, and an own `SplitMix64` generator so no new dependency is needed.
- **Tree cards are generated** (Matt's choice of 16 December): a 1,024 px atlas of four 512 px cells (broadleaf, cypress, pine, shrub), each a silhouette over a trunk filled with fractal leaf clusters, clear pixels carrying the leaf colour so filtered edges never show a halo. Embedded as BC3 (1.4 MB), made once per run and kept (`scene::tree_atlas_dds`), and started on its own thread when an export has trees. **Alternatives:** 2,048 px (5.6 MB; waits for the scenery detail setting in slice 2), uncompressed (5.6 MB at 1,024). Alpha-preserving mips are slice 2.
- **Tree mesh as Mugello's**: three vertical cards in a star per tree, each two columns by one row of quads (18 vertices, 12 triangles), normals bent up and outwards from the trunk; one `ksTree` material (Mugello's values: ambient 0.35, diffuse 0.2, `ksAlphaRef` 0.15) and meshes merged per 200 m square of ground, split under the vertex limit, named `TREES_<n>` with no physics number so they are visual only. Cards are single-sided like Mugello's; the AC drive (T-174) confirms AC draws them from both sides. **Alternatives:** two-sided by duplicating triangles (twice the triangles).
- **A tree with no ground under it is left out** of the export (the probe finds no collision ground), so no tree floats past the land's edge.
- **The timing fixture gained eight tree bands** (`large-circuit.stbtrack`, about 4,400 trees), so the export time gate measures trees; a new `trees-circuit.stbtrack` (the walls circuit with four bands, behind a wall, behind the catch fence and in the open) is exported and validated in CI and by `golden_trees.rs`. Locally the 5 km export went from about 980 ms to 1,060 ms.
- **The preview draws trees with one `MultiMesh` per species** (`tree_layer.gd`): a unit card mesh, and one transform per tree standing on the shown ground, so 4,400 trees are four draw calls and four buffers that are swapped on a redraw. The preview's cards are two-sided (triangles repeated) since AC draws the export's single-sided cards from both sides. **Alternatives:** the export's chunk meshes (a mesh rebuilt per edit), a cull-disabled shader variant (one more shader file). **Why:** cheap redraws and no new shader.
- **The map shows tree bands as outlines, and their trees only while the Trees tool is open** (fetched on draw, the scatter memoised per document and shared with the preview). **Alternatives:** dots always (a map edit on a wooded track would wait for the scatter). **Why:** the map edit time gate (T-161).
- **The Trees tool's key is V** (vegetation): T, W and the other letters are taken. **Alternatives:** Y (Ctrl+Y is redo), O (Ctrl+O is open).
- **Two-click adding shares the wall's rules** (`Session::click_span`): the second click stays on the first click's road and the shorter way round a circuit is taken.
## Terrain: real ground from a GeoTIFF (T-058)

- **2026-12-16:** The TIFF itself is decoded by the `tiff` crate (image-rs, MIT) with only
  its LZW and Deflate decoders (no JPEG, fax, WebP or zstd); our own code reads the GeoTIFF
  keys, the georeferencing, the projections, the limits and the resampling (`stb-core::dem`).
  **Alternatives:** our own TIFF reader (strips, tiles, LZW, Deflate, the horizontal and
  floating-point predictors and both byte orders is several hundred lines of parsing of
  untrusted input, which a fuzzed library already does); GDAL (a C library, refused by the
  no-external-tools rule). **Why:** real height files are tiled and compressed (Copernicus
  GLO-30 is Deflate with the floating-point predictor in 1024 px tiles; checked here on the
  Laguna Seca tile, 40 ms), and the crate's limits bound what one strip or tile may take.
  New crates: `tiff`, `weezl`, `half`, `zerocopy`, `quick-error`, `crunchy` (MIT, Apache or BSD).
- **2026-12-16:** The file is untrusted, so memory and work are bounded before anything is
  decoded: at most 2^20 pixels a side, 8 MB per tag, 64 MB per decoded strip or tile in the
  file's own sample type (only the values inside the window are converted, never a whole
  chunk), only the window the track needs (at most 16 M values, about 4 km square at 1 m),
  and at most 256 MB decoded across the strips or tiles crossing it (many strips may point
  at one small compressed stream; at the budget Deflate decodes in about 0.1 s). Only 8, 16,
  32 and 64-bit grey samples are read. Heights over 12 km from sea level count as missing,
  as do the file's "no data" value and NaN, and ground spanning more than 5 km of height
  round the track is refused as a bad value. A panic in the decoder is caught where the
  editor imports (2/3), but that does not cover an allocation failure (which aborts) or a
  long decode, which is why the bounds come first. **Alternatives:** decode on a worker
  thread with a deadline (the budget already keeps it short; kept as a follow-up for very
  large honest files); scale the chunk limit by sample size (still copies whole chunks).
  **Why:** a review reproduced a 135 KB file decoding for 22 s and a 65 KB one reaching
  585 MB; both are now refused or bounded.
- **2026-12-16:** Georeferencing is refused rather than guessed when it is a set of control
  points (several tie points), a negative pixel scale, a matrix with perspective terms, or
  latitude and longitude in an angle unit other than degrees.
- **2026-12-16:** Projections: latitude and longitude on WGS84-like datums (WGS84, NAD83,
  ETRS89, GDA94, GDA2020, NZGD2000), UTM zones on those datums (EPSG 326xx, 327xx, 269xx,
  258xx, MGA) and Web Mercator; heights in metres or feet. Anything else is refused by its
  EPSG code, so the user knows to reproject. **Alternatives:** a general projection library
  such as `proj` (C) or `proj4rs` (a large dependency for the rare national grids).
  **Why:** these cover the global models (SRTM, Copernicus, ALOS) and the US, EU and
  Australian national lidar products. The datum differences (a metre or two) are far below
  what a height file shows. Follow-up if a user needs British National Grid or similar.
- **2026-12-16:** The track's plan is a flat plane touching the earth at the place set in
  the Sky card, with plan (0, 0) at that place and true north turned by the Sky card's north.
  Plan points go to the earth through earth-centred coordinates (exact for the plane), then
  into the file's projection (UTM by Krüger's series, under a millimetre against PROJ).
  **Alternatives:** scale degrees by the earth's radii (drifts by metres a few km out).
  **Why:** the sim's world is flat, and the photo the layout was traced over is to scale.
- **2026-12-16:** The import samples the file once into a grid round the track (the road's
  box plus 400 m), at the file's own pixel size but no finer than the land's 4 m grid and
  at most 2^20 nodes, and that grid is what the track keeps and saves (16-bit levels, under
  2 cm a level for 1 km of relief). Heights between nodes are a Catmull-Rom spline.
  **Alternatives:** keep the path to the file (the save would break when moved to another
  machine); keep floats (twice the size); bilinear heights (a 30 m file makes faceted hills
  with creases along the grid). **Why:** the save stands alone, and save and reopen build
  the same ground because the levels are the stored form.
- **2026-12-16:** Imported ground takes the flat plane's place in `Landform` (terrain points,
  curves and relief still add on top), saved as `terrainImport`. The land meets the road
  and the areas through the track's falloff settings as over any other land. **Why:** the
  export and the 3D preview already read the natural ground from `Landform`.
- **2026-12-16:** The import starts its base height (the real height that is 0 m in the
  track) at the mean of the real ground minus the road's own height along the centreline,
  rounded to 0.1 m, so the land begins level with the road on average; the base height and
  a shift of up to 250 m east and north stay editable (one undo step per drag) without the
  file. **Alternatives:** the height at the track's place (a place typed from a map is
  often off the road); set the road's heights from the ground (that is Elevation and road
  profile work, a follow-up). **Why:** a flat road on real hills otherwise sits on a huge
  embankment or in a cutting, and the place typed in the Sky card is rarely exactly the
  plan's origin, so the user needs to slide the ground into line.
- **2026-12-16:** Where the file has no heights (its edge, or "no data" holes) the ground
  carries on from the nearest height it has; an import that covers under half the area
  round the track is refused. **Why:** a hole or edge would otherwise drop to the base
  height as a cliff; a file that mostly misses the track is a mistake worth saying so.
- **2026-12-16:** The CI fixture's ground comes from a synthetic GeoTIFF run through the
  real importer (about 40 m of ridges and a bowl at 45 N, 7 E, north turned 12 degrees),
  not from a real height file, so no third-party data is in the public repository. The 5 km
  circuit on 8 m imported ground exports in about 1.1 to 1.2 s locally (1.0 s without);
  the time is the land blending into real relief, not the height lookups (a flat import
  costs nothing measurable). The timing gate's fixture is unchanged.

## Road mesh and materials: free texture library and budget

- **2026-12-16:** The texture budget is 40 MiB (the proposal's figure), applied by
  stepping the requested side down by halves, not by lowering formats or dropping
  textures. **Alternatives:** a quality preset name (low, medium, high); refusing the
  export. **Why:** the side is the one knob users already have, the estimate is exact
  (the formats and sides decide it), and the export never fails over size. The validator
  only warns when textures pass the default, because a user may raise the budget.
- **2026-12-16:** The library is four 1K Poly Haven diffuse maps (asphalt_02,
  grass_path_2, gravel_ground_01, coast_sand_01) stored as RGBA PNG, about 10 MB in the
  repo. **Alternatives:** ambientCG; 2K files (4x the size, and the default export is
  512 px); JPEG (no decoder in the core). **Why:** one source with one clear CC0 policy,
  small, and the PNG decoder already exists. Normal maps stay derived from the diffuse
  (brightness as height) rather than shipping the scans' own normal maps, to keep the
  size down; shipping them is a follow-up.
## Drivable areas and verges: default areas leave no gaps (T-194)

- **2026-12-16:** The ground gaps on the Aurelia showcase tracks were not the land's seam (the note guessed the ground was built from the track edge; it is built from the outer edge of the union of areas already). The cause was two areas' outer edges running a few centimetres apart with heights a decimetre apart. **Choice:** snap a lower outline's outer vertices onto a later outline's edge when within 0.25 m (`ground::snap`), taking that edge's height; anchors and the seam never move. **Alternatives:** (1) taper the height difference along the lower outline (more code, and it can move vertices the road seam depends on); (2) compute every outer height from one position-based plane, `edge height + distance * cross slope` (the design's formula, but it changes every existing export and drops per-point offsets); (3) ignore slivers in the validator (hides a real step). **Why:** the step only exists where edges nearly coincide, so removing the near-coincidence removes it, moves no area edge further than 25 cm, and leaves the road seam exact. **Reverse:** remove the `snap_rings` call in `footprint::triangulate`.
- **2026-12-16:** An export now fails when `stb-validate` finds errors in the folder it just wrote (warnings do not fail it), in the editor's export only. **Alternatives:** also fail the CLI (CI's validate step annotates findings, which an earlier exit would hide); validate the in-memory build (the validator reads folders, and reading back what was written also catches writer faults). **Why:** the usability run found the editor saying "Exported" for a folder that fails `ground-gaps`. The files are still written so the problem can be looked at. **Cost:** about 0.5 s more on a large circuit, on the export thread. **Reverse:** drop the validation call in `report_for`.
- **2026-12-16:** One PR with two commits rather than a stack of two, as in T-088: this session may push only its own branch.

## 3D preview: photographic HDRI skies (T-202)

- **2026-12-16:** A photographic sky is a fixed moment of light: choosing one sets the sun's height and the cloud cover from the photo (measured from its sun pixels), and the date, time and north offset only decide which way the sun is (the photo is turned about the vertical axis to put its sun on the track's). A sunless photo (overcast) lights as a bright day whatever the clock says and turns with north only. **Alternatives:** pick the photo whose sun is nearest the clock's height (needs a library of dozens, too large); stretch or relight the photo to any height (looks wrong); keep the clock's height and just turn the photo (the sun in the photo would disagree with the shadows). **Why:** the light, shadows and picture must agree, and four photos cannot cover every hour. **Reverse:** `HdriSky::rig` (the elevation and cover overrides).
- **2026-12-16:** Four bundled skies (clear, partly cloudy, low sun, overcast), 2K Radiance `.hdr`, all Poly Haven "Pure Sky" editions (ground removed, the track's own ground shows) and CC0, 18.5 MB together, under a 20 MiB budget (`SKY_BUDGET_BYTES`, checked by a test that also needs a licence row per file in `godot/assets/skies/SOURCES.md`). **Alternatives:** 1K files (a quarter of the size, visibly soft at driver height), 4K (about 16 MB each), more skies (budget). **Why:** 2K is the smallest that holds up from the driver's eye; four cover the weather presets. **Reverse:** swap the files and the `HdriSky` table.
- **2026-12-16:** The skies are saved as a camelCase name (`"hdri": "sunset"`, left out when procedural), as a `Copy` enum like `Weather`, not a file path. **Alternatives:** a path (would allow the user's own panorama, but a save would then name a file on one machine); the enum keeps saves portable. A user's own 360 degree photo is a follow-up.
- **2026-12-16:** AC draws its own sky, so a photographic sky never reaches the export: `data/lighting.ini` still uses the clock's sun.
- **2026-12-16:** The panorama is read with `Image.load_from_file` at run time, with no Godot import step, and the shader holds the picture to a maximum of 8 in the cubemap pass only (the sky's lighting of the scene), so the photo's sun, thousands of times brighter than its sky, does not flood the ambient light; the scene's own sun does the direct light. **Alternatives:** import the files as resources (needs an import step the project does not have); bake a blurred copy for ambient light (more files). **Reverse:** `AMBIENT_CLAMP` in `track_sky_hdri.gdshader`. Not checked in a real render here (no GPU); the visual goldens in CI show it.

## Drivable areas and verges: areas stay clear of the pit lane (T-212, T-213)

- **2026-12-16:** The pit lane's ground is cut out of the areas rather than the areas being kept off the lane. **Alternatives:** make the default areas stop short of the pit merges (fixes only T-213, and leaves a verge band the user draws over a ramp); anchor areas to the pit lane as well as the track (a much larger change to saves and the editor); give the lane's edge the area's height where they cross (the two surfaces would still lie on each other). **Why:** an area over a road is wrong whatever drew it, and cutting makes the area meet the lane's edge on the lane's own vertices, like it meets the main road.
- **2026-12-16:** Only the lane's stretches on the ground are cut out, not its bridge decks (the land passes under a deck, and so may an area). **Alternative:** cut the decks' footprint too (needs the ground height under the deck, which the area step does not have). The chord across a stretch's end at a deck stays an ordinary area edge in the land.
- **2026-12-16:** The cutout is an `AreaOutline` on a reserved top layer, not a new type, so it goes through the existing clustering, planar graph and triangulation; a road no area's box reaches is left out so unrelated clusters are not joined. **Reverse:** drop the `roads` argument of `ground_mesh_around`.
- **2026-12-16:** The fixture keeps the track's imported ground and only drops the background photo (the DEM is a plain height grid; the 126 KB save is below the repo's other fixtures).

## Pit lane: no gap at the bridge ends (T-221)

- **2026-12-16:** The land's tie along a deck's edge is eased down from the deck (1.5 m per m, the first piece 2.5 m under it) instead of dropping to the ground in one piece. **Alternatives:** make the gap check count steep triangles as ground (loosens a safety check for all tracks); raise the land beside the ramp to the deck all the way (puts a wide embankment where the ground is 3 m or more below); a smooth blend over several metres (every height in it falls in the 5 cm to 1 m band the check flags against the deck's open edge). **Why:** the check measures against the deck's open edge half way along each piece, so a descent must pass that point more than 1 m under the deck, yet stay under about 70 degrees so it is not read as a wall. **Reverse:** drop `soften` from `edge_ties`.
- **2026-12-16:** The flat-ground fixture is a second save (`cholla-flat-pit-circuit.stbtrack`, 26 KB) rather than an edit of the first: the existing Cholla fixture's imported ground hides the fault.

## 2026-12-16: licensing policy for user-supplied aerial photos (T-210, T-218)

- **Matt's policy:** only the authoring tool is licensed; the tracks it generates are not licensed or sold. A user who brings a copyrighted aerial photo is responsible for that choice. The app itself bundles no copyrighted material.
- **Effect:** the ground may use the user's photo pixels directly (T-218, with T-210), with no "never ship" restriction on the exported track. An in-app imagery download stays a won't-do (T-203).
- **Disclaimer on import (Matt's exact wording, 2026-12-16):** the user acknowledges it when importing a photo, and the import goes ahead only after they do: "By uploading a photo, you confirm that you own it or have the necessary rights and permissions to use it. You are solely responsible for ensuring your upload doesn't infringe any copyright, trademark, privacy, or other rights of any third party." Use it verbatim.
- **Reverse:** none needed; this is a policy Matt set.

## Drivable areas and verges: draw an area as a curve (T-223)

- **2026-12-16:** A drawn curve makes an ordinary area (no change to saves, export or validation). An end that meets another area's outer edge becomes a boundary point on that edge, anchored at the track edge beside it, and the new area is put under the area it joins. **Alternatives:** anchor areas to other areas (a save-format and solver change); a new "outer" area type. **Why:** the existing model already layers areas that start at the road edge, so the join is exactly how the default gravel sits under asphalt, and every point stays editable. **Reverse:** remove the "Draw area" row; nothing else depends on it.
- **2026-12-16:** The nearest boundary wins by plain distance from the end click: the track edge is `out` metres away, an area's outer edge is its nearest curve sample. **Alternative:** ask the user which to join (more clicks). Clicks closer than 1 m to the last are dropped so a double click cannot make a refused boundary.
## Road mesh and materials: road wear painted from g-load (T-204 to T-208)

- **2026-12-16:** The three layers follow the approved mockup literally: cornering and braking wear above 0.7 g, on-throttle above 0.4 g (my assumption, Matt may change `THROTTLE_THRESHOLD_G`), each a Gaussian across the road on the AI line, summed and capped at `DARKEST` (0.45). **Alternatives:** thresholds scaled to the AI line's own grip and braking settings (a car with less than 0.7 g of braking would still wear). **Why:** the spec gives fixed numbers; with the app's default AI settings (1.1 g grip, 0.92 g braking) all three layers occur. **Reverse:** the named constants in `wear/layers.rs`. A line set below 0.7 g of braking or grip leaves no wear of that kind.
- **2026-12-16:** Cornering is smoothed over 30 m (as the old band was) before its threshold; braking is not (its zone ends are stretched instead), and the zone ends are `sin^2` stretched 35% each end per the spec.
- **2026-12-16:** Braking's tail to the inside uses the direction of the next corner within 400 m (`corner_turns`) because a car brakes before the corner it turns for, where the lateral g is still 0. The tail ends at 2/3 of the road width from the entry edge, measured with each AI point's own `left` and `right` room, never shorter than 4 m from the line.
- **2026-12-16:** Rare marks are placed relative to the racing line (a lock-up streak within 1 m of it; the slide starts 2.5 m to its right), not relative to the road's centre as in the mockup, so a streak lies on the line even where the line is off-centre. At most 4 streaks (a seeded shuffle of the ends of heavy stops, braking at least 0.85 g) and one slide at 37% of the lap; on a point-to-point road a mark that would not fit on the road is dropped. **Alternatives:** the first four stops in lap order (always the same corners). **Reverse:** `wear/marks.rs` constants.
- **2026-12-16:** The rare marks' on/off setting is `WearSettings::rare_marks` (default on) with `road_wear_with`; `road_wear` keeps its signature and uses the default. It is not yet in the export settings or the UI: the app's export and preview both call `road_wear`, so nothing can switch it off from the UI until that is wired (follow-up, needs Godot and a saved field).
## Road mesh and materials: desert ground choice

- 2026-12-16: the arid textures are Poly Haven's Dry Ground Rocks (dry dirt, Rob Tuytel) and Withered Grass (scrub, Charlotte Baglioni), 1K diffuse, stored untinted (the lawn is the only tinted one). Alternatives: Dry Ground 01 (cracked grey mud, reads as a salt flat, not Cholla Ridge's tan soil), Brown Mud Dry (dark, reads as farmland). Why: tan, stony and sparse match the Cholla Ridge site; both are CC0 per Poly Haven's API listing.
- 2026-12-16: the choice is a `GroundMaterial` (lawn, dry dirt, scrub) that swaps the texture behind the existing `grass.dds` and `grass_nm.dds` entries, so kn5 materials, shaders and the 3D preview's material wiring do not change. Alternatives: new texture names per material (more cache slots, shader changes). The default stays lawn, so every existing track exports the same bytes.

## Road mesh and materials: pavement seams run across the road (T-225)

- **2026-12-16, seams drawn in the road macro, photo cracks removed.** Choice: paint the asphalt photo's world-aligned cracks out and draw seams in the macro image (along and across the road), every 24 m with up to 6 m of seeded jitter, one texel wide, 22% darker. Alternatives: rotate the detail tiling per road segment (AC's multilayer shader tiles in world space, so the export cannot do it); a dedicated seam mesh decal (more geometry and draw calls). Why: the macro is already laid out along and across the road, so perpendicular is automatic and the preview and export match. Reverse: `SEAM_*` constants in `wear/seams.rs`.
## Road mesh and materials: site photo as ground

- 2026-12-16: the land's colour from the photo goes in the land's macro image (the multilayer's colour map), with the ground detail a near-white grain, so the photo's pixels show as they are. Alternatives: tint a library texture to the photo's average (loses the real ground), blend the photo over a library texture by a mask (needs a mask per surface, T-211). Why: the macro slot already exists and maps over the land's one square, the same as the road wear.
- 2026-12-16: the plain mask and macro fills are one 4 px block instead of 1,024 px. Alternatives: raise the budget, make the photo macro 1,536 px. Why: 2 MB of headroom was left under the 40 MiB budget at 1,024 px; flat fills carry no detail, and this frees 3.5 MB for a 2,048 px photo macro. **Reverse:** drop the three kinds from the `PLAIN_SIDE` arm in `SurfaceTexture::side_for`.
- 2026-12-16: JPEG and PNG are decoded by the core (`zune-jpeg` and `png`); WebP photos cannot be the ground (the app re-encodes every photo it adds to JPEG, so only files from elsewhere are affected). Alternative: decode in Godot and hand pixels to Rust (the headless `stb-export` could not use the photo).
- 2026-12-16: the rights notice (Matt's exact wording) shows before the file picker opens each time a photo is added or replaced, and the picker opens only after "I confirm". Alternatives: once per session or once per machine (weaker proof the user saw it for this photo), a tick box in the file picker (the native dialog cannot hold one). It is not stored in the save, since the tool, not the track, is what is licensed.
- 2026-12-16: the preview reads the land's photo by world position in the shader (two uniforms) rather than giving the ground tiles plan UVs. Alternative: change the tiles' UV (their 8 m repeat is used by the other preview shaders). Reverse: drop the `plan_macro_*` uniforms.
- 2026-12-16: the photo's Hide and Opacity controls only change how it is drawn for tracing; the ground keeps using it. Alternative: ground follows Hide (surprising: the ground would change when the user hides the photo to see the map).

## Road mesh and materials: white edge line (T-231)

- **2026-12-16, the edge line is paint quads on the road edge, not part of the road texture.** Choice: 127 mm quads lifted 1.5 cm, in the existing visual-only white paint, with a grainy white texture and metric UVs. Alternatives: draw it in the road's macro image (a texel there is 0.5 m, far too coarse for 127 mm); change the road ribbon's own columns (breaks the seams the kerbs, areas and land share). Why: paint meshes already exist for the pit lane, never collide, and the preview draws them. Reverse: `EDGE_LINE_WIDTH_M`, `SceneSpec::edge_lines`.

## Terrain: fit the road to the ground (T-226 to T-230)

- **2026-12-16, the fit is a profile problem, solved on evenly spaced samples.** Choice: sample the natural ground (points, curves, relief, imported ground) every 2 m along the centreline, limit its grade (default 12%, forward then backward pass), then add elevation markers greedily where the monotone cubic through the markers so far strays from that profile by more than the band (default 0.5 m), plus a marker wherever two are over 100 m apart. Alternatives: a taut-string path through the band (fewest markers, but harder to close on a circuit and to pin round the user's markers); fitting every sample (hundreds of markers). Why: it reuses the same monotone cubic the road uses, so the fitted road is exactly what the fit measured, and pinned markers drop in as fixed knots. Reverse: `terrain_fit` is self-contained; remove the button.
- **2026-12-16, the band is measured from the grade-limited ground.** Where the ground is steeper than the grade limit the road cannot follow it, so the road stays within the band of the *limited* profile, not of the raw ground there. The over-grade report (T-230) names those stretches.
- **2026-12-16, fitted points are flagged `auto`.** A point the fit made is `auto: true` (saved only when true). Any edit (height, slide, link) clears it, and a refit replaces only `auto` points; the others are pinned as fixed markers and the fit works round them. "Replace all" is an explicit option for the UI to ask about. Fitted points are linked with both edges at the centre height, so camber and profile slices stay as drawn.
- **2026-12-16, "held at road level" means the land continues the road's own tangent (Matt's answer):** over the Hold distance the land keeps the road edge's cross slope (banking plus profile slope at the edge) going outward, then the offset eases to the natural ground over the Falloff. **Alternative (first built, replaced):** a level bench at the edge height. **Why:** Matt: "it should extend out even to the tangent of the road". Roads without banking give a level hold as before. Where the preview and export use it: `SeamHit.slope`, set from `Nearest.slope` in the preview and from `outward_slope` in `editor/land_export.rs`.
- **2026-12-16, hold and falloff are a per-seam shape, not a change to the blend spec (T-228).** Choice: a seam can carry a `SeamShape` (hold, falloff); the blend then uses exactly that: full height within the hold, an eased slope over the falloff, nothing past it, no widening to a gentler bank (you chose the look), and a hold and falloff of 0 are a cliff. Seams without a shape blend as before, so tracks that never fitted export the same bytes. **Alternatives:** change `BlendSpec`'s shoulder and width for the whole track (no per-marker overrides); scale the old blend. **Why:** per-marker overrides need a value per place, and the old widening would undo the user's falloff. Both the export's land (`SeamIndex::with_shapes`, `build_land_shaped`) and the 3D preview (`RoadSample::shape`, `TerrainSession::set_road_shaped`) take the same `ShapeProfile`, so they cannot drift apart. **Reverse:** `landShape` absent in a save means the plain falloff.
- **2026-12-16, the default shape and the markers' overrides.** The default (25 ft / 25 ft = 7.5 m) is saved as `landShape` and switched on by the first fit (and by nothing else). Each elevation marker may carry `holdM` / `falloffM` (blank = default); the shape between markers is eased from one marker's to the next's, wrapping on a circuit. Every seam (road, pit lane, areas) takes the shape of the nearest road station, so a marker's override reaches the areas beside it too. The old Falloff width card stays for tracks without `landShape` (the UI hides it when it is set, T-229).
- **2026-12-16, the gap fill still uses the plain settings.** Shapes act on each seam's own blend; the gap fill between two close roads (graded straight across) is unchanged, so two roads close together still grade into each other as before.
- **2026-12-16, Fit to terrain is a section of the Land terrain card, not a pop-up (T-229).** Matt asked for the band in an "auto-fit dialog on the terrain window"; the card's sections (Generated hills, Real ground) are how every other terrain setting is edited, so the band, grade, Hold and Falloff boxes and the button sit together in one section. **Alternative:** a modal dialog (more clicks, a new pattern). **Reverse:** move the section's nodes into a dialog; the bridge calls do not change.
- **2026-12-16, Hold and Falloff boxes after a fit act at once.** Before a fit they only set what the next fit will use; once fitted they set the track's default (one undo step per drag). A point's own values are under "Own land hold and falloff" in the Elevation card, greyed out until ticked.
- **2026-12-16, the edge line switch sits in the Track card beside Point-to-point.** It is a whole-track setting with no card of its own; alternatives: the Kerbs card (it is not a kerb) or a new Look card (one switch does not need one). Reverse: move `edge_lines_box` out of `layout_panel.gd`.

## Export: reversed tracks export without panicking (T-239)

- **2026-12-16, `build_land` keeps T-224's split fallback for a seam that still crosses, but a `spade` panic there becomes `LandError::SeamsCross`.** Why: on Cholla Ridge 12 segments still cross after the planar graph (rounding), so skipping them would leave seam edges missing and could let hole carving leak; the splits work, but `spade` can panic on near-coincident ones (T-239). The panic is caught (`catch_unwind`) and the export fails with an error. Alternatives: skip the segment (silent holes), count and warn. Reverse: remove `caught` in `ground::land`.
## Road mesh and materials: ground repeat hidden (T-235)

- **2026-12-16, the repeat is hidden in the images, not the shaders.** Choice: flatten the ground scans' slow blotches and soften their loudest tufts, and give the land a never-repeating colour drift as its macro. Alternatives: random rotation or hex tiling in our Godot shader (preview and Formula Libre only; AC's fixed shader would still show the grid), a longer tile (less sharp near the car). Why: images reach the export, AC, Formula Libre and the preview alike, with no format change. Reverse: drop `flatten` from `GroundMaterial::detail` and `drift` from `SurfaceTexture::LandMacro`.
- **2026-12-16, the drift is 1,024 px (about 4 m a pixel) and darkens by up to 30%.** Alternatives: 512 px (too coarse to break a 10 m repeat), the photo's larger side (slower live export). A macro multiplies the detail, so it cannot brighten; the average ground is about 15% darker than before.
## Road mesh and materials: even seams, also on the pit lane (T-237, T-238)

- **2026-12-16, a lap's seam spacing is stretched to a whole number of seams.** Choice: round the lap length over 24 m to a whole count and divide the lap evenly (1,000 m: 42 seams, 23.8 m), jitter as a quarter of the spacing, wrapping at the start line. Alternatives: keep the 24 m grid and drop or add a seam near the line (an uneven gap there, the bug); place seams by arc length from the middle of the lap (the same gap, just elsewhere). Reverse: `SeamPlan::closed` in `wear/seams.rs`.
- **2026-12-16, the pit lane's seams use the open plan from the lane's start.** Alternative: share the main road's seam stations by projection (needs pit geometry code, which #339 is changing). Reverse: pass `None` for the pit run in `road_wear_with`.

## Road mesh and materials: detail textures on the photo ground (T-241)

- **2026-12-16, the photo stays the base colour; detail is picked by its local colour through the land mask.** Choice: classify the photo's colour into four ground classes (grass, dry dirt, scrub, gravel) and give the land's four multilayer detail layers one class each, weighted by a mask made from the photo. Alternatives: a hand-painted mask (Matt would have to paint what the photo already shows), a per-pixel hue rule in the shader (preview only, AC's shader is fixed). Why: the mask and detail slots exist in AC's multilayer shader, so export, AC and the preview all show it. Reverse: drop the mask and bind one detail again.
- **2026-12-16, classes by chromaticity, weights sum to one.** Alternatives: hard thresholds on hue (visible seams), weights that do not sum to one (the unnormalised mask would brighten or darken the mix at a change). Brightness is left out of the distance, so a shaded green is still grass; near black goes to scrub. Prototype colours are guesses to tune against real photos.
- **2026-12-16, the details are neutral grey (mean 230, 60% contrast).** Alternatives: the scans' own colour (tints the photo a second time: green photo times green lawn). Same brightness as the plain grain the photo ground already used.
- **2026-12-16, the extra detail layers are half the export side and always counted in the budget.** Alternatives: full side (3 x 0.7 MB more at 1,024 px), counted only for a photo (needs the photo in `texture_bytes`, which is a function of the side alone). Why: the details tile every 10 m, so half the pixels still give a sharp tile; counting always, like the photo's macro, means a photo never changes the side an export fits at. The mask is a quarter of the macro's side (8 m a pixel at the largest), smooth when drawn.
## Drivable areas and verges: smooth area outlines (T-242)

- **2026-12-17:** Area outlines, curve-drawn areas and the land curve use `ground::smooth_curve`: quintic Hermite pieces with each point's direction and curvature taken from the parabola through it and its two neighbours (parameter steps of the square root of the chord). The curvature term is capped at 0.5 (`MAX_CURVATURE_TERM`), so a point between very unequal segments does not swing wide. **Alternatives:** a natural cubic spline through all points (C2 but global: moving one point wobbles the whole outline, and it bowed hairpin legs and broke Simplify); keeping Catmull-Rom (curvature steps at points, the reported kinks). **Why:** no step in direction or curvature, and the edit stays local. Reverse: `smooth_curve` in `ground/curve.rs`.
- **2026-12-17:** Simplify now repeats its pass until nothing more drops in one call, and its tests allow six points on a straight band (three per ramp end). A tight outline can overshoot more than the old curve, so a fixture's start anchor in `runoff_state` tests moved from 0.06 to 0.08 to keep a near-tangent outline from grazing the road edge.
## Pit lane: bridge and tunnel crossings (T-220)

- **2026-12-16, a bridge is built from beams, not from the wall code.** Choice: `pit::structure` makes boxes from rectangular cross-sections placed on the lane's own frames. Alternatives: reuse `wall_meshes` (stands on the ground probe, so on a deck it would sit on the land below; has no underside). Why: the beams carry absolute heights, so the preview and export agree and the slab has an underside. Reverse: drop `PitScene::structure`.
- **2026-12-16, files without a `bridge` setting get the standard bridge** (slab, parapets, abutments), so older pit crossings gain geometry on export. Alternative: plain deck for old files (what Matt called a thin polygon). Reverse: make `Bridge::default` all zeros.
- **2026-12-16, collision**: parapets, abutments and piers are `WALL` meshes (car stops); the slab is visual only (the lane surface above and the road below already carry collision).

## Pit lane: bridge options for the track crossing itself (T-220)

- **2026-12-17, one track-level `roadBridge` setting covers every deck of the road.** Choice: the same five sizes as a pit merge's bridge, saved once in the Track card (`roadBridge`, written only when not the default). Alternatives: one setting per crossing (needs stable crossing ids that survive edits to the layout), or reusing the pit merges' settings. Why: the decks are found from the geometry, so they appear and vanish as the road is edited. Reverse: drop `Document::road_bridge` and the Track card rows.
- **2026-12-17, a road bridge's height comes from where the terrain's embankment falls away.** Over the lower road a deck stands its full height; towards its ends the ground rises at the terrain's span grade until it meets the deck, so the slab and parapets start where the deck is 0.5 m up, and an abutment closes the high stretch (2 m or more up). Alternative: stand every part on the lower road's height (abutments as tall as the whole drop). Reverse: `DeckLane::new` in `pit/structure/road.rs`.
- **2026-12-17, a point-to-point road may now pass over itself.** The land leaves room under the decks as it does on a circuit (T-129), so the `NO_OVERPASS` refusal is gone. The preview already conformed the ground the same way.

## Pit lane: tunnel where the track crosses itself (T-192)

- **2026-12-17, the tunnel is an enclosed underpass under the bridge deck, not earth over a lowered road.** Choice: keep the bridge's deck, land and preview ground as they are, and build a roof slab and two side walls round the lower road's stretch under the deck (`pit::tunnel_beams`). Alternatives: leave the upper road on the ground and have the land hold the lowered road as an open cut with a covered stretch (the design in the checkpoint of the bridge note). Why: the land is one height per plan point and meets the road through holes, seams and ties. A roof under a road that is itself a hole would need overlapping holes, and a hole that stops at a portal leaves a land ramp across the opening, which a car would hit. The bridge geometry already handles a deck over a hole. Reverse: drop `road_tunnel` and `tunnel_beams`; nothing else depends on them.
- **2026-12-17, one card, one call.** The three tunnel rows are listed after the bridge rows and set through `set_road_bridge_field` (dispatching on the row name), so the Track card and its bridge API needed no new control. A wall thickness of 0 is "no tunnel", the same "0 leaves it out" rule as the bridge parts, and is the default, so existing tracks are unchanged.
- **2026-12-17, headroom is what is left.** The roof sits flush under the deck slab, so the clear height is the deck's height over the road less the slab and roof. A stretch with less than 4 m (`MIN_HEADROOM_M`) stays an open bridge, and a deck is only searched for tunnels when it stands the roof, slab and 4 m over the road. Alternative: a separate headroom setting that lowers the road (needs the lane to dip, so the road's elevation would move).
- **2026-12-17, the walls stand 0.5 m off the road edge and cover 2 m past the deck's edge each side.** Constants `DEFAULT_SIDE_GAP_M` and `TUNNEL_MARGIN_M`; the side room is a setting.
## Track layout: trace keeps start, grid and pits together (T-199)

- **2026-12-17, a trace rebuilds the pit lane beside the new start straight instead of keeping or dropping it.** Choice: when the old layout had a pit lane, add a freshly fitted one beside the longest straight of the new automatic start run, in the trace's own undo step, and say so in the trace message. Alternatives: keep the old lane's settings by re-anchoring them (the lane's merges and blend points were fitted to the old road, so most would not fit); move the start line to the old pit's straight (the new layout has no stations to match); leave the lane dropped (the start and the pits could then be set apart again by hand). Why: one straight for line, grid and pits is the rule everywhere else. Reverse: remove the `rebuild_pit_at_start` call in `Editor::fit_trace`.
## 3D preview: title and elevation labels read in full (T-196, T-198)

- **2026-12-17, the title falls back to the track's own name, not only "Untitled".** Choice: file name, else the track's name, else "Untitled". Alternatives: keep "Untitled" until the first save (what the tracker complained about, since a preset or a track loaded another way has a real name). Why: a named track should say so. Presets now show their name until saved. Reverse: `FileActions.file_name`.
- **2026-12-17, narrow Elevation band labels drop to the element's number rather than being cut.** Alternatives: shrink the font; widen the bands. Why: at full-lap zoom 40 px bands cannot hold "Straight", and "Straig" reads as a bug. Distance labels past the right edge are skipped.

## Dev tooling: GDScript unit runs exit with no leaks (T-111)

- **2026-12-17, the exit leak allowlist is removed rather than cleared in the engine.** Choice: fix the orphaned nodes tests and two classes left behind (`EditTable` spare header, `GlobalDialog` unused backdrop) and delete the leak entries from `expected-engine-errors.txt`, so any new orphan fails the unit run. Alternatives: free the static theme and icon caches at exit (the textures were only held by the orphaned UI, so the caches were not the cause); keep the allowlist (hides real orphans). Why: the "DPITexture and FontFile leaks" were references from orphaned controls. Reverse: re-add the two leak patterns to `expected-engine-errors.txt`.
## Export: rendered preview picture (T-197)

- **2026-12-17, `preview.png` is drawn from the exported meshes with flat surface colours, not from the textures.** Choice: a small software top-down rasteriser over the `.kn5` scene (one colour per surface key, fixed sun shading, highest surface wins). Alternatives: decode and average each texture (needs a DDS reader and the colours would hide road wear and seams at this size); render in Godot (the export CLI has no engine). Why: engine-free, deterministic, fast (about a 355 by 200 image), and always matches what was exported.
- **2026-12-17, `outline.png` stays a plain white lap line**, since Content Manager draws it over its own background.
## 3D preview: ground edits only through saved terrain points (T-181)

- **2026-12-17, the old height handle is deleted, not turned into terrain points.** Choice: remove the T-054 spike handle (GDScript node, bridge calls, session code, tests); the Land terrain card's pins are the one way to reshape the preview ground. Alternatives: make a handle drag add a terrain point (a second way to do what the pins do, and the drag's every-frame refit is what `refit(false)` existed for). Why: the handle's sculpting was neither saved nor undoable, and a terrain change threw it away. Reverse: restore `height_handle.gd` and the session methods from the commit before this slice.
- **2026-12-17, with no tool open, a click on bare 3D ground does nothing** (a drag still pans). The hint line no longer mentions placing a handle.

## Export: Blender Toolkit work packet (T-244)

- **2026-12-17, the schema is published as 0.1.1 beside an unchanged 0.1.0 under `docs/schema/stb-intermediate/`.** Choice: copy the Blender project's draft byte for byte as `0.1.0/`, and add `0.1.1/` whose changes are all optional fields (`physics.meshes`, `terrain.source`, `terrain.heightmap.format`, `areas[].resolved`) plus descriptions of the height grid axes, the closed lap and the 25 profile columns. Alternatives: edit 0.1.0 in place (breaks the Blender side's pin); jump to 0.2.0 (nothing here is breaking). Why: a pinned 0.1.0 reader still reads a 0.1.1 document. Two small loosenings are the exception and are listed in the schema README: a `custom` kerb profile and an area outline of one point (the core allows both).
- **2026-12-17, the document is written from the same build as the kn5.** Choice: `Editor::build_export_detailed` returns the road, scene and surface beside the files, and the emitter (`export/intermediate/`) reads them, plus the kn5 read back for markers and mesh names. Alternatives: re-run the pipeline for the contract (two builds could disagree); read a probe patch as the hand-built packet did. Why: the contract describes exactly what the sim loads; nothing is recomputed except the author's area outline points (placed on the road frames, as in the Cholla packet).
- **2026-12-17, the packet is built from a photo-free copy of the track.** Choice: `Editor::photo_free` drops the background photo, its field and every embedded image asset, and turns the site photo ground into `scrub`; the packet's AC zip carries no `.stbtrack`, and the packet has its own photo-free save. Alternatives: refuse to export a track that has a photo; keep other embedded assets. Why: Matt's rule is no aerial in the packet; dropping all assets is safer than guessing which are photos. The terrain heights stay (Matt: fine to keep).
- **2026-12-17, the contract is compact JSON, the height grid raw float32.** Choice: one line of JSON (about a third the size of pretty-printed), `terrain_heights_f32le.bin` row by row from the south-west node, datum already subtracted. Alternatives: pretty-printed JSON (the 25-column profiles make it huge); GeoTIFF. Why: it is machine input; `python -m json.tool` prints it for people.
- **2026-12-17, the packet folder is `<id>_blender/` and is byte-for-byte repeatable.** Choice: files sorted, zip entries stamped with the format's fixed date, the photo-free save stamped with the Unix epoch by the CLI. Why: the SHA256SUMS then change only when the track does.
- **2026-12-17, not done yet (schema gaps 5, 7, 9, 10 of `SCHEMA-GAPS-v0.1.1.md`):** tree instance positions, an `acSurfaceKey` mapping for areas, timing start offset and sector fractions, and pit lane entry, exit and bridge decks. Each is an optional field to add in 0.1.2 once the Blender side needs it.
## Walls and barriers: show the road a dragged end follows (2026-12-17)

Done when: while a wall end is dragged, the map highlights the stretch of road it follows and where the end sits on it.

- **The followed road is the drag's own search window, lit while the button is held** (T-185): the centreline 300 m either side of the end (the same reach the snapping uses, so what is lit is exactly what the end can slide to), in translucent amber with a ring at the end's place. Alternatives: highlight the whole element the end started on (it is not what the snapping follows, a window can cross elements); show it whenever a wall is selected (clutters the map outside a drag). Reverse: drop `_draw_follow` in `wall_view.gd`.
## 3D preview: ground grades like the export (T-182)

- **2026-12-17, the preview fits its ground to every road the export's land meets, as extra chains in the same fit.** Choice: `conform_to_roads` takes the main road plus other chains (the pit lane's stretches off bridge decks as roads with their width; the drivable areas' outer edges as zero-width seams at their heights, gathered by the export's own `LandSources::add_areas_beside`), sharing one blend accumulator per node so the gap fill grades between them. Alternatives: build the export's land mesh for the preview (exact, but a triangulation per edit and a different ground shape from the preview's grid); feed only the pit lane (areas would still dip). Why: the fit already grades between road stretches; adding chains is the smallest change that makes the preview match, and edits stay cheap. Reverse: pass no other chains in `TerrainPreview::take_road`.

## Pit lane: taper never overshoots the pit body (T-240, T-243)

- **2026-12-17, a taper longer than the run to the pit body is shortened at build time, not rejected, and the lane warns.** Choice: `pit::taper_limit::clamped` holds each merge's `taperM` to the track distance from the merge to the body's near end less 20 m (`MIN_BLEND_RUN_M`); the saved value is untouched and `PitWarning::TaperShortened` says the asked and used lengths and that the run to the body is the limit. Alternatives: refuse the setting in the data check (the user cannot know the run while dragging, and a body move would then invalidate saved files); clamp the saved value (loses what the user typed when they later lengthen the body); only warn (the ground gaps stay). Why: the limit depends on the body's place, so it is a build-time property, and keeping the typed value lets the taper grow back if the body moves. Reverse: drop the `clamped` call in `pit/ends.rs::parts`.
## Terrain: warn about pointed terrain points (T-215)

- **2026-12-17, warn under 100 m but keep allowing down to 10 m.** Choice: a core constant `POINTED_RADIUS_M` = 100 m and `TerrainPoint::is_pointed`; the card row and inspector show a warning, nothing is refused. Alternatives: raise `MIN_RADIUS_M` to 100 m (breaks saved tracks and the 10 m clamp that curves share); warn only in the 3D preview (the cone is seen too late). Why: the limit is advice, not a validity rule, and Cholla Ridge style tracks may want small bumps on purpose. Reverse: delete the warning label, row mark and constant.
- **2026-12-17, a new point's default radius is raised from 40 m to the 100 m limit** (`DEFAULT_RADIUS_M = POINTED_RADIUS_M`), so adding a point never warns (Matt, via the coordinator). Alternative: keep 40 m and let every new point warn (noisy). Reverse: set `DEFAULT_RADIUS_M` back to 40.0. Saved points keep their radius.
## 2026-12-17: Kerbs: preview ground meets the kerb's outer edge (T-177)

- **Choice:** each run of kerb becomes a zero-width chain along its outer edge, handed to the preview's ground fit with the pit lane and area edges (`terrain_session/kerb_chains.rs`). **Alternatives:** widen the road samples by the kerb width (the sample has one symmetric half width, so a one-sided kerb would widen the other side too); raise the fit's global shoulder (moves every edge, not just kerbs). **Why:** the export's land starts at the kerb's outer edge, and the fit already grades between several chains (T-182), so the preview agrees with it and kerbs are never buried.
## Editor: macOS menus stop crashing when opened

- **2026-12-17, menus are built once and updated in place, never freed on open.** Choice: `MenuBar.fill` keeps the same `PopupMenu` and submenu nodes, sets only changed enabled states, and refills a submenu's items only when they differ. Alternatives: turn off `prefer_global_menu` on macOS (loses the native menu bar Matt wants); refresh menus from track-change signals instead of on open (many call sites, easy to miss one). Why: the crash report shows NSMenu populating a submenu while Godot touched nodes `fill` had just freed; keeping nodes alive removes that. Reverse: restore the free-and-rebuild `fill` from the commit before this slice.

## Scenery: simple structures placed anywhere (T-047)

- **2026-12-17, four kinds: grandstand, building, gantry, wall.** Choice: `StructureKind` with those saved names as the tag for the Blender stage (and later a library category id). Alternatives: more kinds (tower, tent, billboard; left for the model library), one generic box (loses the tag's meaning). Reverse: add a variant to `StructureKind::ALL`.
- **2026-12-17, a structure is a world position, rotation and size, not baked geometry.** Choice: save `x`, `z`, `rotationDeg`, `widthM`, `depthM`, `heightM` under `structures`, and build the boxes at export and preview time, so a later library can swap the model and keep the transform. Alternatives: anchor to the road by station like walls and tree bands (a free-form track has no road to anchor to, and Matt wants anywhere on the map). Reverse: none needed; the numbers are the transform.
- **2026-12-17, plain boxes, not new mesh code.** Choice: each box is a two-section `pit::Beam`, so the existing watertight box mesher and the preview's beam drawing are reused. A grandstand is three stepped tiers, a gantry two posts and a beam, a building and a wall one box. Alternatives: a new mesh builder (more code to test for no gain).
- **2026-12-17, structures are visual only for now (no collision).** Choice: meshes are named `STRUCT_<kind>_<id>_<n>` with no physics number, so AC draws them but cars pass through; collision is a later per-structure switch, off by default as for decor. Alternatives: name them as walls so cars stop (the numbering of `NNWALLn` meshes depends on what else the export holds, which makes the tag harder to keep). Reverse: add the switch and name collision meshes as walls.
- **2026-12-17, the base sits on the lowest ground under the centre and corners, sunk 0.3 m.** Choice: `STRUCTURE_SINK_M`, so nothing floats on a slope; a structure with no ground under any point is left out of the export. Alternatives: the centre's height (floats on one side or sinks on the other).
## Scope: no LLM assistant, tree sway or tree editing in the editor (2026-12-17)

- **2026-12-17, the editor's scope no longer includes an optional LLM assistant; T-092 to T-099 (V2) are Dropped.** Choice: the AI assistant tickets (LLM harness, keychain keys, image-model connector, reference images, satellite trace, topo-map elevation, generated textures, off-track props) are cancelled in the editor. Alternatives: keep them as V2 (carries a roadmap line nobody will build soon); move them to the Blender stage (they may be covered there, as new tickets if so). Why: Matt (Dec 17) said the assistant work is potentially covered by the Blender function. The project still needs no LLM at all (the requirement that LLM use is optional stands). Reverse: set the tickets back to Backlog in the tracker.
- **2026-12-17, tree sway (T-167) and tree editing (T-168) are Dropped.** Choice: tree sway is left to the Blender stage; the current scatter and placement function is enough, so no tree areas, brushes or per-species overrides. Alternatives: build both as the scenery plan had them. Why: Matt (Dec 17). Reverse: reopen the tickets; the design stays in `scenery/PROPOSAL.md`.
- **2026-12-17, backlog cleanup: shading, material and scenery art tickets go to the Blender stage (Matt).** Dropped with reasons in the tracker: T-005, T-027 (covered by the merged texture slices), T-044, T-046, T-059, T-169 to T-173 (scenery art), T-190, T-209, T-210, T-211. Editor-core work stays: layout, pit lane, terrain, export correctness and the AC checks. Alternatives: keep them as Later (they would clutter the queue). Reverse: set the ticket back to Backlog.
## Editor: wheel drive toggle, map layers, floating Sky

- **2026-12-17, the wheel button opens the 3D preview itself if another view is showing.** Choice: pressing it from the map or Elevation switches to the preview and starts driving; leaving the preview by any route ends the drive. Alternatives: disable the button outside the preview (an icon that does nothing looks broken); leave the drive running unseen. Reverse: drop `on_view_changed` and the `show_view` call in `Main.set_driving`.
- **2026-12-17, Esc and the wheel button are the only exits.** Choice: the drive bar loses Exit and the options row loses Drive the line; the hint line names the wheel button. Alternative: keep Exit on the bar as a second route (Matt asked for it gone).
- **2026-12-17, the map layers live in a small "Layers" chip in the map's bottom-left corner, opening the existing popover upward.** Choice: a floating chip shown only with the map, labelled "Layers (N hidden)" when some are off. Alternatives: a permanent side panel of check boxes (takes map room for a rarely used control); a layers section in the tool card (the card is for the open tool). The corner is clear of the tool dock and the cards. Layers affect only the 2D map, so the chip hides in Elevation and the 3D preview. Reverse: move `layers_chip` back to a column button.
- **2026-12-17, the Sky card reuses the floating card base instead of a styled copy.** Why: it then drags, remembers its place and closes like every other card for free. Default place is the preview's top-right, left of the view column.
## Road mesh and materials: no photo road beside ours (T-219)

- **2026-12-17, repaint the photo under our road with the nearest ground beside it.** Choice: pixels under the road's width plus a 4 m margin copy the nearest uncovered pixel's smoothed colour, before the class mask is made. Alternatives: fade the photo to a library texture near the road (loses the real ground and needs a mask), blur only (the grey still bleeds), a per-kerb margin (kerb widths are not in the frames). Why: simple, O(n), keeps the photo's real colours and makes the road's edge classify as the ground beside it.

## Track layout: point-to-point tracks (T-193, timing and Time Attack)

- **2026-12-17, point-to-point boxes stand on the grid, behind the gate.** Matt's AC drive of the Aurelia hillclimb: practice never timed. AC spawns a practice car in its pit box, and the boxes sat beside the road past the start gate, on the grass (no lane), so the car started after the gate. A point-to-point road's `AC_PIT_n` now take the grid slots' places (`scene::grid_pits`, wrapping when there are more boxes than slots). Alternatives: boxes behind the grid on the road (needs more road behind the start and a second row of spawns), or a real pit lane for open roads (refused for now, see `NO_PIT_LANE`). Chosen as the smallest change that makes every session start before the gate.
- **2026-12-17, point-to-point export writes `ai/pit_lane.ai`.** The same drive: the track failed to load in Time Attack; the validator already names a missing `pit_lane.ai` as the prime suspect (unconfirmed). The file is a 5 m-spaced stretch of the racing line from behind the grid to 100 m past the gate, held to the default pit speed (`scene::ab_pit_path`, `Editor::with_open_road_pit_ai`). Alternative: a separate pit road, which needs the unsupported open-road pit lane. `ideal_line.ai` is still not written (format unknown); if Time Attack still fails, that is next.
## Export: aerial photo in the Blender packet

- **2026-12-17, the packet always carries the aerial photo (schema 0.1.3).** Choice: the packet is built from the track as it is; the photo becomes `<id>_aerial.<jpg|png|webp>` and an optional top-level `aerialPhoto` (`file`, `mediaType`, plan `centreM` [east, north], `widthM`, `heightM`, `rotationRad`) says where it lies. The photo-free copy (`Editor::photo_free`, `PHOTO_FREE_GROUND`) is gone, so a photo ground stays a photo ground, and the packet's save is `<id>.stbtrack` (was `_photofree.stbtrack`). Alternatives: a checked-by-default "Include aerial photo" option (Matt: optional, not wanted, since the photo was only left out to keep it out of the repo); a README redistribution caveat (not wanted). Reverse: reinstate `photo_free` and skip the sidecar. Why: the Blender side needs the photo to drape and to colour the ground, and the author owns the upload (`RIGHTS_NOTICE`).
- **2026-12-17, schema 0.1.3 rather than editing 0.1.2.** 0.1.2 (structures, #411) was still open when this was written, and a published schema is never edited, so the photo field is its own additive minor version after it. A 0.1.3 document passes 0.1.2 only without `aerialPhoto`.
- **2026-12-17, no real photo in the repo.** Tests build a three-byte stand-in image from a data URL; no fixture or golden holds an aerial image.
- **2026-12-17, structures are solid by default, with a per-structure switch** (the coordinator's request, replacing the earlier visual-only choice above). Choice: `Structure::collides` (default true; saves without it read as true). A solid structure exports its drawn `STRUCT_<kind>_<id>_<n>` boxes unchanged plus hidden, shadowless copies named as walls (`NNWALLn`, numbered after the walls already in the scene), so the tag meshes the Blender stage replaces stay stable and the physics meshes stay untouched. Alternatives: name the drawn box itself as a wall (its number would shift with other walls, so the tag name could not be fixed). Reverse: default `DEFAULT_COLLIDES` to false.

## Drivable areas and verges: no gap beside a raised road (T-249)

- **2026-12-17, fix the area snap, not the check and not the deck tie.** Choice: an area's outer vertex snaps onto a later outline's edge (the pit lane's cutout) within `clamp(height step / 2.0, 0.25 m, 1 m)` instead of a flat 0.25 m, and the land leaves out the snapped outlines (`ground::snapped_outlines`). Alternatives: lower the deck-edge tie beside a close seam (tried; the strip is beside the lane's ground edge, not a deck, so it changed nothing); relax the check's wall angle or probe (the check is right that a 73 degree strip beside an open edge is a step a wheel can catch, and a looser check would hide real steps); cut the whole lane out of every area wider (moves bands the user placed). Why: the cause was a threshold in the snap that left a strip too narrow for its drop; making the reach follow the drop keeps every remaining strip at 2.0 or gentler.
## Pit lane: crossing warnings say where and how to fix (T-195 T-214)

- **2026-12-17, explain the crossing in the warning rather than loosen the room rule.** Choice: keep the ramp-room check and the export refusal, and make the warning name the crossing's place round the lap, the room against the need, the bridge height that would fit, and what to move. Alternatives: steeper ramps (the 10% grade limit is a driving limit); drop the refusal (a lane without ramps cannot be built). Why: the failures were unreadable, not wrong.
- **2026-12-17, a crossing under 20 degrees warns, it does not block.** Choice: `ShallowCrossing` is advisory at `MIN_CROSSING_ANGLE_DEG` = 20. The lane still exports where its ramps fit. Alternatives: refuse shallow crossings (blocks tracks that work); 30 degrees (warns on the test fixture's usable 26 degree crossing). Reverse: change the constant.

## Export: problems show where and flag live (T-256 T-258 T-257)

- **2026-12-17, one editor check feeds both the live list and the export refusal.** Choice: `Editor::export_problems` lists a kerb that runs backwards, an area whose ends are too close, a wall that does not fit, a sector under `MIN_GATE_GAP_M`, and a point-to-point road that cannot export (a pit lane on it, ends that meet), each with its lap distance and map point. An export build failure appends the same places ("Where to look: ..."). Alternatives: put the place inside each error type (touches every error and cannot say where for a sector or the open road); a separate checker for the UI (two lists that drift). Why: the editor already has the data the export uses, so the list cannot disagree with the refusal.
- **2026-12-17, a short sector is blamed on the line that closes it.** Choice: the line at the end of the short sector gets the problem; the last sector is blamed on the last line. Why: that is the line to move, and the start line cannot be.
- **2026-12-17, the open road's problem sits at 0 m.** Choice: kind `road`, id `road`, placed at the road's start. Why: the refusal is about the whole road, not one place; the start is where the user is sent.
## Editor: dialogs fit the window and short pit warning (T-260 T-261)

- 2026-12-17: fit every global dialog to the window in `GlobalDialog.show` rather than shrinking only the Export dialog's constant. Alternatives: lower `EXPORT_DIALOG_SIZE` (fixes one dialog, one window size). Why: the same shortfall hits Preferences and any future dialog on a small window; the content already scrolls.
- 2026-12-17: warn about a pit lane much longer than its straight; do not clamp it. Alternatives: shrink the lane's body and blends to the straight. Why: the lane is the user's spec (entry, exit and body are editable) and clamping would silently overwrite their values; the warning says what to change. Threshold is 1.25 times the straight round the lane's element (`SHORT_STRAIGHT_RATIO`), above the small overshoot of a fitted lane.

## Pit lane: fit short straights and steer shallow crossings (T-195 T-214 T-263)

- 2026-12-17: a new lane on a short straight is squeezed to the room (tapers dropped, gap narrowed to as little as 1 m, tightest non-warning blends, fewer boxes) instead of falling back to a default that overran the straight. Alternatives: only warn (T-261, which stays for lanes the user stretches); shrink the body width (changes the user's spec more). Reverse: remove the squeeze branch in `PitLaneSpec::fitted`.
- 2026-12-17: the shallow-crossing warning names the 20 degree target so the user knows how far to steer.
## Scenery: place structures from the 3D view (T-251)

- **2026-12-17, pick by ray against the box, drag over the ground.** Choice: the 3D preview intersects the mouse ray with each structure's turned box, so clicking a wall or roof picks it (the ground hit alone would land behind a tall structure); a drag slides the structure over the ground under the cursor, keeping the offset of the first grab. Alternatives: pick by the footprint under the ground hit (misses tall structures seen at a slant), a Godot physics body per structure (a collider per box to build and free for a one-line maths check). Reverse: none needed; no saved data changed.
- **2026-12-17, the 3D view reports to the Structures card instead of editing.** Choice: the view emits picked, moved and tapped, wired to the same handlers as the map, so undo, merged drags and selection behave identically. Alternative: edit the session directly in the view (a second path to keep in step).

## Scenery: structures on bridges and the pit road (T-253)

- **2026-12-17, an explicit "stands on the road" switch, off by default.** Choice: each structure saves `onRoad` (a missing field reads as off). Off keeps the old rule (the lowest surface under it); on takes the highest road surface at each of its centre and corners (a bridge deck over the road, the raised pit road) and the lowest of those, less the 0.3 m sink. Alternatives: always pick the highest surface (a structure beside a road on top of a bridge would jump onto it, and old tracks would change); detect decks automatically (guesses wrong where a user wants a building under a bridge). Reverse: none needed, the field is optional.
- **2026-12-17, the preview reads the road from its frames.** Choice: `scenery::road_heights` gives each layer of road over a spot from the frames (centre height plus banking, within the road's width), for the main road and the pit lane, so the preview finds the same deck the export's collision probe does. Alternative: send the export's built probe to the preview (heavy to rebuild on every drag). The two can differ by a few centimetres where the deck's mesh is cut finer than its frames.
- **2026-12-17, no schema change.** The Blender stage reads the structure's kn5-frame position, which already holds the deck height, so `onRoad` stays in the `.stbtrack` only.

## Track layout: point-to-point hotlap challenge crash (T-193)

- **2026-12-17, try decoding and writing `data/ideal_line.ai`; fall back to "hotlap challenge unsupported on point-to-point".** Matt's AC log (Aurelia hillclimb, hotlap challenge): AC crashes in `TimeAttack::TimeAttack` -> `evaluateTimeFromTrackSpline` (`timeattack.cpp` line 91) before the session starts, after printing "RaceEngineer :: NO IDEAL LINE FOUND". `pit_lane.ai` (PR #447) did not fix it. Plan: decode the version 3 `ideal_line.ai` from Mugello, write it, time-boxed. Fallback: document Time Attack as unsupported on A-to-B tracks and say so in the Track card. Alternatives: a lap-style gate on the open road (changes the design). Reversible either way. Continuation is a fresh slice thread.
- **2026-12-17, write `data/overlays.ini` (the Time Attack checkpoints) and not `ideal_line.ai`.** Decoding Mugello (`AC1_FORMAT_NOTES.md`) showed two things: Matt's log says "IDEAL LINE FROM AI LINE", so AC already builds the ideal line from `fast_lane.ai` when `ideal_line.ai` is missing; and our exports also lack `data/overlays.ini`, the hotlap challenge's checkpoints, which a crash in `TimeAttack::TimeAttack` points at far more directly (a modding forum thread blames the same crash on a missing `overlays.ini`). Choice: every export writes three checkpoints at 0, 1/3 and 2/3 of the timed run (a lap from the timing line; start gate to finish gate on a point-to-point road), with Mugello's width, height and raise, facing the oncoming car. Alternatives: write `ideal_line.ai` as well (half its fields are guesses, and a wrong file would replace AC's own working fallback); put checkpoints on the sector lines (Mugello's are not on its sectors, and a lap with one sector would get one checkpoint). The validator's Time Attack check now names a missing `overlays.ini` instead of `ideal_line.ai` (still a warning until Matt's drive confirms). Fallback if hotlap challenge still crashes: mark it unsupported on point-to-point tracks. Reverse: drop the file from `export/files/session.rs`.

## Export: racing-line g-loads for Blender

- 2026-12-17: g-loads are written as parallel arrays in the contract JSON (`racingLine`, schema 0.1.4), one entry per evenly spaced AI point, with one `spacingM` instead of an `s` per point, g rounded to 0.001. Alternatives: per-point objects (about 3x larger), a binary sidecar (extra file and checksum for little saving), values on the centreline samples (uneven spacing, line is offset from the centre). Longitudinal g is signed (accel minus brake) from the same loads that drive road wear.
- **2026-12-17, write `data/ideal_line.ai` after all (supersedes "not `ideal_line.ai`" above).** Matt's AC tests: `overlays.ini` alone still crashed; our closed test circuit crashed the same way without an ideal line ("NO IDEAL LINE FOUND", line 91), so Time Attack needs it on every track; a hand-made version 3 file over the whole hillclimb loaded but crashed further on (line 174); trimmed to start gate to finish gate with Mugello's sentinel first and last records, **hotlap challenge loaded on Aurelia**. Choice: every export writes it from the fast lane's own points (`acdata::racing_line_points`), cut by `ideal_stretch` to start at the first checkpoint and, on an open road, end at the finish gate; lap time in the header is the sum of the steps at their speeds. Alternatives: a fourth checkpoint on the finish gate (variant B, not needed once A loaded); leave `fast_lane.ai`'s whole run (crashes). The validator's time-attack check now gives errors for a missing `ideal_line.ai` or `overlays.ini` (the reversal noted in the 2026-12-15 "warnings, not errors" entry); `pit_lane.ai` stays a warning.

## Track layout: corner radius down to one foot

- **2026-12-18, "1 foot" means the inside-edge radius (Matt's pick of three).** The tightest corner has a one foot inside edge: centreline radius is half the width plus 0.3048 m. Alternatives: a one foot centreline radius (folds the inside edge on any road 5 m or wider) or a width-dependent minimum. Why: the road stays valid for the mesh and AC export.
- **2026-12-18, extend `tightness` past 1 instead of remapping 0 to 1.** Saved hairpins keep their radius and geometry; only values above 1 are new. Older builds clamp those to the hairpin. The old fold limit (1.5 half widths) still applies up to tightness 1, so saved corners build as before; above 1 the limit is the one foot inside edge. Cost: the slider jumps in effective radius when dragged across the hairpin on roads over about 4 m wide.
## Terrain: ground colour and tarmac ground

- **2026-12-18, tarmac is a ground material, not a new area kind.** Choice: `GroundMaterial::Tarmac` in the Terrain card's Ground material picker (the library's asphalt texture), for parking-lot or paved-site tracks where the whole land is paved. Alternatives: use the existing `Asphalt runoff` area kind (it is a drawn area, not the global land, and its laps do not count); a new `SurfaceKind` (shows in the area editor's list for no use there). Why: Matt asked for it with the terrain global view, and the land is what a parking lot track is made of. Reverse: drop the variant; saves naming it fall back to lawn.
- **2026-12-18, a tarmac land grips like the road and counts for laps.** Choice: a new export surface `Surface::Tarmac` (key `TARMAC`, last in `Surface::ALL`) with the road's `surfaces.ini` values and the grass land's material, so the land looks like the chosen ground and drives like the road. Alternatives: name the land `ROAD` (merges with the road's meshes and sector counts, and the road material would replace the land's layers); keep `GRASS` (a car on tarmac would slow to grass grip). Why: only the mesh name picks physics in AC, and the look comes from the material, so the two can be chosen apart.
- **2026-12-18, the ground colour tints the material's detail to a picked average colour.** Choice: `groundColour` (`rrggbb`, saved only when picked) is the average colour the material's own detail is moved to (`tint_to`, as the lawn already is), so the texture's grain stays; a `GroundLook` (material plus colour) replaces the bare material in the texture cache and preview. Alternatives: multiply a flat colour over the texture (loses the colour of the scan, muddy on dark tarmac); a per-vertex colour (not in AC's material model). The site photo ignores it (it brings its own). Reverse: drop the field; saves keep it as an unknown field.
- **2026-12-18, the picker applies when its popup closes.** Choice: one edit and one texture rebuild per pick, merged as one undo step. Alternative: apply while dragging (rebuilds every texture each tick).
- **2026-12-18, one branch, one PR for both features.** The thread's push is limited to its own branch, so the two commits (tarmac, then colour) share one PR instead of a stack.
## Track layout: group global settings into sections

- 2026-12-18: Split the Track panel's bridge/tunnel list into a Bridge section and a Tunnel section (by the `tunnel` name prefix in the GDScript panel) and put the all-widths row under a Track width section, each under a divider. Alternatives: split the lists in the Rust extension (more code across the bridge for a layout concern). Why: pure presentation, the setter and undo stay unchanged.

## Tracker and requirements: merge Track Polish (Blender stage)

- 2026-12-18: merged the Track Polish requirements doc and tracker into the STB doc and tracker (Matt's request). Choice: prefix instead of renumbering the STB side. Track Polish tickets became TP-n, its requirements TP-FR-n and TP-NFR-n, its milestones TP-M1 to TP-M6; STBG-n kept as is. Alternatives: renumber Track Polish into the next free T-nnn (breaks every PR, commit and note in stb-blender_plus that cites the old ids), or keep two trackers. Why: both sides used T-n, FR-n and NFR-n for different things, and a prefix keeps all existing citations traceable. The originals are untouched.
## 2026-12-18: Export: Track Polish merged into the repository

- **Track Polish lives in `blender_plus/`, merged with a subtree merge that keeps its 604 commits.** Alternatives: copy the files without history; keep a second repository and a submodule. Why: Matt asked to deprecate the old repository, and the history holds the reasons behind its code. Reverse: remove the folder (the old repository is not archived).
- **One path-scoped workflow, `blender-plus.yml`, whose jobs are skipped unless the `blender` area changed.** Alternatives: put the jobs in `ci.yml` (the legacy web workflow); `paths:` filters on the workflow (required checks would stay pending). Why: it follows the web workflow's pattern, so a skipped job still satisfies required checks. The `blender` gate was added to `check-all.sh` the same way.
- **The editor's direct AC export stays as a quick export and as the fallback when Blender is missing** (TP-146). Alternative: replace it so File > Export always runs Blender. Why: tests, CI and users without Blender still need a path; Matt's flow describes the polished path.
- **The schema has one home, `docs/schema/`; the copy in `blender_plus/contract/` goes away in TP-140.** Why: two copies drift; the old "never edit the schema here" rule existed only because of the repository split, so hard rules 1, 2 and 7 were reworded.
- **The whole stack is one PR on the session's branch**, not a stack, because pushes are limited to that branch. Reverse: none needed; the history import is its own commit.

## Export: polished export dialog (TP-141)

- **2026-12-18: a separate File > Polished export... dialog with a stand-in runner, not a change to the existing Export to target list.** Alternatives: add kn5 and stbg as export targets; extend the export settings card. Why: the polished flow picks formats (one or both) and runs several stages, unlike the one-shot targets, and the stand-in runner lets the UI land before TP-142 to TP-145. Reverse: delete the dialog and menu item.
- **2026-12-18: the preview exe (STBG-23) box is shown disabled.** Why: reserves the hook without implying it works.
## 2026-12-18: Export: one schema copy and one set of chore scripts

- **`contract/PIN.json` now points at `docs/schema/stb-intermediate/0.1.4/schema.json` (relative path) and keeps its hash check; `blender_plus/contract/schema/` is deleted.** Alternatives: keep a copy and add a CI diff; symlink. Why: a symlink breaks on Windows checkouts; the hash pin already catches edits. `docs/schema/` joined the `blender` CI area so a schema change runs the Blender gates.
- **Removed from `blender_plus`: `scripts/{context,slice,pr}.sh`, the PR, note, layout and GitHub chores (`stb_plus.chores`), their tests and the `ship-pr` and `review-merge` skills.** Kept: `deliver.sh`, the delivery and record chores and `slice-check` (the delivery script needs the slug), `scripts/check-all.sh` (the `blender` gate runs it). Alternative: port the root scripts into `stb_plus`. Why: the root scripts are the tested, newer ones.
- **Fixtures not regenerated.** The fixtures predate nothing in the schema (0.1.4 unchanged), so `stb-export` re-runs would only churn binaries. Alternative: regenerate now.
## 2026-12-18: Matt's decisions on the Track Polish and Godot-native open items

- **TP-13 (schema gap proposals upstream): deleted.** Kept as Dropped in the tracker.
- **TP-73 (intermediate documents for the Aurelia fixtures): resolved by Matt.** The detail was not given; the ticket is unblocked and the intended go or no-go is to be checked before it starts.
- **TP-9 (GitHub rulesets for main): retain the current stb ruleset, change nothing.** Dropped.
- **TP-11 (Formula Libre compatibility profile): up to us completely.** We are designing Formula Libre, so what it reads is ours to define. This new effort designs all of it with Godot 4.8 as the platform. The authoring tool itself stays on its pinned Godot 4.7 until a separate decision.
- **TP-22 (polished Cholla load test): resolved for AC.** Formula Libre does not exist yet, so there is no load test there. Done.
- **STBG-3 (Godot target open decisions):** 1. Dynamic time of day, not baked lighting. 2. Largest track size and float precision stays open and gets its own discussion thread. 3. Native add-on code stays in Rust until we must work with C++.
- **STBG-3 item 2, decided later on 2026-12-18: stock float32 Godot, no double build** (Matt: "float32 it is"). The design proposed alongside it is recorded as a proposal Matt did not object to: a 25 km extent limit; f64 coordinates in authoring and `.stbg`; chunk-local float32 meshes; distance along the track for lap data; and a world-origin interface so origin shifting can be added later. Still open: the lap length cap (about 100 km suggested) and how Formula Libre physics stores positions.
- **Reverse:** any of these can be changed by Matt at any time; none has code behind it yet.

## 2026-12-18: Godot version for the preview player (STBG-23, STBG-24)

- **Matt chose Godot 4.8 for the preview player** (the optional preview exe built on the .stbg export, and its camera system). The editor stays on 4.7.2 for now.
- **Effect:** the camera code shared between the editor and the preview player has to run on both 4.7.2 and 4.8, so it must avoid APIs that differ between them, and CI should exercise it on both.
- **Reverse:** none needed; moving the editor to 4.8 later removes the dual-version constraint.

## Export: polished export writes the Blender packet (TP-142)

- **2026-12-18: the packet stage is a subclass of the stand-in runner that reuses `start_blender_export`, polled on the main loop timer.** Alternatives: drive the Export panel (it exports to its own folder, not the dialog's); a Timer node. Why: the dialog's folder must be honoured, and a RefCounted runner with `finished` keeps the dialog unchanged. Reverse: restore `PolishRunner` in `main.gd`.
- **2026-12-18: the polished export uses the export panel's current track id for the packet name.** Why: the dialog has no id field; the id is already validated there.
