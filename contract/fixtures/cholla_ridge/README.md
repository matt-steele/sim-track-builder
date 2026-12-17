# Cholla Ridge Circuit: Blender Toolkit work packet

Schema: **stb-intermediate 0.1.3**. Written by Sim Track Builder's File > Export to > Export to Blender Toolkit (or `stb-export blender`).

## Contents

| File | What it is |
| --- | --- |
| `cholla_ridge.stb-intermediate.json` | The contract document: the resolved centreline, elements, kerbs, walls, areas, pit lane, grid, timing, terrain, sky, tree bands and the physics mesh list. |
| `terrain_heights_f32le.bin` | Sidecar named by `terrain.heightmap`: float32 little-endian heights, metres. |
| `stb-intermediate.schema.0.1.3.json` | The schema the contract document follows. |
| `cholla_ridge_ac.zip` | The AC1 export folder, files at the zip root. `physics.kn5` and `physics.surfacesIni` are paths inside it. |
| `cholla_ridge.stbtrack` | The save the packet was built from, aerial photo included. Opens in the editor. |
| `README.md` | This file. |
| `SHA256SUMS` | SHA-256 of every file above, for `sha256sum -c`. |

The contract has 1712 centreline samples over a 3210.194 m lap, 30 elements, 26 kerbs, 7 walls and 34 areas.

## Conventions

- Positions are the kn5 world frame: metres, Y up, x east, z south (plan north is -z).
- `s` is metres from the start line (the `AC_START` line), in driving order. On a closed
  lap the last sample is not repeated at `s = lapLengthM`.
- `centreline.samples[].p` is the road surface centre and `side` is the unit vector to the
  left. `profile` (25 columns, `u` -1 right edge to +1 left edge) is given only where the
  road is not flat.
- Markers (`grid.slots`, `pitLane.boxes`, `timing.gates`, `grid.hotlapStart`) were read
  back from the dummy nodes of the exported kn5. Their `forward` is the matrix z row.
- `sRange` of kerbs, walls, elements and tree bands is a lap distance range; `to < from`
  means the range wraps over the start line.
- `areas[].outline[].p` is where the author put each boundary point, placed on the road
  frames. `areas[].resolved` is the boundary the core solved the ground from.
- `terrain.heightmap.originM` is the south-west node as plan (east, north); world z is
  minus north. Rows run south to north. Heights are float32 little-endian, metres,
  already relative to the datum.

## What the Blender side does with it

1. Check `schema.version` has the major version you pin, read the JSON and validate it
   against the schema file in this folder.
2. Open the AC zip. Leave the physics meshes alone: names matching `physics.meshNamePattern`
   (such as `01ROAD1`, `01KERB235`, `01WALL1`) are listed in `physics.meshes`; hash them,
   do not rename or rebuild them. The visual-only meshes (`TREES_n`, `MARKS1`, the markers)
   may be replaced.
3. Rebuild the visual road from `centreline.samples` (with `profile` and element ids),
   conforming to the physics road within `physics.heightToleranceM`; kerbs, walls and areas
   from their ids and `sRange`.
4. Terrain from `terrain.heightmap` plus the physics ground; scatter may replace
   `scenery` bands.
5. When `aerialPhoto` is present, drape the image file it names over the terrain at the
   placement given there, as a reference or ground colour source.

## Aerial photo

This track has no aerial photo.
The id of this track is `cholla_ridge`.
