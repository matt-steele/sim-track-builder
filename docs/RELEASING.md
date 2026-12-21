# Releasing

How the downloadable builds are made (T-008, NFR-7). The workflow is
[`.github/workflows/release.yml`](../.github/workflows/release.yml).

## What a release contains

One archive per platform, `sim-track-builder-<version>-<platform>.zip` (Windows) or
`.tar.gz` (Linux, macOS), plus `SHA256SUMS.txt`. Each unpacks into its own folder:

| Path | What |
| --- | --- |
| `run.bat` / `run.sh` | starts the app |
| `godot-app/` | the pinned Godot runtime (`scripts/godot/pins.env`) |
| `project/` | the Godot project with the Rust extension in `project/bin` (no tests) |
| `tools/` | `stb-export` and `stb-validate` |
| `README.txt`, `VERSION` | how to start it, and the version |
| `LICENSES/` | Godot's licence and third-party notices |

Linux and Windows are required. macOS bundles are unsigned test builds: they are
attached when they build, and a macOS failure never blocks a release.

On macOS the menu bar shows the app bundle's name, so `package.sh` renames the bundled
Godot app to "Sim Track Builder" (`brand_macos_app` in `scripts/lib/release.sh`). To get
the same name from a Godot.app you run locally, use `scripts/brand-macos-app.sh <Godot.app>`.

## Builds from main

Every push to `main` runs the same workflow as a dry run: it builds, checks and installs
each platform's archive and installer, versions them `<version>-dev.<sha>`, and keeps them as
run artifacts for 14 days. Nothing is published. Grab a tester build from the run's Artifacts.

## Making a release

1. On `main`, set `[workspace.package] version` in `Cargo.toml` to the new version
   (for example `0.2.0`) through a normal PR.
2. Tag the merged commit and push the tag:
   `git tag v0.2.0 && git push origin v0.2.0`.
   The tag must be `v` plus the workspace version exactly, or the build stops.
3. The Release workflow builds each platform, checks each bundle (below) and creates a
   **draft** release with the archives and checksums and generated notes.
4. Read the draft on the repository's Releases page, edit the notes, and press
   **Publish release**. Publishing is the only public step and is always a person's.

## Tester installers (T-245 to T-248)

Besides the archive, each platform gets an installer made from it by
`scripts/release/make-installer.sh` (helpers in `scripts/lib/installer.sh`, templates in
`scripts/release/installer/`):

| Platform | File | Made with |
| --- | --- | --- |
| Windows | `sim-track-builder-<version>-windows-setup.exe` | Inno Setup; per-user install, Start menu entry |
| macOS | `sim-track-builder-<version>-macos.dmg` | `hdiutil`; a `Sim Track Builder.app` plus an Applications link |
| Linux | `sim-track-builder-<version>-linux-x86_64.AppImage` | the pinned appimagetool (`scripts/godot/pins.env`) |

The Rust library rides inside as in the archive (`project/bin`). `scripts/release/check-installer.sh`
installs or opens each one and starts the installed app headless (Linux and macOS from a
read-only copy, as users run them). The version is in each file name and in Help > About.
What testers do about the unsigned warnings is in [`TESTING-THE-APP.md`](TESTING-THE-APP.md);
send that file with the download link.

The AppImage tool and runtime are pinned with checksums in `scripts/godot/pins.env`. The app
icon is a placeholder; `scripts/release/make-icons.sh` rebuilds the PNG, ICO and ICNS files from
`scripts/release/installer/icon.png` when the art changes.

### Signing and notarising (waits for Matt's accounts)

Nothing is signed today. The hooks are in place so signing is a setting, not a code change:

- **Windows (SmartScreen):** set `STB_SIGN_WINDOWS_CMD` in the build step's environment to a
  command that signs the file it is given, for example `signtool sign /fd sha256 /f cert.pfx`.
  It runs on the finished setup .exe. (The files inside are not signed separately.)
- **macOS (Gatekeeper):** set `STB_MACOS_SIGN_IDENTITY` to a "Developer ID Application" identity
  (the default `-` is an ad hoc signature, which Apple Silicon needs but Gatekeeper still
  warns about), and `STB_SIGN_MACOS_CMD` to a notarise-and-staple command run on the .dmg
  (`xcrun notarytool submit ... --wait` then `xcrun stapler staple`). The certificate must be
  imported into a keychain on the runner first.
- **Linux:** `STB_SIGN_LINUX_CMD` runs on the AppImage (for example a detached GPG signature).
  AppImages need no signature to run.

Add the secrets in the repository settings and pass them to the "Build the installer" step in
`release.yml`; a hook that fails stops the build.

## Checks before anything is attached

`scripts/release/check-bundle.sh` runs on each platform against the packaged archive,
not the source tree: it unpacks it, exports the oval with the bundled `stb-export`,
validates it with the bundled `stb-validate`, and starts the bundled app headless for
30 frames, failing unless the Rust extension loads with no errors.

## Dry runs

- Every pull request that touches the release scripts, the Godot pins or the launchers
  runs the same build and checks; the archives are on the run's page as artifacts.
- **Run workflow** on the Actions tab (Release) does the same for any branch. Neither
  creates a release.

Builds that are not from a tag are labelled `<version>-dev.<short commit>`.

## Changing the Godot version

Update every value in `scripts/godot/pins.env` (zip names, binaries, SHA-512 sums from
the Godot release's `SHA512-SUMS.txt`, and the licence file SHA-256 sums). CI, the visual
checks and releases all read that one file.

## Third-party notices

`THIRD_PARTY_NOTICES.md` lists the Rust dependencies and their licences; release bundles
carry it and `LICENSE` in `LICENSES/`. When `Cargo.lock` changes, rebuild the table from
`cargo metadata --format-version 1 --locked` (non-workspace packages: name, version,
`license`, `repository`) and re-check that no GPL or AGPL licence appears.

## Local packaging

```sh
scripts/build-godot.sh release
cargo build --release -p stb-cli -p stb-validate
scripts/fetch-godot.sh linux /tmp/godot-app
scripts/release/package.sh linux 0.1.0-dev.local /tmp/godot-app /tmp/dist
scripts/release/check-bundle.sh linux /tmp/dist/sim-track-builder-0.1.0-dev.local-linux.tar.gz
```
