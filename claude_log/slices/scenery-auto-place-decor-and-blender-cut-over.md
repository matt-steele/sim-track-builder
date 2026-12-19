# Scenery: Auto-place decor and Blender cut-over (T-271, T-272, T-273, T-274)

**Done when:** Auto-place on Cholla Ridge makes the same kinds and similar positions as the Blender props step did (differences logged), a moved item survives a second Auto-place, scatter keeps clear of decor, and Blender no longer contains placement code or tests for it.

**Status:** in progress

## What exists now

### T-271 audit: what leaves `blender_plus` (done from reading the code, 19 Dec)

| File (under `blender_plus/`) | Does | Fate |
| --- | --- | --- |
| `src/stb_plus/props/slots.py`, `track.py`, `place.py`, `fit.py`, `config.py`, `props/placement.json` | Where each rule wants a prop, road frames and corners, fitting on built ground, the rules file | Leaves: ported to Rust Auto-place (T-272), then deleted with their tests (`test_props_place.py`, `test_props_rules.py`, `props_oval.py`) |
| `props/check.py` (board distance and keep-out checks) | Checks Blender's own placement | Leaves with placement; the editor's Auto-place report replaces it |
| `library/glyphs.py`, `hoardings.py`, `signs.py` (face drawing) | Draw sign and hoarding faces headless | Leaves: the editor draws faces (slice 1 strokes in `scenery/glyphs`); Blender keeps only weathering of the supplied face |
| `props/meshes.py`, `shadows.py`, `library/models*.py`, `props_*.py`, `catalogue.py`, `shaders.py`, `textures.py`, `mesh.py` | Library art, merge, contact shadows, materials | Stays: becomes "read decor list, fit art to each item's transform" |
| `build/dressing.py`, `service/` (marshal spurs) | Calls `build_props`, leads spurs to marshal posts | Stays, but reads marshal posts from the decor list instead of `build_props` |
| `scatter/` | Vegetation and rocks | Stays; its keep-out gains the decor footprints (T-274) |

Order of work: Rust Auto-place first (nothing breaks), then the Blender reader, then deletion.

## Follow-ups

- <Anything left open, or "None".>
