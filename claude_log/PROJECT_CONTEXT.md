# Project context (read this first)

_Last updated: 2026-12-15 (background export, T-051). Update the Status and Changelog sections whenever things change._

## Goal

A standalone **track authoring tool for Formula Libre**. Always say "Formula Libre", never "AJ" or "AJ's sim".

- Formula Libre is a custom Godot-engine sim that loads **AC1 (Assetto Corsa) content**.
- Exports must also work in **Assetto Corsa itself**.
- The tool is intended to become Formula Libre's official track tool and eventually be released widely to modders.
- Reference: the Mugello track (`mugello.zip` in the project files).

## Architecture (decided)

- Standalone **Godot 4.7** app with a **Rust core** via godot-rust (gdext). Rust crates in `crates/`: `stb-core` (engine-free geometry, meshes, AC1 writers for `.kn5`, `.ai`, `.ini`, DDS), `stb-cli` (`stb-export`). `stb-godot` is the thin gdext bridge: engine-free logic in plain Rust modules (unit tested), with `lib.rs` only converting types. The Godot project is in `godot/`.
- No browser build, no ksEditor or other external tools. LLM use is entirely optional. Procedural generation works offline.
- Workflow Matt wants: start in the **top-down element editor** ported from the legacy web app (VIZ-12), **elevation mode second**, and every edit goes **live through the pipeline**.
- We author our own **track and environment shaders** for Formula Libre to adopt.
- The legacy TypeScript web app (repo root: `src/`, Vite) stays as the reference until milestone M3 reaches parity. Its module map is in the root `README.md`. Saves are `.stbtrack` files (envelope versioned, presets in `presets/tracks/`).

## Key links

This repo is public, so the private links (requirements doc, tracker, architecture decision, dev environment checklist) are kept in the project's private files, not here. Ask Matt if you need them.

- AC1 format notes: [`AC1_FORMAT_NOTES.md`](AC1_FORMAT_NOTES.md). This repo copy is now the source of truth; the project file `notes/ac1-format-notes.md` is the original.
- Generic standards: project file `standards/DEV-STANDARDS.md` (add generically useful practices there, plus a changelog line)
- Crate docs and commands: [`crates/README.md`](../crates/README.md)

Requirement ids (TRK, VIZ, PREF, NFR) come from the requirements doc; cite them in code and PRs.

## Engineering standards

- Unit tests for **every function**. CI enforces 100% function coverage and 90% line coverage (`cargo llvm-cov`); the web side has a 90% gate on `src/core`.
- Comment well: doc comments on every public item (`missing_docs` denied) and step-by-step comments inside functions (NFR-13). Use interfaces/traits at boundaries. **No hard-coded values**: use named constants or config.
- Memory safety: no `unsafe` outside the Godot binding; watch for leaks, especially in Godot-side objects.
- GDScript: every script function has a unit test in `godot/tests/unit/test_*.gd`, run by the headless runner `godot/tests/run_tests.gd` in the Godot CI job (NFR-10). A smoke test (`godot/tests/smoke.gd`) drives the real UI end to end. UI values (defaults, ranges, ids) come from the extension, never copied into GDScript (NFR-18).
- Strict lint: functions under 50 lines, files at most 250 code lines (NFR-11), clippy pedantic, `cargo fmt`. Local gate: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `scripts/check-rust-file-size.sh`.
- Pinned toolchain: Rust 1.97.0 (`rust-toolchain.toml`), Node via `.nvmrc`.
- Small **stacked PRs** titled like `M2 3/8: <what>`, each with "Merge after #N" in the body.
- Do a **bug review before handoff** of a PR.
- **Merge commits** (no squash or rebase); branches auto-delete on merge.
- PR bodies start with the attribution lines required by the project instructions.

## Process

- A separate **on-demand reviewer thread** reviews PRs and merges them in sequence, with Matt's approval.
- **Model casting**: Sonnet 5.5 by default (docs, UI wiring on set patterns, tests against clear specs, CI, setup). Opus 5.5 for core and format work (kn5 and AI writers, Rust/Godot architecture, mesh/terrain generation, live regeneration) and for reviews. **Never Fable.**
- **Machines**: AC testing happens supervised on Matt's own machines, coordinated with him. **Never use any of his machines without asking.** Machine specifics live in the private project files, not in this public repo.
- Test builds: every CI run uploads `stb-export` for Linux, Windows and macOS as artifacts.

