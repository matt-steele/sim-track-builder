# Scenery: Blender cut-over split to a follow-up slice

- **2026-12-19: **2026-12-19: The Blender cut-over (T-273: Blender places from the decor list, then placement and sign drawing are deleted with their tests) is a follow-up slice, not part of this PR.** Alternatives: one very large PR mixing Rust and about 1,000 lines of Python and test rewrites. Why: it touches no Rust, needs Blender-side checks, and keeps this stack reviewable; until it lands Blender still places its own props as well as the editor's.
