# Context: the simulator, formats and editor

## The simulator and formats
- The target simulator is **Formula Libre**, a custom Godot engine that loads AC1 (Assetto Corsa) content. Never call it "AJ" or "AJ's sim".
- Exports must also work in Assetto Corsa itself: **AC1 compatibility is required**. CSP features are an optional extra layer.
- AC1 track layout, `.kn5` v6 structure, mesh naming rules (`<digits><SURFACE KEY>…`, `AC_START_n`, `AC_PIT_n`, `AC_TIME_n_L/R`, `AC_HOTLAP_START_0`), `surfaces.ini` and AI line notes: `claude_log/AC1_FORMAT_NOTES.md` in `sim-track-builder` (read only). Key limits: 16-bit indices (65,535 vertices per mesh), Y up, metres.

## The editor (upstream, read-only)
- **Sim Track Builder**: a standalone Godot 4.7 app with a Rust core (godot-rust). No browser build. LLM use is entirely optional. Repo: `matt-steele/sim-track-builder`.
- Saved files are `.stbtrack` (JSON: layout elements, kerbs, walls, areas, pit lane, grid, sky, terrain, trees). Export writes an AC folder (`.kn5`, `models.ini`, `data/`, `ai/`, `ui/`, `map.png`) plus the intermediate JSON, whose published schema is pinned in `contract/`.
- Geometry is computed in Rust (`stb-core`: centreline frames with position, forward, widths, cross slope and profile). The Blender project must not re-derive it; it reads it from the intermediate JSON.

## Rules

Hard rules and architecture: `CLAUDE.md`. Operating rules: `docs/PROCESS.md`. Engineering standards: `docs/DEV-STANDARDS.md`.
