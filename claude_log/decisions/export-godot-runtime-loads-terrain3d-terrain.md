# Export: Godot runtime loads Terrain3D terrain

- **2026-12-19: Terrain3D optional at runtime: build Terrain3D data in plain GDScript and create the Terrain3D node through the adapter only when ClassDB has it; otherwise a HeightMapShape3D collision body is built from the same height map.** Alternatives: vendor the Terrain3D binary and require it in CI; skip terrain without the extension. Why: the release asset cannot be fetched or hash-pinned from this session, and the add-on stays loadable and its heights checkable on a bare 4.8 build; the Terrain3D pin follows once it can be fetched.
