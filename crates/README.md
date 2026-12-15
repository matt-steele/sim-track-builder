# Rust crates

The desktop track builder is a Godot 4.7 app with a Rust core (see the
[architecture decision](https://claude.ai/artifact/GhYvyHgL9fhnHxEeHowwj4)).
The Rust side lives here, as a Cargo workspace rooted at the repository's `Cargo.toml`.

| Crate | What it is |
| --- | --- |
| `stb-core` | Engine-free core: track geometry, meshes and the AC1 writers (`.kn5`, `.ai`, `.ini`, DDS). No Godot dependency. |
| `stb-cli` | The `stb-export` command-line exporter, for tests and batch rebuilds. |
| `stb-godot` | The thin godot-rust (gdext) extension the Godot app loads. `session/` is the engine-free, unit-tested editing session; `lib.rs` and `glue.rs` only convert types and are covered by the GDScript tests. |

In `stb-core`, `layout` builds element layouts and `editor` is the top-down editor's model (edits, undo, field descriptions, `.stbtrack` files, presets), so the Godot UI holds no editing logic or limits of its own.

## Develop

Install Rust with [rustup](https://rustup.rs); `rust-toolchain.toml` picks the pinned version.

```sh
cargo build                                   # everything
cargo test --workspace                        # unit tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
scripts/check-rust-file-size.sh               # at most 250 code lines per file (NFR-11)
cargo llvm-cov --workspace --fail-under-functions 100 --fail-under-lines 90 --summary-only  # as CI
cargo run --bin stb-export                    # the command-line exporter
```

## Rules

The same rules as the TypeScript code, enforced in CI (`.github/workflows/rust.yml`):

- Every public item has a doc comment (`missing_docs` is denied), and function bodies are commented step by step (NFR-13).
- Every function has a unit test. CI fails if any function is never run by a test (`cargo llvm-cov --fail-under-functions 100`) or line coverage drops under 90%.
- Functions stay under 50 lines (`clippy::too_many_lines`, threshold in `clippy.toml`) and files at most 250 lines of code, not counting blank and comment lines (NFR-11). Like the TypeScript rule, tests are exempt from the function length limit.
- `stb-core` never depends on Godot, so it builds and tests anywhere.
- No `unsafe` code outside the Godot binding.

## Test builds

Every CI run uploads `stb-export` for Linux, Windows and macOS under the run's **Artifacts**.

## Exporting a track from the command line

```sh
cargo run -p stb-cli -- oval --out ./tracks --id my_oval --straight 600 --radius 120 --turn right
```

This writes `./tracks/my_oval/` (the `.kn5`, `models.ini`, `data/`, `ai/`, `ui/` and `map.png`),
after building every file in memory and re-reading it to check it. Files with the same names are
overwritten; other files already in that folder are left alone. Any option left out uses the core's default.
Copy the folder into `assettocorsa/content/tracks/` to try it in the sim.

## The editor app (Godot)

`godot/` is the Godot 4.7 project: a window with the oval's settings, a live top-down preview
and an Export button. `crates/stb-godot` is the Rust extension it loads; all the logic is in
`stb-core`, the extension only forwards calls.

```sh
scripts/build-godot.sh debug      # builds the extension into godot/bin
godot --path godot                # runs the app (Godot 4.7.2)
godot --headless --path godot --script res://tests/smoke.gd -- /tmp/out   # headless smoke test
godot --headless --path godot --script res://tests/run_tests.gd           # GDScript unit tests
```

Known issue: `godot --headless --import` (and closing the editor) aborts on exit with the extension
loaded. Running the app is unaffected; the build script registers the extension directly so no import
step is needed. To be investigated with the next gdext release that targets Godot 4.7.

Each pull request's CI run also uploads a ready-to-run bundle per OS (`sim-track-builder-Windows`,
`-Linux`, `-macOS`): unzip it and run `run.bat` (Windows) or `run.sh` (Linux, macOS). On macOS you
may need to allow the app in System Settings, Privacy and Security, the first time.
