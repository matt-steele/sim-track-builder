# Cholla Ridge work packet for the Blender polish project

Schema: **stb-intermediate 0.1.0 (draft)**. The JSON validates against `stb-intermediate.schema.0.1.0.json`, which is a byte copy of `../../schema/stb-intermediate.schema.json`. The schema is untouched.

Source: Cholla Ridge **revision 2** (the approval track, 16 Dec), built from `sim-track-builder` commit `d06b9fd`.

## Contents

| File | What it is |
| --- | --- |
| `cholla_ridge.stb-intermediate.json` | The contract document: resolved centreline (1,712 samples, 3,210.194 m lap), 30 elements, 26 kerbs, 7 walls, 34 areas, pit lane, grid, timing, terrain, sky, 5 tree bands, `physics`. |
| `terrain_heights_f32le.bin` | Sidecar named by `terrain.heightmap`: 160 x 153 float32 little-endian heights, metres, row by row from the south-west node. |
| `cholla_ridge_ac.zip` | The AC export folder, files at the zip root like the fixtures (`cholla_ridge.kn5`, `models.ini`, `data/`, `ai/`, `ui/`, `map.png`). Built from the photo-free track below. The JSON's `physics.kn5` and `physics.surfacesIni` are paths inside this zip. |
| `cholla_ridge_photofree.stbtrack` | Revision 2 with the aerial removed (see below). Opens in the editor. |
| `stb-intermediate.schema.0.1.0.json` | The schema the JSON conforms to. |
| `provenance/` | How the JSON was made (throwaway; see the end). |
| `SCHEMA-GAPS-v0.1.1.md` | Gaps found in the draft schema. Proposals only. |

## The aerial photo is not in this packet

The approval track's `.stbtrack` embeds a Google aerial (`assets.img-aerial-site`, about 5.8 MB) and uses it as the tracing background and as the ground colour (`groundMaterial: site_photo`). In this packet:

- the asset and the `background` entry are removed, and `groundMaterial` is `scrub` (the editor's photo-free desert ground);
- the AC zip was rebuilt from that file, so the ground textures are the bundled CC0 library, not photo-derived. No `.stbtrack` or image from the original is inside it, and `map.png` and `ui/*.png` are generated from the layout;
- **Ground colour:** the photo-free packet has no site-specific ground colour. Anything that needs a per-area colour (the desert's patchy tone) must use the fallback: scrub/dry-dirt style materials and the `areas` surfaces. If the Blender side needs real ground colour, that needs a licensed or open source (for example Sentinel-2) later, not the photo.
- **Terrain heights stay in (Matt, 17 Dec: "it's fine to keep the topo image in there").** They are the same heights as the vetted fixture `fixtures/stbtrack/cholla_ridge.stbtrack`: the author's interpretation of a shaded-relief image for an invented site at 34.90 N, 117.85 W, not a survey.

## Conventions the Blender side needs

- Positions are the kn5 world frame: metres, Y up, x east, z south (plan north = -z). `s` is metres from the start line (the `AC_START` line, layout `startLineM` 95 on element `e3`), in driving order. Closed lap: the last sample is not repeated at `s = lapLengthM` (gap 1.5 m to the first sample).
- `centreline.samples[].p` is the road surface centre; `side` is the unit vector to the left. `profile` (25 columns, `u` -1 right edge to +1 left edge) is given only where the road is not flat; `crossSlope` is omitted because every sample is 0 on this track.
- Markers (`grid.slots`, `pitLane.boxes`, `timing.gates`, `grid.hotlapStart`) were read from the dummy nodes of `cholla_ridge.kn5`. Their `forward` is the matrix z row.
- `kerbs[].sRange`, `walls[].sRange`, `elements[].sRange`, `scenery[].sRange` are lap distances from the start line; `to < from` means the range wraps over the line.
- `areas[].outline[].p` is computed from the centreline frames (road edge + `offsetM` along `side`) and matches the core's outer polyline to the median within 1 cm, worst point 1.2 m (smoothed corners). Treat it as the author's intent, not the solved boundary; the solved ground is in the physics meshes.
- `terrain.heightmap.originM` is the south-west node as plan (east, north); world z = -north. Heights are already relative to the datum. The grid's origin and axes were read from the core, not verified in Blender.

## What the Blender side should do with it

1. Check `schema.version` major is 0, read the JSON, validate it against the pinned schema.
2. Open `cholla_ridge_ac.zip`: leave the physics meshes alone (names matching `^[0-9]+[A-Z-]+`, such as `01ROAD1`, `01KERB235`, `01WALL1`; byte hash them, do not rename or rebuild). The visual-only meshes are `TREES_n`, `MARKS1/2` and the markers.
3. Rebuild the visual road from `centreline.samples` (with `profile` and element ids), conforming to the physics road within `heightToleranceM`; kerbs, walls and areas from their ids and `sRange`.
4. Terrain from `heightmap` plus the physics ground; scatter replaces `scenery` bands if wanted.
5. Use the photo-free ground materials; do not look for the aerial. The first-slice goal is a `.blend` plus the list of what is missing for a `.kn5` export.

## About `provenance/`

The editor has no intermediate exporter yet. `build_json.py` reads two dumps: a patched build of `stb-core` (`probe-harness.patch` prints the exported centreline frames, kerb spans, pit lane and area outlines as JSON, nothing else changed) and a kn5 node dump (`kn5dump.rs`). The patch was never committed anywhere; no PR was opened. When `stb-export intermediate` exists, regenerate and replace this packet.
