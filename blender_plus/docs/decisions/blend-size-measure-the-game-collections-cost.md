# Blend size: measure the Game collection's cost

- **2026-12-18: No code change.** Alternatives: compress on save (already zstd, 0 MB), drop Game's corner UV layer (3 MB, 2%), share meshes and images (about 60 MB but needs import/compose modules, out of this ticket). Measured savings from the allowed save-step are too small to justify touching game.py.
