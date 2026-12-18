# Scene export: baked AO through the Game collection

**Done when:** With the AO bake on, the Blender build's package from the Game collection is byte-identical to the in-memory plan export given the .blend's AO, on every fixture

**Tickets:** T-130.

**Stack:** one PR, from this branch.

## What changed

- `tests/blender/test_scene_export.py` gains a baked case per fixture: the Blender build
  with the AO bake, then the in-memory plan export (`planned`, the build's worn look with
  the AO read back from the saved `.blend`'s `stb_road_ao` image, `export_package`). Both
  packages and the reopened Game collection's kn5 bytes match file for file. The bake
  must have occluded something (min AO below 255, equal to the report's).
- No mismatch was found, so no export code changed.

## Status

Cholla and Larkspur, baked: byte-identical (about 6.5 minutes each on 4 cores, so the
Blender test step grows by about 13 minutes).

## Next

- If CI time matters, the separate Blender-test job can shard by fixture.
