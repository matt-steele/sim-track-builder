# Scenery: Auto-place stands behind walls by their spans

- **2026-12-19: **2026-12-19: Items stand behind the farthest wall by starting the outward search past the wall's far face, not by probing built barrier meshes.** Alternatives: probe wall geometry like Blender. Why: the editor knows each wall's offset and span exactly, so the rule is cheap and exact.
