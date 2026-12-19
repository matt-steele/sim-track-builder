# Dev tooling: macOS builds in their own workflow (T-265)

**Done when:** macOS jobs no longer appear in rust.yml; a macos.yml workflow builds them on main pushes and manual runs

**Status:** merged (PR #507)

## What exists now

`.github/workflows/macos.yml` holds the macOS Test and Godot app jobs. It runs on pushes to
main and by hand (Actions > macOS > Run workflow), never on pull requests, and has
`permissions: contents: read`. `rust.yml` now builds Linux and Windows only, so a
capacity-cancelled macOS runner cannot make a Rust run look failed. Artifact names are unchanged.

## Follow-ups

- None. Nothing requires the macOS workflow; if it ever should, add its check names to branch protection.
