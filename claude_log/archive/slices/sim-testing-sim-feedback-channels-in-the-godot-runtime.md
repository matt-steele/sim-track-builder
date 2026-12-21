# Sim testing: sim feedback channels in the Godot runtime (STBG-19)

**Done when:** Material parameters, track-space rubber and wear textures, the wind field and the engine-free channel interface exist and are tested in CI (STBG-19)

**Status:** merged (PR #581)

## What exists now

- Code (`crates/stb-stbg/src/feedback/`, engine-free): `material` (`MaterialParams` from a manifest `Surface` plus class traits for rubber affinity, wear and dust; `MaterialTable` indexed by the road grid's surface id, `at` reads the road under a point), `layer` (`TrackLayer`, a 0 to 1 float per road-grid cell in track space: bilinear `deposit` and `sample`, wraps on a closed lap, `decay`, `to_r8` for the road shader texture), `wind` (`WindField`: power-law shear, seeded gusts that travel downwind, deterministic), `channel` (`FeedbackChannel` trait, `Contact`, `Query`, `ChannelValue`, `LayerChannel` for rubber and wear, `WindChannel`, `ChannelSet` to route contacts, time and reads by id).
- Tests: unit tests in each module; no format change.
- Decisions: `claude_log/decisions/sim-testing-sim-feedback-channels-in-the-godot-runtime.md`.

## Follow-ups

- The Godot bridge (`*_api.rs`) that wraps `ChannelSet` and uploads `to_r8` textures belongs with the runtime loader (STBG-11); not done here.
- Per-surface rubber and wear fields in the manifest (a 0.4.0 bump) if class traits prove too coarse.
