# Terrain: hill crests and report

**Done when:** on Cholla r2 the document's hills beyond the editor's ground show smooth crests against the sky (no saw-tooth), and the build and export reports say what terrain was built, from what data, and whether its seams passed.

**Tickets:** T-76 (crests), T-74 (report). From the fixture QA.

**Stack:** one PR, after #54.

## Status

- Rings at most 10 m apart out to 400 m (the document's heightmap spacing); Cholla's terrain about 26,000 vertices; export passes.
- `terrain_report` in both reports.
