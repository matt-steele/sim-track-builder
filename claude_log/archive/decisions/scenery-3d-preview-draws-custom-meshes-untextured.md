# Scenery: 3D preview draws custom meshes untextured

- **2026-12-19: The 3D preview draws a custom mesh's exact shape with the concrete wall material; its textures and a sign's picture show in the export and in the inspector, not yet in the preview.** Alternatives: textured preview materials (needs per-item materials in the preview mesh pipeline, which today has one material per wall kind). Why: the shape, size and placement are what the person edits; the textured preview is a follow-up.
