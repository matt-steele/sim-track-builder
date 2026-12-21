# Dev tooling: codebase guide for new engineers (T-287)

**Done when:** a new engineer can build, test and find where a feature lives, using a module map, the data formats, the export pipeline order and the CI gates

**Status:** merged (one PR; the PR number is on the slice in the tracker)

## What exists now

`docs/CODEBASE.md` is the map for new engineers: build and test commands, the CI gates, the Rust and Godot module maps, the data formats, and the export order. It is linked from the root `README.md` and `crates/README.md`. Keep it current when a crate, gate or export step changes.

## Follow-ups

- The File > Export section describes the Blender stage as planned (TP-FR-41 to TP-FR-47); update it when that wiring lands.
