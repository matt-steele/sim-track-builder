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
