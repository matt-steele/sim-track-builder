# Scenery: library models for structures

- **2026-12-20: A library model's LOD is a swap distance on kn5 meshes: the high boxes get lod_out and one low outline box gets lod_in.** Alternatives: separate LOD nodes, a per-structure LOD setting. Why: kn5 meshes already carry lod_in and lod_out, and Blender maps the same id to its _lod1 group.
- **2026-12-20: Snap comes from the model by setting onRoad; no new snap field.** Alternatives: a Snap enum on Structure. Why: T-253's onRoad already does the standing and a second field would be a second source of truth.
