# Open data ingest: heightmap and land cover for a track's bounds

**Done when:** `stb-plus ingest DOC.json` writes a cached artefact with heights (Copernicus DEM GLO-30) and land-cover classes (ESA WorldCover) on a grid covering the track plus a margin, tested offline through a fake fetcher, with an opt-in live test that passes at Cholla's anchor.

**Tickets:** T-23 (foundation), T-24 (GeoTIFF reader and DEM heights), T-25 (land cover, stage and CLI). Requirements FR-18, FR-20, FR-24, NFR-4, NFR-12.

**Stack:** three PRs, each based on the one before.

1. `stb_plus.ingest`: tangent-plane geodesy, the track's grid, the fetch wrapper with its offline fake, the artefact files and the input-hash cache (T-23).
2. Cloud-optimised GeoTIFF reader (ranged reads, deflate, predictors) and Copernicus DEM heights on the grid (T-24).
3. ESA WorldCover classes, the ingest stage, `stb-plus ingest`, the opt-in live test (T-25).

## Status

- PR 1 merged (#17).
- PR 2: GeoTIFF reader and GLO-30 heights. Live check at Cholla's anchor: 147 x 139 nodes at 10 m, heights 690 to 694 m (the real ground at 34.90 N, 117.85 W is a flat desert basin; the track's own relief is invented), 2 requests, 2.2 MB, about 2 s (#20).
- PR 3: WorldCover classes, the stage and `stb-plus ingest`. Cholla: 99.7% bare or sparse vegetation, 0.3% built-up; about 3 s fetched, 0.3 s cached. A check at a real circuit with varied ground (Laguna Seca's coordinates) gave heights 174 to 291 m and grass, built-up, trees, shrub and water in plausible shares.

## Next

- USGS 3DEP (finer heights in the US; LZW-compressed tiles) and OSM land use (needs an Overpass host) are follow-ups, not in this slice.
- Tier 2 terrain and scatter stages read the artefact.
