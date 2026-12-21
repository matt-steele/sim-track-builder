# Codebase guide

For an engineer new to Sim Track Builder (STB). After reading this you can build the project, run its
tests, find where a feature lives, and follow a track from the editor to the files a simulator loads.
This page is a map; the rules for changing code are in the root [`CLAUDE.md`](../CLAUDE.md), and the
project's living context is in [`claude_log/archive/`](../claude_log/archive/) (query it with `scripts/context.sh <word>`).

## 1. What it is

STB is a desktop tool that authors tracks for **Formula Libre** (a Godot-based sim that loads AC1
content) and **Assetto Corsa 1 (AC)**. It is a Godot 4.8 app with a Rust core:

```text
godot/ (GDScript UI)  --gdext-->  crates/stb-godot  -->  crates/stb-core (engine-free)  -->  files
```

The editor builds all geometry. Blender only polishes (TP-FR-45). The intended flow is
**Editor -> Blender polish scene -> AC package (`.kn5`) and `.stbg`**. See section 5 for what is wired today.

The legacy TypeScript web app (`src/`, `e2e/`, `public/`, Vite) is the reference until milestone M3 reaches
parity. Its own module map is in the root [`README.md`](../README.md). New work goes in Rust and Godot.

## 2. Build, run and test

Toolchains are pinned: Rust in `rust-toolchain.toml`, Godot in `scripts/godot/pins.env`, Node in `.nvmrc`,
Python for `blender_plus/` in its `.python-version`.

