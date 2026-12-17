# Scene export: kn5 from the Game collection

**Done when:** The Blender build writes every kn5 from the Game collection of the saved .blend, and the package is byte-identical to the plan path's on every fixture

**Tickets:** T-114.

**Stack:** not opened yet.

## What changed

- PR 1: `stb_plus.scene` (new category, no Blender) turns each kn5 record into plain
  records and float32 vertex parts and back; `stb_plus.blender.game` realises kn5 files
  into the hidden Game collection and `game_read` reads them back. Tests that need
  Blender live in `tests/blender/` and run inside the pinned Blender
  (`scripts/blender/test.sh`, a CI step in the Blender job and a `check-all.sh` gate).
  Every fixture kn5 (Cholla, Larkspur, both Aurelia exports) comes back byte for byte
  from a saved and reopened .blend.

## Status

## Next

- PR 2 (after #103 and #104 merge, they share `export.py` and `plan.py`): split
  `export_package` into composing the finished models and writing the package; the
  Blender build realises the finished models into Game before saving and writes the
  package from the reopened file's Game. Prove the package is byte-identical to
  `stb-plus export` on Cholla and Larkspur.
- Follow-up: coverage gates for `stb_plus.blender` once its other modules have tests
  in `tests/blender/` (the dev bible's engine-hosted suite).