## Status (2026-12-15)

- **M2 merged** (PRs #4 to #11): Rust workspace and CI, kn5 reader/writer, oval centreline and ribbon meshes, track kn5 with markers, DDS encoder and procedural textures, AC data files and AI line, whole-track export, `stb-export oval` command.
- The flat oval **drives in AC** in Practice and Race, with grip, grass, timing, map marker and AI working.
- **PR #12** (Godot app, merge first): Godot 4.7.2 shell with oval settings, live preview and export; per-OS runnable bundles from CI; GDScript unit-test runner. Its oval UI is temporary and is replaced by the editor screen.
- **PR #14** (merge after #12): `stb-core::layout` ports the legacy element geometry (straights, corners, chicanes, close loop); it matches the TS geometry within 1e-6 m on all reference tracks (`crates/stb-core/tests/layout_reference.rs`, fixture refreshed by the vitest file snapshot `src/core/geometry/rust-reference.test.ts`). Loads `.stbtrack` files and presets. `stb-export layout --file x.stbtrack` exports a closed layout: the start goes on the straightest stretch (needs about 170 m of straight with the default grid and pits) and the grass narrows for tight turns.
- **Top-down editor screen (VIZ-12) merged** (#15, #17, #22): the Godot app's main view is the element editor. It has an element list, + buttons on the map, attributes built from `stb-core::editor` field descriptions, close loop, track rotation, undo/redo, presets, `.stbtrack` open/save (web-compatible, keeps racing-line data), and export with optional live re-export. Map: drag or two-finger scroll pans, wheel or pinch zooms, Shift+scroll, Alt+drag or Q/E turns the view, F fits, R puts north up. The camera is in `godot/ui/map_camera.gd` and the drawing helpers in `track_painter.gd`; `track_view.gd` has a `_draw_overlays()` hook for the racing line. Follow-ups: a visual polish pass and the racing-line port run in their own threads; refusing out-of-range `set_field` values; the controls hint clips on narrow windows. Choices made are in [`DECISIONS.md`](DECISIONS.md).
- **AC1 export validator** (PRs #16, #18, #19 and the CI PR): `crates/stb-validate`, the `stb-validate <track_dir>` command, re-reads an export with our own parsers. Checks: structure vs the Mugello reference, ini/json, kn5 read-back, the 65,535-vertex limit, DDS/PNG textures, surfaces and collision mesh names, marker presence and placement, the AI lines (closed, length vs ui_track.json, pit lane joins), and Time Attack prerequisites (warnings only). Mugello passes with one warning (built-in surfaces). The CI job **AC1 export validator** exports the oval in both directions, the closed square layout and every preset that exports, validates them with annotations and a summary table, and requires 6 deliberately broken copies to fail. Checks are pluggable (the `Check` trait); `--external ID=PROGRAM` runs any loader that prints `error:`/`warning:` lines, which is how Formula Libre's headless loader can join later. The Mugello golden test is ignored by default (`STB_MUGELLO_DIR`).
- **Racing line port** (#25, #28 and Racing line 3/3): `stb-core::line` ports the legacy widest-arc generator (entry/apex/exit control points, corner complexes, chicanes, minimum-curvature solve) and matches the TS line to about 1e-11 m (`crates/stb-core/tests/line_reference.rs`, fixture from `src/core/line/rust-reference.test.ts`). Line edits live in the editor model and `.stbtrack` files (web-compatible `lineEdits`/`addedPoints`); `ai/fast_lane.ai` follows the racing line; `Editor::build_export` is the one export sequence for the CLI and the app. In the Godot editor the line is drawn in red over the map, and the "Racing line" card turns on point editing: drag, add (entry, apex or exit), remove, reset. Choices are in [`DECISIONS.md`](DECISIONS.md).
- **Visual checks** (T-060): the CI job "Visual checks (Godot renders)" draws the exported oval and square circuit (top and isometric) from their `.kn5` files, plus two editor screenshots, in Godot's Compatibility renderer under xvfb, and compares them with `godot/tests/golden/` (see `crates/README.md`, "Visual checks"). Diffs upload as the `visual-checks` artifact. Choices in [`DECISIONS.md`](DECISIONS.md).
- **Gizmo3D and Terrain3D spike (T-054, Spike PRs 1/3 to 3/3)**: both addons were tried on Godot 4.7.2 and **replaced** by our own code. Both are MIT, but neither fits a Rust-owned model whose viewport shows the export meshes ([write-up](spikes/T-054-gizmo-terrain.md)). New: `stb-core::terrain` (heightfield, brushes, conform-to-road, raycast, kn5 tiles with incremental rebuild), `stb-core::handle` (axis and ring drags for height and camber handles), and a **3D preview** behind a Map / 3D preview switch (`godot/ui/preview3d/`, `TerrainPreview` in `stb-godot/src/terrain_api.rs`). There you click the ground to place a handle and drag it to raise or lower terrain that always meets the road. Terrain edits there still have no undo and are not saved (the road now follows elevation; see below).
- **Road profile and elevation design approved** (2026-12-15): profile slices plus edge elevation points blended into one `RoadSurface` in the core. Build order: Elevation slice, then Road profile. See [`designs/road-profile-elevation.md`](designs/road-profile-elevation.md).
- **Elevation (T-018, PRs #51, #53, #56, #59)**: elevation points on the road edges (`stb-core::surface`: `RoadSurface`, PCHIP baseline, banking by shear) saved as `elevationPoints` in `.stbtrack`. Export lifts the road, AI line, grid, pit and timing objects and terrain onto the heights; `ui_track.json` gives the 3D length. New `road-shape` validator warnings (grade over 20%, crests under 60 m radius, twist over 1%/m, pit crossover clearance under 4.5 m); CI exports a hilly fixture that must pass. In the app, "Edit points" in the Elevation card opens the 3D preview, which now draws the real lifted road: drag edge knobs to raise or bank, drag the arrow to slide, add on the road, Delete removes; live drags redraw only the changed ground tiles; the card has heights, link toggle, grades and a long-section strip. Still to do: a supervised AC drive of a hilly export. Choices in [`decisions/elevation.md`](decisions/elevation.md). The road profile slice followed (below).
- **Road profile (PRs #63, #64, #65, #67)**: profile slices across the road (`stb-core::surface::{profile, blend, cross}`, `editor::profile*`) with presets (flat, crowned, camber left/right), a pivot (centre or either edge) and an editable curve; the road blends between slices along the lap (25 PCHIP columns) on top of the elevation baseline, and a default profile covers tracks with no slices. Saved as `profileSlices` and `defaultProfile` in `.stbtrack`. Export uses finer road columns (0.75 m) and smooth normals when the road is not flat, and drivable areas start from the profiled edge; CI exports a crowned and cambered fixture that must pass `stb-validate`. In the app, the "Road profile" card turns on slice editing on the 2D map: numbered bars across the road (drag to slide, "Add slice" then click, Delete removes), the road shaded by its fall, and an inspector with presets, pivot and a curve editor (add, drag and remove points); the 3D preview draws the blended road. Still to do: a supervised AC drive of a profiled export; Copy/Paste/Duplicate ahead buttons from the mockup were left out. Choices in [`decisions/road-profile.md`](decisions/road-profile.md).
- **Off-track ground model design approved** (2026-12-15): drivable off-track areas (boundary curves from track to track, default heights from the elevation baseline) and land terrain points (summed bumps), computed after the road. Build order: Drivable areas, then Land terrain. See [`designs/ground-model.md`](designs/ground-model.md).
- **Pit lane authoring (T-039, concept A, PRs #50, #52, #55, #57)**: a pit lane is its own element chain (`stb-core::pit`) beside the track, with entry and exit merges you drag along either side, a merge width of their own, blend control points you add and remove like the racing line, and a body of any elements, length and width. The editor's "Pit lane" card and inspector (`godot/ui/pit_*.gd`) edit it; it saves in `.stbtrack`. Export writes it as a `PIT` road (`IS_PITLANE=1`) on the road's heights, puts the `AC_PIT` boxes on the lane, and writes `ai/pit_lane.ai`; `stb-validate` passes. Still to do: a supervised AC check that cars use the pits, crossing over or under the track (needs the 3D work), and reversing a track with a pit lane. Choices in [`DECISIONS.md`](DECISIONS.md).
- **Drivable off-track areas, core and export (Ground G 1/5 to 3/5)**: `stb-core::ground` models areas (asphalt runoff, gravel, grass, sand) anchored to the track by stations, with a Catmull-Rom boundary, default heights carried out from the elevation baseline, one constrained Delaunay triangulation of every area (`spade`; overlaps are layers, top wins) and a membrane solve for the inside. Saved as `runoffAreas`; exported as `RUNOFF`, `GRAVEL`, `SAND` and `GRASS` meshes with their own `surfaces.ini` entries, and the grass bands give way to them. Map editing and the 3D preview (G 4/5, 5/5): a Drivable areas card (layers, add with a surface then click the map, Up/Down, Edit on map, Add point), the map fills areas by surface and drags anchors and points, the area inspector shows a point's place, default height, out-from-edge and height offset; the 3D preview draws the areas' ground and has knobs to raise or lower points. Choices in [`decisions/ground-model.md`](decisions/ground-model.md). Still to do: a supervised AC drive of the area surfaces.
- **Land terrain (PRs #73, #74, #75, #76)**: terrain points (`stb-core::ground::landform`: position, height, radius; the natural ground is a 0 m plane plus their `1 - smoothstep(d/r)` bumps), saved as `terrainPoints` in `.stbtrack` with undo. Export builds the land as one constrained Delaunay triangulation (`ground::land`) round the road, pit lane and areas, out to 100 m, on a 4 m grid. Its seams reuse the neighbouring meshes' own vertices, so it meets them exactly; it holds the seam height for 2 m, then blends to the natural ground over 20 m. Land replaces the grass bands in every editor export (`stb-export oval` keeps its bands). In the app, the "Land terrain" card edits points on the map (dots with radius rings, drag to move, Add point then click, Delete removes) with a height and radius inspector; the 3D preview's ground follows them. `stb-validate` has a new **`ground-gaps`** error (ground past an open mesh edge at another height, 5 cm to 1 m); `main`'s old grass-band runoff export had 323 such gaps, every fixture and Mugello now pass. CI exports a `terrain-circuit` fixture. Decision for Matt: with no terrain points the land is flat at 0 m, so a raised road sits on an embankment. Still to do: a supervised AC drive; retire the T-054 brush handle in the 3D preview. Choices in [`decisions/land-terrain.md`](decisions/land-terrain.md).
- **Auto-close (T-014, Auto-close 1/3 to 3/3)**: any open layout closes into a circuit: `layout::closing_elements` appends a corner, a straight and a corner (or fewer) solved against the real corner elements, led by a straight when the track has no room for the start grid; `Editor::auto_close` does it as one undo step. The Track card has an "Auto-close" button, and `stb-export layout --auto-close` does the same; CI exports and validates all 7 presets auto-closed. Choices in [`decisions/auto-close.md`](decisions/auto-close.md).
- **Background photo and two-point scale (T-015, Photo 1/3 to 3/3)**: the web app's background photo (TRK-13) is ported: `stb-core::photo` (placement maths, data URL images with the web app's asset ids) and `editor::photo` (saved as the web app's `background` field and `assets`, so files move between the apps; the image is shared between undo snapshots). In the app, the Background photo card adds, replaces, shows or hides, locks and fades the photo; Edit on map shows its frame with move, turn and scale handles; Set scale from two points scales it about the first of two marked features so they are the typed distance apart. Choices in [`decisions/photo.md`](decisions/photo.md).
- **Track id rule (T-069, Track id 1/3 to 3/3)**: `stb-core::naming` holds AC's folder rule (a-z, 0-9 and _; track id at most 32 characters, layout name at most 15). Every export refuses an id that breaks it and suggests the nearest valid one; `stb-validate` warns with the same rule; the app's Export card flags a bad id as you type, offers a one-click fix and keeps Export off until it is fixed. Choices in [`decisions/track-id.md`](decisions/track-id.md).
- **Background export (T-051, Live export 1/3 to 3/3)**: "Export track" and "Re-export after each change" build and write on a background thread (`stb-godot/src/worker.rs`, a latest-wins worker: one thread, one waiting slot, only the newest result reported), so the editor keeps running while a track exports; the job is a snapshot of the editor without its undo history (`Editor::export_snapshot`). The Export card shows "Exporting...", "Exported at" or "Export failed at". Choices in [`decisions/live-export.md`](decisions/live-export.md).
- **Open follow-ups**:
  - **Time Attack crashes** in `evaluateTimeFromTrackSpline`. Suspects: a missing `ai/pit_lane.ai` (now written when the track has a pit lane; recheck in AC), or a missing `data/ideal_line.ai` (a different, version 3 format).
  - **`data/ideal_line.ai`** is not written yet. `ai/pit_lane.ai` is written only for tracks with a pit lane.
  - Racing line points past a closed circuit's start line are hidden and fixed (as in the web app); wrapping them onto the lap is a generator change.
  - The presets are still open sections; they export with auto-close (CI uses `--auto-close`). Auto-close does not check whether the closing path crosses the track.
  - `godot --headless --import` aborts on exit with the extension loaded (CI works around it; see `crates/README.md`).
## Open questions

- CI access to Formula Libre's headless AC1 loader. When it exists, add it with `stb-validate --external formula-libre=<loader>` in `scripts/validate-exports.sh`.
- The validator handles single-layout tracks only. Multi-layout tracks keep `ui/<layout>/ui_track.json`, `models_<layout>.ini` and `<layout>/data` and `<layout>/ai`. Add that before pointing it at third-party tracks.
- Which surfaces AC (and Formula Libre) define built in. The validator assumes ROAD, GRASS, KERB, SAND, WALL from memory (Mugello uses ROAD and WALL meshes with no section).
- Time Attack crash cause and the `pit_lane.ai` format details. The fast lane's trailing block is decoded (a spatial grid: header, bounding box, cell size 10, then per cell a count and point indices) and is not needed: AC drives without it.

## Changelog

- 2026-12-15: Created the log from the project's state after M2.
- 2026-12-15: Review fixes: removed private links and machine specifics (public repo), dropped guessed PR numbers.
- 2026-12-15: Status after PRs #12 and #14; editor draft branch, GDScript test rule, open follow-ups (Time Attack, pit_lane.ai, preset export).
- 2026-12-15: AC1 export validator slice (`stb-validate`, CI job, Mugello golden test).
- 2026-12-15: Editor screen PRs (#15 and its follow-up); GDScript tests live in `godot/tests/unit/`, one file per script.
- 2026-12-15: Editor slice merged (#15, #17, #22); status and follow-ups updated.
- 2026-12-15: Editor UI restyled (PR #23): "Calm Cards" theme in `godot/ui/editor_theme.gd`, left column for whole-track panels, right inspector for the selected element. Mockups are in the project files (`mockups/ui-polish/`).
- 2026-12-15: Racing line port (#25, #28, Racing line 3/3): status, follow-ups (ideal_line.ai, points past a closed lap's start).
- 2026-12-15: AC track-building guide folded into `AC1_FORMAT_NOTES.md` (new "Rules from the AC track guide" section) and five new validator warnings.
- 2026-12-15: Automated visual checks in CI (T-060): `Kn5Scene`, `godot/visual/`, goldens, `scripts/visual-check.sh`.
- 2026-12-15: Gizmo3D and Terrain3D spike (T-054): both replaced by core code, 3D preview added; write-up in `spikes/`.
- 2026-12-15: Road profile and elevation design approved; write-up in `designs/`.
- 2026-12-15: Off-track ground model design approved; write-up in `designs/`, choices in `decisions/ground-model.md`.
- 2026-12-15: Pit lane authoring slice merged (#50, #52, #55, #57): status, follow-ups, decisions.
- 2026-12-15: Elevation slice merged (#51, #53, #56, #59): status, decisions in `decisions/elevation.md`.
- 2026-12-15: Drivable off-track areas, core and export (Ground G 1/5 to 3/5).
- 2026-12-15: Road profile slice merged (#63, #64, #65, #67): status, decisions in `decisions/road-profile.md`.
- 2026-12-15: Drivable areas map editing and 3D preview (Ground G 4/5 and 5/5).
- 2026-12-15: Land terrain slice merged (#73 to #76): status, `ground-gaps` validator check, decisions in `decisions/land-terrain.md`.
- 2026-12-15: Auto-close slice (T-014): status, follow-ups, decisions in `decisions/auto-close.md`.
- 2026-12-15: Background photo and two-point scale (T-015, Photo 1/3 to 3/3); decisions in `decisions/photo.md`.
- 2026-12-15: Track id rule (T-069): status, decisions in `decisions/track-id.md`.
- 2026-12-15: Background export (T-051): status, decisions in `decisions/live-export.md`.
