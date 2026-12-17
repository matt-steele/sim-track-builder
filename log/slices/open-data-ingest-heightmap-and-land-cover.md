# Open data ingest: heightmap and land cover for a track's bounds

**Done when:** `stb-plus ingest DOC.json` writes a cached artefact with heights (Copernicus DEM GLO-30) and land-cover classes (ESA WorldCover) on a grid covering the track plus a margin, tested offline through a fake fetcher, with an opt-in live test that passes at Cholla's anchor.

**Tickets:** T-23 (foundation), T-24 (GeoTIFF reader and DEM heights), T-25 (land cover, stage and CLI). Requirements FR-18, FR-20, FR-24, NFR-4, NFR-12.

**Stack:** three PRs, each based on the one before.

1. `stb_plus.ingest`: tangent-plane geodesy, the track's grid, the fetch wrapper with its offline fake, the artefact files and the input-hash cache (T-23).
2. Cloud-optimised GeoTIFF reader (ranged reads, deflate, predictors) and Copernicus DEM heights on the grid (T-24).
3. ESA WorldCover classes, the ingest stage, `stb-plus ingest`, the opt-in live test (T-25).

## Status

- PR 1 written; all gates pass locally.

## Next

- USGS 3DEP (finer heights in the US; LZW-compressed tiles) and OSM land use (needs an Overpass host) are follow-ups, not in this slice.
- Tier 2 terrain and scatter stages read the artefact.
