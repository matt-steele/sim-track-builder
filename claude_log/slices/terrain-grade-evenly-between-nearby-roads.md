# Terrain: grade evenly between nearby roads (T-164)

**Done when:** on Laguna Seca the ground between road edges up to 50 m apart grades evenly from one edge to the other with no dip, in the 3D preview and the AC export (ground-gaps passes), and the falloff is adjustable in the Land terrain card with defaults that improve existing tracks without edits

**Status:** in progress

## What exists now

- `stb-core::terrain::fill`: the gap fill inside `BlendAccumulator` (gap width from 8
  compass directions, straight grade across gaps up to `BlendSpec::gap_fill_m`). Used by
  the preview (`terrain::conform`, now node by node over `conform/index.rs`) and the
  export's land (`ground::land::seams`). On Laguna Seca the worst trough between road
  edges under 50 m apart went from 7.4 m to 0.2 m; the export passes `ground-gaps`.

## Follow-ups

- None yet.
