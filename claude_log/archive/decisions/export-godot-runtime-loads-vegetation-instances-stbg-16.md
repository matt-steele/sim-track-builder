# Export: Godot runtime loads vegetation instances (STBG-16)

- **2026-12-20: Instance sets use the Terrain3D instancer only when the terrain node is Terrain3D, otherwise one multimesh per LOD with visibility ranges.** Alternatives: require Terrain3D; always use multimeshes. Why: Terrain3D is not pinned in CI yet, so the fallback keeps the load testable; switch distances come from the best mesh's lod_group since the format has no per-set distances.
