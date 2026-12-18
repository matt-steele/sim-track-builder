# Import: guarded side vectors and direct Blender tests

**Done when:** A zero-length or vertical side falls back to UP x forward (or fails naming the sample), add_marker and add_image have direct tests, and a found aerial photo loads; packages byte-identical

**Tickets:** T-115.

**Stack:** not opened yet.

## What changed

Follow-ups from the #120 review.

- `build.left_vector` (now public) guards a side with no level length: falls back to UP x forward, else raises naming the sample's `s`. `source.road.level_sides` uses it, so STB source edges and the road build share one rule.
- Direct Blender tests for `add_marker` and `add_image` (`tests/blender/test_source_items.py`), including a found aerial photo that loads by reference; a host test for `aerial_photo`'s success path.

## Status

One PR, merges onto main. Packages byte-identical (valid sides take the unchanged path).

## Next

None.
