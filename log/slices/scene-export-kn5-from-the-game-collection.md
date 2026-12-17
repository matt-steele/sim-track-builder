# Scene export: kn5 from the Game collection

**Done when:** The Blender build writes every kn5 from the Game collection of the saved .blend, and the package is byte-identical to the plan path's on every fixture

**Tickets:** T-114.

**Stack:** #108 (merged), PR 2 from the same branch after it.

## What changed

- PR 1: `stb_plus.scene` (new category, no Blender) turns each kn5 record into plain
  records and float32 vertex parts and back; `stb_plus.blender.game` realises kn5 files
  into the hidden Game collection and `game_read` reads them back. Tests that need
  Blender live in `tests/blender/` and run inside the pinned Blender
  (`scripts/blender/test.sh`, a CI step in the Blender job and a `check-all.sh` gate).
  Every fixture kn5 (Cholla, Larkspur, both Aurelia exports) comes back byte for byte
  from a saved and reopened .blend.
- PR 2: `build.package_compose.compose_package` gives the finished models (stages,
  LODs, trim) and `export.write_package` writes and checks a composed package;
  `export_package` is the two in a row. The Blender build gains `compose` and `game`
  steps before saving, reads Game back from the reopened file in `check`, and writes
  the package from it (`kn5From: "Game"` in the report). The physics hash check is
  unchanged: it reads the written package back from disk. Review notes from #108:
  a Game child collection without a record and an out-of-range index are refused,
  the rerun test counts every datablock kind, and Blender tests run once in CI (the
  gates job, through `check-all.sh`).

## Status

Cholla and Larkspur: the Blender build's package (no bake) is byte-identical to
`stb-plus export`'s, file for file, and the reopened .blend's Game writes the same kn5
bytes (`tests/blender/test_scene_export.py`, about 10 minutes on 4 cores).

## Next

- Coverage gates for `stb_plus.blender` once its other modules have tests in
  `tests/blender/` (the dev bible's engine-hosted suite).
- Slice 2 (Import) fills the scene from the packet; later slices replace what fills
  Game with bakes and LODs made in Blender, and retire the plain path.
