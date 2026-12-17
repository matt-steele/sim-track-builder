# Context brief for the new project

## The simulator and formats
- The target simulator is **Formula Libre**, a custom Godot engine that loads AC1 (Assetto Corsa) content. Never call it "AJ" or "AJ's sim".
- Exports must also work in Assetto Corsa itself: **AC1 compatibility is required**. CSP features are an optional extra layer.
- AC1 track layout, `.kn5` v6 structure, mesh naming rules (`<digits><SURFACE KEY>…`, `AC_START_n`, `AC_PIT_n`, `AC_TIME_n_L/R`, `AC_HOTLAP_START_0`), `surfaces.ini` and AI line notes: `claude_log/AC1_FORMAT_NOTES.md` in `sim-track-builder` (read only). Key limits: 16-bit indices (65,535 vertices per mesh), Y up, metres.

## The editor (upstream, read-only)
- **Sim Track Builder**: a standalone Godot 4.7 app with a Rust core (godot-rust). No browser build. LLM use is entirely optional. Repo: `matt-steele/sim-track-builder`.
- Saved files are `.stbtrack` (JSON: layout elements, kerbs, walls, areas, pit lane, grid, sky, terrain, trees). Export writes an AC folder (`.kn5`, `models.ini`, `data/`, `ai/`, `ui/`, `map.png`). There is **no intermediate JSON yet**; the schema in `schema/` is the draft of it.
- Geometry is computed in Rust (`stb-core`: centreline frames with position, forward, widths, cross slope and profile). The Blender project must not re-derive it; it reads it from the intermediate JSON.

## Engineering standards (apply to all code here)
- Every function has unit tests.
- Write for human maintainability: well-commented code, interfaces, no hard-coded values (constants or config), sensible construction and referencing of functions.
- Be vigilant about memory and resource management; avoid leaks.
- Follow current software engineering standards; polished, professional, stands up to code review.
- `standards/DEV-STANDARDS.md` is the full dev bible. When a practice is generically useful, add it there (concise bullet plus a changelog line).

## Collaboration facts
- AC testing happens on Matt's PC, supervised, coordinated with him. Never use his machines without asking.
- The repository is public once published: never commit secrets, private links, thread URLs or machine details.
- Autonomy: decide reversible choices yourself and log them in the slice's decisions file (`docs/decisions/`); stop and ask only for goal-changing or irreversible calls, Matt's machines or accounts, or secrets.
