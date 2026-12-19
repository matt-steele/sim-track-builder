# Export: .stbg viewer opens a package on Windows

- **2026-12-19: viewer/ is its own Godot 4.8 project that links godot/addons/stbg_runtime and stbg_viewer, launched by scripts/windows/launch-viewer.ps1 (no machine paths; fetches the pinned 4.8 itself).** Alternatives: run the editor project on 4.8 (shared .godot cache with 4.7, stb_godot extension mismatch); a CI-built exe artifact. Why: pure GDScript, no Rust build, own cache, uses the pinned 4.8 chosen for the preview player. Reverse: delete viewer/.
