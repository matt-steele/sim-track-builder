# Release downloads decisions (T-008)

Reversible choices for the release slice, for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: pushing a `v*` tag builds the app and `stb-export` for Windows, Linux and macOS and attaches them, with checksums, to a draft GitHub release; pull requests that touch the release scripts build the same archives as a dry run.

## Release 1/3: Godot pins and download script (2026-12-15)

- **One pins file, `scripts/godot/pins.env`,** for the Godot version, zip names, binary paths and SHA-512 sums, read by `scripts/fetch-godot.sh`. Why: rust.yml had the same values copied in three places, and the release workflow would have made four. Alternative: a reusable workflow; that renames the required check jobs, so it was avoided. CI job names are unchanged.
- **Shell helpers in `scripts/lib/release.sh` with a test per function** (`scripts/tests/test-release-lib.sh`), which also fails if a helper has no `test_<name>`. Run with shellcheck in the existing lint job. Why: the project's every-function-tested rule, applied to scripts. Alternative: bats, an extra download for a dozen functions.

## Release 2/3: the release workflow (2026-12-15)

- **Releases are drafts.** The tag builds and attaches everything; a person presses Publish on the Releases page. Why: publishing is public and irreversible, so it stays Matt's step.
- **The tag must equal `v` + the Cargo workspace version** (`0.1.0` today), or the build stops. Non-tag builds are `<version>-dev.<short sha>`. Why: one version source; the binaries can't ship mislabelled. Alternative: take the version from the tag alone.
- **Linux and Windows are required, macOS is optional** (built and attached when it works, never blocks), matching rust.yml's stance that macOS builds are unsigned test builds.
- **Each bundle is checked as packaged**: the bundled `stb-export` exports the oval, the bundled `stb-validate` checks it, and the bundled app starts headless for 30 frames with the extension loaded and no `ERROR` lines. Why: catches a missing library or file that the dev-tree tests can't see.
- **Bundles leave out `godot/tests`, `godot/visual` and the `.godot` cache** (except `extension_list.cfg`, which registers the extension), and add `tools/stb-export`, `tools/stb-validate`, `README.txt`, `VERSION` and Godot's `LICENSE.txt` and `COPYRIGHT.txt` (pinned by SHA-256). The rust.yml per-PR bundle is unchanged.
- **Dry runs**: pull requests touching the release scripts, pins or launchers run the whole build and checks (archives as run artifacts); "Run workflow" does the same on any branch. Neither publishes.
- **Archive names** `sim-track-builder-<version>-<platform>.zip|tar.gz`, unpacking into a folder of the same name; zip on Windows, tar.gz elsewhere (keeps executable bits).

## For Matt

- **The repository has no LICENSE file**, though `Cargo.toml` says MIT. Bundles ship Godot's licence and notices but no licence for this project. Add a LICENSE (or tell us which) before publishing the first release.
- **Rust dependency notices are not bundled yet.** Our binaries statically link MIT/Apache crates whose licences ask for their notices to travel with them. Follow-up before a public release: generate them (for example with `cargo about`) into `LICENSES/`.
- **macOS builds are unsigned**; the bundle README says how to clear quarantine. Signing and notarising needs an Apple developer account (Matt's).

## Tester installers (2026-12-17, T-245 to T-248)

- **Installers are built from the release archive, not from scratch.** `make-installer.sh` unpacks the archive the checks already passed and wraps it, so the installer and the zip can never differ. Alternative: package straight from the build tree (two code paths to keep equal).
- **Windows: Inno Setup, per-user install** (`PrivilegesRequired=lowest`, `{autopf}` resolves under the user's profile). No administrator prompt for testers, and the app folder stays writable. Alternatives: WiX/MSI (heavier, needs admin), NSIS. The shortcut starts the windowed Godot, not the console build the checks use.
- **macOS: a `.app` wrapper inside a `.dmg`.** The app's launcher starts the (already renamed) Godot inside `Contents/Resources`, so the menu bar still says "Sim Track Builder". Signed ad hoc by default because Apple Silicon will not run unsigned code; a real identity is one env var. Alternative: ship the folder as is (testers would double-click a shell script).
- **Linux: AppImage** with the pinned appimagetool (SHA-256 in `pins.env`), run with `--appimage-extract-and-run` so no FUSE is needed on the runner. Known gap: appimagetool downloads its small "runtime" from the `continuous` release of AppImage/type2-runtime, which is not checksummed. Follow-up: vendor a pinned runtime with `--runtime-file`.
- **Signing hooks are environment variables** (`STB_SIGN_<PLATFORM>_CMD`, `STB_MACOS_SIGN_IDENTITY`), unset in the workflow, so builds are unsigned and use no secrets. Why: Matt's accounts are his to add; later it is a settings change.
- **Installers and archives are both attached.** The installer for Windows and Linux is required for a tag release, macOS stays optional. Alternative: installers only (lose the portable zip and CLI tools for CI use).
- **No custom app icon yet.** The AppImage uses a plain placeholder `icon.svg`; Windows and macOS use Godot's. A real icon (.ico, .icns) is design work for later.
- **The About box says "Version" and shows the Cargo version**, which a tag must equal. A dev build's `-dev.<sha>` suffix appears only in file names.
