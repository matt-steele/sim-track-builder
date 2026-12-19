# Export: Godot runtime loads three-tier grass

- **2026-12-19: Tiers are near blades, mid clumps and far patches, each one multimesh switched by visibility range; grass map bytes are density, height (x 0.6 m) and tint.** Alternatives: shader-driven grass; the STBG-14 blade .glb; a format 0.3.0 grass block. Why: needs no format change (the 0.2.0 grass maps already exist), runs on the 4.8 pin, and the blade .glb has no manifest entry yet, so the add-on builds simple blade meshes itself.
- **2026-12-19: Grass stands on the terrain height map and is skipped with an error when there is no terrain.** Alternatives: raycast onto the Terrain3D node; flat grass. Why: the maps share the terrain grid, and sampling the height map works with or without the Terrain3D extension.
