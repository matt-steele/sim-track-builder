# Export: Godot runtime loads tunnels and cliffs (STBG-17)

- **2026-12-19: 2026-12-19: Without Terrain3D, a terrain with holes gets a triangle-mesh collision body that skips every grid square touching a hole.** Alternatives: HeightMapShape3D with NaN heights; ignore holes in the fallback. Why: a heightmap shape cannot have gaps, so a tunnel mouth would stay solid; the dropped square matches the one Terrain3D stops drawing.
