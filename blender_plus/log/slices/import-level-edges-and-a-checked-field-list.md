# Import: level edges and a checked field list

**Done when:** Import edges use a level unit side vector, every import helper has a direct test, and a test fails when a stage reads a field missing from READERS; packages byte-identical

**Tickets:** T-115 follow-up.

**Stack:** not opened yet.

## What changed

- `source.road.level_sides`: the centreline's `side` (given or UP x forward) loses its height and is scaled to unit length, as the road build's `left_vector` does, so kerb, wall and tree band curves sit a full half width out on banked or sloping samples.
- `tests/test_source_helpers.py`: direct tests for the racing line, pit lane, terrain curve, timing gate, marker and image helpers, and the levelled side.
- `tests/test_source_readers.py`: plans each fixture through a document that notes every field asked for; fails naming any field missing from `READERS`.

## Status

Unit tests pass; fixtures already carry level unit sides, and STB source is excluded from render, so packages are byte-identical.

## Next

Blender-only reads (`schema` in check_version, `meta.trackId` in the export step) are not traced; they are in `READERS` by hand.
