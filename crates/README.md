# Rust crates

The desktop track builder is a Godot 4.7 app with a Rust core (see the
[architecture decision](https://claude.ai/artifact/GhYvyHgL9fhnHxEeHowwj4)).
The Rust side lives here, as a Cargo workspace rooted at the repository's `Cargo.toml`.

| Crate | What it is |
| --- | --- |
| `stb-core` | Engine-free core: track geometry, meshes and the AC1 writers (`.kn5`, `.ai`, `.ini`, DDS). No Godot dependency. |
| `stb-cli` | The `stb-export` command-line exporter, for tests and batch rebuilds. |
| `stb-validate` | The `stb-validate` checker: re-reads an exported track folder and reports what AC and Formula Libre would reject. Runs in CI on every PR. |
| `stb-godot` | The thin godot-rust (gdext) extension the Godot app loads. `session/` is the engine-free, unit-tested editing session; `lib.rs` and `glue.rs` only convert types and are covered by the GDScript tests. |

In `stb-core`, `layout` builds element layouts and `editor` is the top-down editor's model (edits, undo, field descriptions, `.stbtrack` files, presets), so the Godot UI holds no editing logic or limits of its own.

## Develop

Install Rust with [rustup](https://rustup.rs); `rust-toolchain.toml` picks the pinned version.

```sh
scripts/check-all.sh                          # every CI gate, one line each (--fast, --list; adds the Godot and web gates when their files changed)
cargo build                                   # everything
cargo test --workspace                        # unit tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
scripts/check-rust-file-size.sh               # at most 250 code lines per file (NFR-11)
scripts/coverage.sh                           # the coverage gate, as CI (needs cargo-llvm-cov)
cargo run --bin stb-export                    # the command-line exporter
cargo run --bin stb-export -- blender --file t.stbtrack --out out   # a Blender Toolkit packet (T-244)
```

## Rules

The same rules as the TypeScript code, enforced in CI (`.github/workflows/rust.yml`):

- Every public item has a doc comment (`missing_docs` is denied), and function bodies are commented step by step (NFR-13).
- Every function has a unit test. CI fails if any function is never run by a test (`cargo llvm-cov --fail-under-functions 100`) or line coverage drops under 90%.
- Functions stay under 50 lines (`clippy::too_many_lines`, threshold in `clippy.toml`) and files at most 250 lines of code, not counting blank and comment lines (NFR-11). Like the TypeScript rule, tests are exempt from the function length limit.
- `stb-core` never depends on Godot, so it builds and tests anywhere.
- No `unsafe` code outside the Godot binding.

## Test builds

Every CI run uploads `stb-export` for Linux and Windows under the run's **Artifacts**. macOS builds come from runs on main, or from a manual run of the Rust workflow on any branch.

## Exporting a track from the command line

```sh
cargo run -p stb-cli -- oval --out ./tracks --id my_oval --straight 600 --radius 120 --turn right
```

This writes `./tracks/my_oval/` (the `.kn5`, `models.ini`, `data/`, `ai/`, `ui/` and `map.png`),
after building every file in memory and re-reading it to check it. Files with the same names are
overwritten; other files already in that folder are left alone. Any option left out uses the core's default.
Copy the folder into `assettocorsa/content/tracks/` to try it in the sim.

A saved layout exports with `layout --file x.stbtrack`. An open layout needs `--auto-close`, which first appends a
corner, a straight and a corner joining its ends (T-014), as the editor's Auto-close button does:

```sh
cargo run -p stb-cli -- layout --file presets/tracks/03-medium-90.stbtrack --out ./tracks --id medium_90 --auto-close
```

## Validating an export

```sh
cargo run --release -p stb-validate -- tracks/my_oval            # one or more track folders
cargo run --release -p stb-validate -- --list                    # the checks
cargo run --release -p stb-validate -- --strict tracks/my_oval   # fail on warnings too
```

Exit code 0 means pass, 1 means a track failed, and 2 means the command couldn't run. `--format github` adds CI annotations and
`--summary <file>` appends a Markdown table. The CI job **AC1 export validator** runs
`scripts/validate-exports.sh` (oval both ways, the closed layout fixtures, and every preset auto-closed with `--auto-close`) and
`scripts/check-broken-exports.sh` (deliberately broken copies must fail). The validated folders are uploaded as
the `validated-exports` artifact.

Another loader can join as a check without Rust code:
`--external formula-libre=/path/to/loader --headless`. The loader gets the track folder as its last argument,
prints `error: ...` or `warning: ...` lines, and exits non-zero on failure. In Rust, implement the `Check` trait and
pass it to `Validator::with`.

Mugello golden test: `STB_MUGELLO_DIR=/path/to/mugello cargo test --release -p stb-validate -- --ignored`.

## The editor app (Godot)

`godot/` is the Godot 4.7 project: a window with the oval's settings, a live top-down preview
and an Export button. `crates/stb-godot` is the Rust extension it loads; all the logic is in
`stb-core`, the extension only forwards calls.

```sh
scripts/build-godot.sh debug      # builds the extension into godot/bin
godot --path godot                # runs the app (Godot version: scripts/godot/pins.env)
scripts/run-godot-tests.sh godot smoke /tmp/out   # headless smoke test; also fails on any script or engine error line
scripts/run-godot-tests.sh godot unit             # GDScript unit tests, same error check
```

The extension builds against the Godot 4.7 API (`api-4-7` feature), matching the pinned runtime. With it, `godot --headless --import` exits cleanly (checked on Mac and Linux), and the build script still registers the extension directly so no import step is needed.

Each pull request's CI run also uploads a ready-to-run bundle per OS (`sim-track-builder-Windows`,
`-Linux`, `-macOS`): unzip it and run `run.bat` (Windows) or `run.sh` (Linux, macOS). On macOS you
may need to allow the app in System Settings, Privacy and Security, the first time.

Tagged releases (`vX.Y.Z`) build the same bundle, with `stb-export` and `stb-validate` and the
licences, as a draft GitHub release: see [`docs/RELEASING.md`](../docs/RELEASING.md). The Godot
version and checksums for CI, visual checks and releases are pinned once, in
`scripts/godot/pins.env`, and downloaded by `scripts/fetch-godot.sh [platform] [dir]`.

## Export time

The CI step **Export time budget (T-029)** runs `scripts/time-export.sh`: it exports the 5 km
`large-circuit.stbtrack` fixture (elevation, profile slices, drivable areas and land) five times. A best run
over 1 s (MESH-5) warns, and over 1.5 s fails, leaving headroom for a slow shared runner. CI measured 687 ms. Run it locally after a release build:

```sh
cargo build --release --bin stb-export
scripts/time-export.sh target/release /tmp/export-timing    # EXPORT_BUDGET_MS, EXPORT_FAIL_MS, EXPORT_TIMING_RUNS override
```

## Edit time

The CI step **Edit time budget (T-161)** runs `scripts/time-edit.sh <godot>`: it opens the 5 km
`large-circuit.stbtrack` fixture in the real editor window (headless), fills it with default kerbs and
drivable areas, and times a selection on the map, an edit on the map and an edit with the 3D preview
showing (best of 10 each). A map edit over 50 ms warns and over 150 ms fails. Give it a track to time
that one instead; findings are in `claude_log/perf/edit-performance.md`.

```sh
scripts/build-godot.sh release
scripts/time-edit.sh <godot> [track.stbtrack]    # EDIT_BUDGET_MS, EDIT_FAIL_MS override
```

## Visual checks

CI's **Visual checks** job draws what we export and compares it with committed pictures, so a
change that looks wrong fails even when every unit test passes. It runs
`scripts/visual-check.sh <godot> <bin dir> <work dir>`:

- Exports the oval and the square circuit, loads each `.kn5` through the extension's `Kn5Scene`,
  and draws a top-down and an isometric view in Godot's Compatibility (GLES3) renderer. Surfaces
  are flat unlit colours (ROAD grey, GRASS green, ...) so pictures do not depend on the GPU.
- Screenshots the editor screen empty, with a preset loaded, in the Elevation view, in the 3D
  preview, which draws with our track shaders and sky (T-057, `godot/shaders/`), and with the
  default kerbs placed and one selected (zoomed in on it), and those kerbs in the 3D preview.
- Compares each with `godot/tests/golden/*.png`: a pixel differs when a channel is more than 12/255
  off; a track picture fails above 0.2% differing pixels, an editor picture above 2% (text). All the
  numbers are in `godot/visual/visual_config.gd`.
- Proves it can fail: a different track under the oval's name must be caught.
- Uploads `actual/` and `diff/` (differences in red) as the `visual-checks` artifact.

It needs a display and software OpenGL (`xvfb-run`, Mesa), never `--headless`.

### Refreshing goldens (CI is the only source)

To accept an intended change, let CI render the goldens and take its commit onto the PR branch.
Cloud threads cannot download CI artifacts, and goldens made on another machine can differ from
CI's by more than the tolerance, so do not regenerate them locally.

```sh
scripts/goldens.sh request 123   # CI renders from the PR's head commit
scripts/goldens.sh adopt 123     # about 10 minutes later: fast-forward to CI's commit
git push                         # your push starts the PR's checks
```

The **Refresh visual goldens** workflow (`.github/workflows/refresh-visual-goldens.yml`) checks
out the PR's head, runs `scripts/visual-check.sh ... --update` on the CI runner, and pushes a
`Refresh visual goldens from CI` commit, with only `godot/tests/golden/` changed, to the side
branch `ci-goldens/pr-<N>` (an empty commit if the goldens already match). `adopt` takes that
commit only if it was rendered from the commit you have checked out; otherwise it changes
nothing and says so. The PR's normal checks include the visual comparison, so the new goldens
are verified. Look at the pictures in the PR diff before merging.

The workflow never pushes to the PR branch itself. GitHub holds the pull request checks of a
commit pushed with a workflow's own token until a person approves them, so such a commit leaves
the PR blocked even when the same checks, started by hand, pass on it.

Guards: the PR must be open and from this repository (never a fork); only the `pr` number
input is accepted and it reaches the shell through an environment variable; the write token is
scoped to that job and can only write repository contents; runs for one PR are serialised. Each
run also deletes the side branches of pull requests that are no longer open.

The `visual-check.sh --update` command still works for experiments, but the committed goldens
should come from the workflow. A failed run's `visual-checks` artifact (14 days) still holds
the pictures CI drew.

The goldens are plain files, read with `Image.load_from_file`, not Godot resources, so
`godot/tests/golden/.gdignore` keeps the editor from importing them: no `*.png.import` files appear
there. Elsewhere in `godot/`, commit the `*.uid` files Godot writes beside scripts and shaders (Godot
4.4 and later resolve `uid://` references through them) and any `*.import` file of a real imported
resource; only `godot/.godot/` is ignored.
