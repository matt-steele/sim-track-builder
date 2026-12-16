# Road mesh and materials: better look without photos (T-175)

**Done when:** an export's road macro darkens along the AI line, more into braking zones and fast corners, it passes stb-validate, and the 3D preview shows the same wear at the same place

**Status:** in progress

## What exists now

- The 3D preview draws a circuit's road from the export's lap start (`Editor::export_lap`,
  `TerrainSession::set_lap`, `lap_frames`), so its road atlas pieces match the export's.

## Follow-ups

- Terrain colour drift and baked ambient shadow (the rest of T-175).
