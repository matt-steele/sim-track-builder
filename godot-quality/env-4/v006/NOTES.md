# env-4 (Tropical) v006
- **Relief bug fixed:** v001 to v005 silently had no terrain relief (roughness 0.6 made the hills "too steep", so the editor dropped them and the land was flat). Now height 40 m, hill size 300 m, roughness 0.45 (steepness about 0.35).
- Water level -4 m (was 2.0), so it fills low ground between the hills instead of flooding a flat tile. Shape a real shoreline next once the relief is seen.
- Water shader: normal-map waves with sun glitter and crest foam (no vertex displacement), depth gradient (depth fade 4 m).
- Volumetric fog density 0.006 over 60 m (was 0.02 over 200 m) for fps; saturation 1.3, contrast 1.1, sun at 15:00 for a warmer light.
- Merged overnight/common: textured trees (Forest's fix), cheaper SSAO defaults, culling.
Please check: land and water balance, fps at line_00/line_40/line_60 (v005 lows 99 to 119), tree appearance.
