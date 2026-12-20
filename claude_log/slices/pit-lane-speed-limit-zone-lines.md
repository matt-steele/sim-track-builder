# Pit lane: speed limit zone lines (T-283)

**Done when:** the pit lane shows a white line across it at each end of the speed limit zone, in the 3D preview and the AC export, following lane edits and reversal

**Status:** in progress: write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

`pit::pit_paint` (`crates/stb-core/src/pit/paint.rs`) adds two white `LIMIT_LINE_LENGTH_M` (0.5 m) stripes across the lane at `shape.limiter`'s start and end. The export (`MARKS` meshes) and the 3D preview both read that paint, so they match, follow lane edits and reversal. A line width of zero turns them off with the other markings. Not yet checked in AC (Matt's test window).

## Follow-ups

- A look in AC for z-fighting and visibility of the lines.
