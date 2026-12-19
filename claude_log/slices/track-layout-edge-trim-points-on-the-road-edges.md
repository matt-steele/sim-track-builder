# Track layout: edge trim points on the road edges

**Done when:** left and right road edges can each take curve points that trim the road's width by a few metres between the centreline and the exported road mesh, edited on the map, saved and undone, with the centreline and racing line unchanged

**Status:** merged (this PR)

## What exists now

Each road edge can take trim points (`stb-core::trim`): at a station the edge moves out (positive) or in (negative) by up to 3 m, with a smooth monotone curve between points that fades to nothing 30 m beyond a run of points. Saved as `edgeTrims` (side, station, trimM); an undoable edit (`editor/trim.rs`, `trim_state.rs`), a drag is one undo step. The trim is a stage between the centreline layout and the road mesh: `LayoutSample` gets `trim_left` / `trim_right` (filled by `apply_edge_trims` after each layout build, and after each trim edit), `LayoutSample::frame()` carries them into the centreline frames (so the road mesh, kerbs, edge lines and land sources follow), and `edge_m(side)` gives the trimmed edge for the map, walls, kerbs and tree bands. The centreline, `half_width`, the racing line and stations never change. In the app: the Road edges tool (key N): Add edge point, click beside the road, drag the diamond in or out and along; right-click removes.

## Follow-ups

- Pit lane, grid boxes, sector lines, the elevation section and the profile slices still use the untrimmed `half_width`; trims are subtle, so they sit on the untrimmed edge for now.
- Free-placed walls (not tied to the road edge) are the next slice.
