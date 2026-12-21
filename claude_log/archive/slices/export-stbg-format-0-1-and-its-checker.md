# Export: .stbg format 0.1 and its checker (STBG-8, STBG-22)

**Done when:** docs/stbg/ specifies .stbg 0.1.0 with a manifest JSON Schema, and the stbg-check command reads a .stbg folder and rejects a broken one (layout, schema, chunk origins, instance buffers, Godot files) with the field named

**Status:** merged (PR #481)

## What exists now

- Spec: `docs/stbg/README.md` (index, versioning rules) and `docs/stbg/0.1.0/` (`FORMAT.md`, `manifest.schema.json`, `examples/minimal.manifest.json`).
- Code: `crates/stb-stbg`, engine-free. `version` (semver and the compatibility rule), `manifest/` (serde types, unknown fields refused), `world` (the `WorldOrigin` interface, chunk grid, f64 world to f32 chunk-local), `instances` (instance buffer codec, Godot MultiMesh transform order), `layout` (folder walk: allowed folders and extensions, Godot resource files refused), `check` (cross-references, extent limit, chunk bounds, racing line and gate distances, terrain material cap), `package` (reads a folder into a `Report`), `cli` and the `stbg-check` binary (exit codes 0, 1, 2, shared with stb-plus).
- Tests: unit tests per module (100% of functions); `tests/schema.rs` checks the schema file, the example and the class list against the code; `tests/cli.rs` runs the built `stbg-check`. Packages are built in temporary folders, so no binary fixtures are committed.
- Decisions: `claude_log/decisions/export-stbg-format-0-1-and-its-checker.md`.

## STBG sprint order (proposed, 19 Dec)

Pipeline (Matt, 18 Dec): editor export writes the Blender packet; headless Blender builds the ground truth; Blender writes the kn5 and/or the Godot-bound data; the headless Godot plus tool writes the .stbg.

1. **Export: .stbg format 0.1 and its checker** (STBG-8, this slice). Format spec, schema, engine-free crate, `stbg-check`.
2. **Export: headless Godot tool writes a .stbg** (STBG-22). Spec the Godot handoff folder Blender writes (world-space f64 placement, object-local GLBs, terrain, placement layer); the packager in `stb-stbg` assigns chunks and writes the package; a headless Godot project (`tools/stbg_tool/`) drives it through a `*_api.rs` bridge, reports with the progress-file lines and exit codes of the kn5 package, and load-checks every GLB and image with Godot's runtime loaders. Built against a synthetic handoff fixture made in tests, since Blender does not write one yet.
3. **Export: Godot 4.8 pinned for the plus tool** (STBG-15, part of TP-144). A second pin block for 4.8 and a CI job that runs the tool headless on the fixture.
4. Blender side, other threads (`blender_plus/`): STBG-1 (rule 9 wording), STBG-4 to STBG-7 (master scene), STBG-9 and STBG-10 (Blender writes the handoff). The handoff spec from slice 2 is their contract.
5. **TP-145**: the editor's polished export runs the tool (owned by the export runner thread; gated on Matt's AC test).
6. Runtime: STBG-2 (texture streaming spike), STBG-11 (load a .stbg in Godot 4.8), STBG-13 (lighting and look), STBG-12 and STBG-17 (terrain), STBG-14 to STBG-16 (vegetation), STBG-18 and STBG-19 (physics surface, feedback), STBG-20 (canary, migrations), STBG-21 (budgets), then STBG-24 and STBG-23 (preview camera and exe) last.

Sonnet-sized: slices 3 and 5, and the runtime feature slices once the loader exists. Opus-sized: this slice's format, slice 2's packager and chunking, STBG-18.

## Follow-ups

- STBG-3 open items: the lap length cap (about 100 km suggested; not enforced) and how Formula Libre physics stores positions.
- STBG-8 also lists stb-plus validate support; `stbg-check` covers it for now, and stb-plus can call it when STBG-9 lands.
- Format additions planned for later minor versions: grass maps detail (STBG-15), physics road heightfield (STBG-18), dynamic objects (STBG-19), impostor atlas layout (STBG-14).
