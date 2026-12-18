# Import: every packet input in the scene

**Done when:** A build's .blend holds every document input (curves with attributes, markers, images, settings) with its ids, and the report lists fields no stage reads yet; packages stay byte-identical

**Tickets:** T-115.

**Stack:** not opened yet.

## What changed

- New `source` category (no Blender): the document as curves, markers, images and settings in Blender's frame, plus which fields no stage reads yet (`READERS`).
- New `source` build step after `scene`: fills the STB source collection (one child per kind; curves with point attributes, empties, heightmap image, `stb_<field>` scene settings). Report gains `source` (counts, images, unused and absent fields, problems).
- Fields that land in the scene for the first time: `sky`, `terrain.relief/points/curves/source`, `areas` (outer and seam), `pitLane.boxes`, `grid.hotlapStart`, `structures`, `aerialPhoto`.

## Status

Unit and Blender tests pass; packages byte-identical (`tests/blender/test_scene_export.py` passes with the step in the build).

## Next

T-116 terrain reads `STB source` (heightmap image, relief setting, terrain points and curves) instead of the document; each stage that starts reading a field adds it to `stb_plus.source.READERS`.
