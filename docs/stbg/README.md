# .stbg: the Godot-native track format

A `.stbg` is the track package Sim Track Builder writes for Formula Libre's own Godot
renderer, alongside the `.kn5` package for Assetto Corsa. Both come from the same Blender
ground-truth scene. A `.stbg` holds only open, engine-neutral data (JSON, glTF, PNG, EXR and
a documented binary layout), so a Godot upgrade never invalidates a track: the runtime
builds its own resources when it loads one.

| Version | Folder | What changed |
| --- | --- | --- |
| 0.3.0 | [`0.3.0/`](0.3.0/FORMAT.md) | Adds the optional environment look to `lighting`: `post` (tone mapping, light strength, sky colours, SSAO, fog, glow, grading, instance culling) with its `water` block, and `ground` (ground-shader overrides and `shader_classes`). A 0.2 package still loads: nothing in it changes. |
| 0.2.0 | [`0.2.0/`](0.2.0/FORMAT.md) | Adds the optional `road_surface` (STBG-18): the road heightfield and surface-id map in track space (along the racing line, across it), in `physics/*.bin`. A 0.1.0 package is still read. |
| 0.1.0 | [`0.1.0/`](0.1.0/FORMAT.md) | First version (STBG-8): folder layout, manifest schema, chunk origins in f64 with chunk-local float32 meshes and instances, instance buffer layout, materials as intent, racing line and timing by distance along the lap. |

Each version folder holds `FORMAT.md` (the layout and every rule a schema cannot express),
`manifest.schema.json` (JSON Schema 2020-12) and `examples/`.

Rules for changing it:

- Semver in the manifest's `format_version`. The runtime refuses another major version and
  reads every older minor version of its own major through migrations (STBG-NFR-3): the
  runtime's `loader/manifest_migrations.gd` has one step per minor version and upgrades a
  manifest to the current shape on load, so adding a minor version means adding its step. Adding
  an optional field or a new material class is a minor change.
- A published version folder is never edited. Change the format by adding the next folder.
- The format is defined here, not in `docs/schema/` (the editor-to-Blender contract): it is
  an output format, read by the Formula Libre runtime and checked by `stbg-check`.
- The code that reads and checks it is `crates/stb-stbg`; its tests check the schema file,
  the example and the material class list against the code.

## Handoff folder

[`handoff/`](handoff/HANDOFF.md) specifies the folder headless Blender writes for the packager
(`stbg-pack`, the headless Godot tool): the package before chunking, with world-space f64
placement and object-space meshes. It is versioned on its own (`handoff_version`).
