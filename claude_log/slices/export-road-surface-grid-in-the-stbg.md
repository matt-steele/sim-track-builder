# Export: road surface grid in the .stbg (STBG-18)

**Done when:** docs/stbg/0.2.0 specifies the road heightfield and surface-id grid in track space (s along the racing line, t across it); stbg-check rejects a broken one (header, size, columns, coverage of the racing line, surface ids) with the field named; a grid built from a RoadSource reads back through the sampler (STBG-18)

**Status:** in review (one PR)

## What exists now

- Spec: `docs/stbg/0.2.0/` (copy of 0.1.0 plus the optional manifest key `road_surface`, the `physics/*.bin` file `STBR` layout, schema, example). Track space: `s` metres along the racing line, `t` metres to its right (`forward x up`). Heights are offsets from the racing line's Y at the same `s`, so they stay small float32 anywhere in the 25 km world. Surface ids index the manifest's `surfaces`; 255 is none (off the road).
- Code (`crates/stb-stbg`, engine-free): `manifest::RoadSurface`; `road_surface` (file codec `RoadGrid`), `road_surface::sample` (`RoadSampler`: bilinear height over on-road corners, nearest surface, wraps on a closed lap), `road_surface::build` (`RoadSource` trait, `build_grid`, `expected_columns`, `expected_rows`); `check/road.rs` (columns cover the lap, grid covers t = 0, cell limit 16 M, file size, header, finite heights, surface ids known). `FORMAT_VERSION` and `READER_VERSION` are 0.2.0; a 0.1.0 package still reads.
- Not done here: the producer. The headless Godot plus tool (STBG-22) or the Blender handoff implements `RoadSource` from the finished road, using STBG-7's racing frames (`stb_racing_frames`); that frame set is built on a full build only, not yet on the edited-scene path. The runtime reader (STBG-19) calls `RoadSampler`.
- Decisions: `claude_log/decisions/export-road-surface-grid-in-the-stbg.md`.

## Follow-ups

- STBG-22: build the grid from the finished road mesh via `RoadSource` and write `physics/road_surface.bin`.
- STBG-19: read it for the sim's physics (it needs the surface properties in `surfaces`).
- Banked or cambered roads: heights are along world Y, so a very steep wall reads as a column of nearly equal `s,t` cells; a later minor version can add a normal map if STBG-19 needs one.
