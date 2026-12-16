# Export: reversed tracks export without panicking (T-239)

**Done when:** Cholla Ridge reversed, with its curve-drawn areas, exports without a panic (T-239); a near-parallel seam can no longer panic the land triangulation

**Status:** in progress (one PR)

## What exists now

Reversing Cholla Ridge (34 curve-drawn areas) and exporting panicked in `spade`
(`cdt.rs:978`). The cause was not the reverse remap (`RunoffArea::reversed` is right: the
boundary matches the forward one to within sampling). The land's seams were added with
`add_constraint_and_split`; after reversing, an area's seam ran 0.4 mm beside the road edge
chain (the road mesh's chord against the area's true curve), and `spade` panics when it
splits such near-parallel constraints. Now `ground::land` makes its seams a planar graph
first (`pslg::planar_chains`, the open-chain twin of `planar_graph`, later chain's height
wins) and adds each segment only if `can_add_constraint`, so it can never panic.
Tests: `crates/stb-core/tests/reverse_areas.rs` with the photo-free fixture
`tests/fixtures/cholla-reverse-areas.stbtrack` (the approval track without its aerial or imported terrain).

## Follow-ups

- None. A segment `spade` still sees as crossing is skipped (a sliver of land may move), as the area triangulation already does.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