| I want to | Command |
| --- | --- |
| Build and unit test the Rust workspace | `cargo build` and `cargo test --workspace` |
| Export a track from the command line | `cargo run -p stb-cli -- oval --out ./tracks --id my_oval` (see [`crates/README.md`](../crates/README.md)) |
| Build the Godot extension | `scripts/build-godot.sh [debug\|release]` (copies the library to `godot/bin/`) |
| Fetch the pinned Godot | `scripts/fetch-godot.sh [platform] [dest_dir]` (prints the binary's path) |
| Run the editor | build the extension, then open `godot/` with the pinned Godot |
| Run the Godot smoke and unit tests | `scripts/run-godot-tests.sh <godot> smoke <out>` and `... <godot> unit` |
| Run every CI gate before pushing | `scripts/check-all.sh` (`--fast` while iterating, `--list` shows the gates) |
| See why CI is red | `scripts/ci-failures.sh <pr>` |

Run the pinned Godot only after `scripts/build-godot.sh`, or `stb.gdextension` has no library to load.

### The CI gates

`scripts/lib/gates.sh` is the one list. CI (`.github/workflows/`) and `check-all.sh` run the same commands.

| Gate | What it checks |
| --- | --- |
| `fmt`, `clippy` | `cargo fmt --all --check`; clippy pedantic with warnings denied |
| `file-size` | Rust files have at most 250 code lines (`scripts/check-rust-file-size.sh`) |
| `scripts` | shellcheck and the shell tests (`scripts/lint-scripts.sh`, `scripts/tests/test-<lib>.sh`) |
| `test` | `cargo test --workspace` |
| `coverage` | 100% function coverage and 90% line coverage (`scripts/coverage.sh`) |
| `exports` | exports every test track, then `stb-validate` re-reads each, plus a broken-export check and a timing check |
| `godot` | added when `godot/`, `crates/stb-godot/` or the Godot scripts change: smoke test, unit tests, edit timing, add-on layer check, `.stbg` runtime and viewer suites |
| `web` | added when the legacy web files change: lint, typecheck, coverage, build, size budget |
| `blender` | added when `blender_plus/`, `docs/schema/` or its workflow change: Track Polish's own gates |

`scripts/lib/areas.sh` decides which areas a branch touches. A docs-only change skips the Rust jobs.
CI also runs a visual comparison of the editor and track pictures against the PR's base commit; nothing
visual is committed. macOS jobs run on `main` only. Release downloads are built by
`.github/workflows/release.yml` ([`docs/RELEASING.md`](RELEASING.md)).

Code rules CI enforces: a doc comment on every item, step-by-step comments in bodies, functions under 50
lines, a unit test for every function (Rust, GDScript in `godot/tests/unit/test_<script>.gd`, shell), no
hard-coded values, no `unsafe` outside the Godot binding. Never skip a test to get green.

## 3. Module map

### Rust crates (`crates/`)

| Crate | Role |
| --- | --- |
| `stb-core` | All logic: geometry, meshes, the editor model, export, AC1 writers. No Godot dependency. |
| `stb-godot` | The gdext bridge. Engine-free logic is in `session/` and plain modules (unit tested). `*_api.rs` files only convert types and are exempt from coverage by name. |
| `stb-cli` | The `stb-export` command (`oval`, `layout`, `blender` packet). |
| `stb-validate` | The `stb-validate` checker: re-reads an exported AC folder and reports what AC and Formula Libre reject. |
| `stb-stbg` | The `.stbg` format: manifest types, chunk grid, `stbg-check` (checker) and `stbg-pack` (packer). |

### `stb-core` modules (`crates/stb-core/src/`)

| Area | Modules |
| --- | --- |
| Road geometry | `track` (centreline), `layout` (elements to a lap), `surface` (road height along and across), `mesh`, `math`, `trim` (edge trims), `handle` (3D drag maths) |
| Road furniture | `kerb`, `wall`, `grid` (grid and pit boxes), `pit` (pit lane), `timing` (start and sector lines) |
| Racing line | `line`, `wear` (rubber laid on the line), and the `.ai` writer in `acdata` |
| Land and scenery | `terrain`, `terrain_fit`, `terrain_fields`, `ground` (off-track areas), `dem` (GeoTIFF heights), `scenery`, `biome`, `site_photo`, `sky` |
| Editor model | `editor`: the document, edits and undo (`history`), field descriptions the UI renders, `.stbtrack` files (`file`), presets, problems list. The Godot UI holds no editing logic or limits of its own. |
| Background photo | `photo` |
| Export | `export` (whole-folder build, verify, write, Blender packet, intermediate document), `scene` (assembles the `.kn5` scene), `kn5` (read and write), `acdata` (`models.ini`, `surfaces.ini`, `map.ini`, lighting, UI json), `texture` (images and the DDS encoder), `naming`, `performance` (preset) |
| Preview | `shading` (maps a `.kn5` material to our Godot shaders), `camera_path` |

### Godot project (`godot/`)

| Path | What lives there |
| --- | --- |
| `main.gd`, `main.tscn` | The editor window: menu bar, map, floating cards. Every edit goes to one shared `TrackSession`, then every panel refreshes from it. |
| `ui/` | One `<feature>_panel.gd` (tool card), `_view.gd` (map layer) and `_inspector.gd` per feature, plus `app_state.gd`, `units.gd`, `preferences.gd` |
| `ui/preview3d/` | The 3D preview, sky, trees, drive mode |
| `ui/elevation/` | The Elevation view |
| `ui/shell/` | Menus, commands, command palette, dialogs, and the export targets (`export_targets.gd` lists them in menu order) |
| `shaders/` | Our track and sky shaders for Formula Libre |
| `addons/stbg_runtime/`, `addons/stbg_viewer/` | The `.stbg` loader and a viewer app (checked in the `godot` gate's `runtime` and `viewer` suites) |
| `tools/` | The headless `.stbg` packing tool scripts |
| `tests/` | `smoke.gd` (drives the real UI end to end), `unit/test_<script>.gd`, `runtime/`, `perf/` |
| `visual/` | Image diff for the visual check |

UI values (defaults, ranges, ids) come from the Rust extension and are never copied into GDScript (NFR-18).

### Other folders

| Path | What lives there |
| --- | --- |
| `blender_plus/` | Track Polish: the Python and Blender stage (`stb-plus` command). Its code rules are in `blender_plus/CLAUDE.md`. |
| `docs/` | `schema/` (editor-to-Blender contract), `stbg/` (the `.stbg` spec), `shaders/AC_MAPPING.md`, `RELEASING.md`, `TESTING-THE-APP.md` (for testers) |
| `scripts/` | Chores (`check-all.sh`, `slice.sh`, `open-pr.sh`, `pr-stack.sh`, `context.sh`) and their libraries in `scripts/lib/` |
| `presets/` | Track presets, shared with the legacy web app |
| `claude_log/archive/` | Frozen history: status, decisions, slice notes, designs, AC1 format notes |

### Where does a feature live?

1. Find the feature's name in `claude_log/archive/features.txt`, or search `scripts/context.sh <word>`.
2. Its **logic** is the matching `stb-core` module, or a file in `crates/stb-core/src/editor/` for how it is
   edited (for example kerbs: `kerb.rs` for the geometry, `editor/kerbs.rs` and `editor/kerb_state.rs` for edits).
3. Its **bridge** is `crates/stb-godot/src/<feature>_api.rs`, which only converts types.
4. Its **UI** is `godot/ui/<feature>_panel.gd`, `_view.gd` and `_inspector.gd`.
5. Its **export** effect is in `stb-core/src/scene/` (the `.kn5` meshes) or `acdata/` (data files).
6. Its **tests** sit beside the code (`tests.rs`) and in `godot/tests/unit/test_<script>.gd`.

## 4. Data formats

| Format | Written by | Read by | Spec |
| --- | --- | --- | --- |
| `.stbtrack` | the editor (File > Save), `stb-core::editor::file` | the editor, `stb-export layout`, Blender packets | Envelope `stb-file` v1 holding a `stb-track` save (v2); shared with the legacy web app. See `editor/file.rs`. |
| AC track folder | `stb-core::export` | AC, Formula Libre, `stb-validate` | `<id>.kn5`, `models.ini`, `data/` (`surfaces.ini`, `map.ini`, `lighting.ini`, ...), `ai/fast_lane.ai` and the pit lane, `ui/` (json, outline, preview), `map.png`. Byte-level notes: [`claude_log/archive/AC1_FORMAT_NOTES.md`](../claude_log/archive/AC1_FORMAT_NOTES.md). |
| `.kn5` v6 | `stb-core::kn5` | AC, `stb-validate`, Track Polish | Same notes file. Collision meshes are named by surface, as in Mugello's `01ROAD1`. |
| `stb-intermediate` JSON | `stb-core::export::intermediate` | Track Polish (`blender_plus/`) | [`docs/schema/stb-intermediate/`](schema/stb-intermediate/README.md). Versioned folders (newest 0.1.5); a published schema is never edited. The editor's layout plus the resolved road, a height grid and an optional aerial photo. |
| Blender packet | `stb-export blender`, File > Export > Blender Toolkit | Track Polish | The intermediate JSON, height grid `.bin`, the AC folder zipped, the save, a README and `SHA256SUMS`. |
| `.stbg` | Track Polish plus `stbg-pack` | Formula Libre's runtime, `stbg-check`, `godot/addons/stbg_runtime` | [`docs/stbg/`](stbg/README.md). Versioned folders (newest 0.3.0): JSON manifest, glTF meshes, chunked f64 origins with chunk-local float32 geometry. |
| `.stbg` handoff folder | headless Blender | `stbg-pack` | [`docs/stbg/handoff/`](stbg/handoff/HANDOFF.md) |

## 5. Export pipeline, in order

### What File > Export does today

`godot/ui/shell/export_targets.gd` lists two targets: **Assetto Corsa** and **Blender Toolkit**. Each calls
the export panel, which queues a snapshot of the layout on a background worker
(`stb-godot/src/background_export.rs`) so a live re-export never freezes the UI. The worker calls into
`stb-core::export`.

`build_track_files` (`crates/stb-core/src/export/files.rs`) builds the AC folder in memory, in this order:

1. **Prepare the line.** `prepare_line` places the start line, cuts grid and pit boxes to what fits and
   narrows grass for tight turns (`export/prepare.rs`).
2. **Make textures** at a side chosen to fit the texture budget (`export/textures.rs`, `budget.rs`).
3. **Build the scene.** `scene::build_scene` assembles the `.kn5`: road, kerbs, walls, land, trees, and the
   dummies AC needs (start, pit, hotlap, timing gates).
4. **Write the `.kn5`** (`kn5/write.rs`) and draw the preview, outline and map pictures from the scene.
5. **Write the data files** (`acdata/`): `models.ini`, `surfaces.ini`, `fast_lane.ai`, `ui_track.json`,
   `lighting.ini`, the hotlap checkpoints and ideal line (`overlays.ini`), the pit lane `.ai`, the map files.
6. **Verify.** `export::verify` re-reads every file with our own parsers and rejects a folder missing a required
   file or dummy. Only then does `write_files` put it on disk, refusing paths that would escape the folder.

CI repeats step 6 from outside: `stb-validate` re-reads each exported test track (`scripts/validate-exports.sh`).

The **Blender Toolkit** target adds the intermediate JSON, height grid and checksums around that AC folder
(`export::blender_packet`) and validates the JSON against the newest schema.

### The planned pipeline (TP-FR-41 to TP-FR-47)

File > Export will run Track Polish headless: the editor's export becomes the packet; Blender
(`blender_plus/`, `stb-plus`) builds the ground-truth `.blend` from it and polishes (terrain, dressing,
scatter, bake); then the Blender scene writes the polished `.kn5` package for AC and the handoff folder that
`stbg-pack` turns into a `.stbg`. Track Polish consumes only the schema, AC files and the command line, never
editor code (hard rule 1 in `blender_plus/CLAUDE.md`). Today you can run it by hand:
`blender_plus/scripts/blender/build.sh DOC.json PACKAGE.zip out/track.blend [--stbg]`.
The Godot-side `.stbg` packer tool (STBG-22) is not built yet; `stbg-pack` is its Rust half.

## 6. Making a change

Follow the flow in the root `CLAUDE.md`: check the ticket's status, name the slice
(`scripts/slice.sh new`), keep PRs small, run `scripts/check-all.sh`, open with `scripts/open-pr.sh`, log
reversible choices with `scripts/slice.sh decision`. Do not read whole logs; ask `scripts/context.sh` about one
or two specific words.

When you add a feature, put the logic in an engine-free `stb-core` module with unit tests, add a thin `_api.rs`
bridge, build the UI in `godot/ui/`, and add a `test_<script>.gd` for each script.
