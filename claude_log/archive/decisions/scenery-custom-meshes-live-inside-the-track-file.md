# Scenery: Custom meshes live inside the track file

- **2026-12-19: Meshes are saved packed (base64 of little-endian arrays, PNG textures) in the customAssets field, only those some item uses, at most 32 meshes and 200000 triangles each, and shared by every copy.** Alternatives: JSON number arrays (several times larger); a sidecar folder next to the track (breaks when the file moves). Why: a track must open anywhere, undo snapshots share the meshes through Arc, and an unused mesh does not bloat the file.
