# .stbg handoff folder 0.1.0

What headless Blender writes and the `.stbg` packager reads (STBG-22). It is the contract
for Blender-side tickets STBG-4 to STBG-7, STBG-9 and STBG-10. Pipeline (Matt, 18 Dec): the
editor writes the Blender packet; headless Blender builds the ground truth; Blender writes
the kn5 and/or this handoff; the headless Godot plus tool packs it into the `.stbg`.

The handoff is the package **before chunking**. Blender works in the world frame and never
needs the chunk grid: the packager picks chunks, rebases to float32 and writes
`manifest.json` ([`../0.2.0/FORMAT.md`](../0.2.0/FORMAT.md)).

## Folder layout

```
<track id>.stbg-handoff/
  handoff.json         required; follows handoff.schema.json
  meshes/*.glb         glTF 2.0 binary in object space (copied unchanged)
  placements/*.bin     f64 world transforms of instance sets (layout below)
  textures/*.png|exr   copied unchanged
  maps/*.png|exr       copied unchanged (terrain height EXR, material, colour, hole, grass)
  impostors/*.png      copied unchanged
  physics/*.bin        road surface grid (STBR layout of FORMAT.md), copied unchanged
```

Same rules as the package for names (`[a-z0-9_.-]`), extensions and "no Godot files". Only
plain files: no links, no subfolders. `placements/` is the one folder the package lacks.

## handoff.json

The same keys as the manifest, except the packager owns the chunk grid:

| Key | Notes |
| --- | --- |
| `handoff_format` | Always `"stbg-handoff"`. |
| `handoff_version` | `"0.1.0"`. Same major version, no newer minor, as for the package. |
| `generator` | The Blender tool; the packager writes its own into the manifest. |
| `track`, `world`, `surfaces`, `materials`, `lod_groups`, `racing_line`, `timing`, `spawns`, `cameras`, `lighting`, `terrain`, `road_surface`, `vegetation` | Exactly the manifest's shape and rules, copied into the manifest unchanged. Positions are f64 world metres, Y up (the kn5 frame). `world.chunk_size_m` sets the grid. Paths name files in this folder. |
| `meshes` | Placed meshes (below). No `chunk`, no `offset`. |
| `instances` | Instance sets for the whole track (below). No `chunk`. |

No `chunks`, `format`, `format_version` or `min_runtime_version` (the packager writes them).

### Placed mesh

`id`, `file`, `role`, `render`, `collision`, `surface`, `materials`, `lod_group`, `lod` as in the
manifest, plus:

- `position`: f64 world position of the glTF's object-space origin.
- `bounds_min`, `bounds_max`: object-space box of the vertices (float32).

The packager only **translates** a mesh: its chunk is the square holding `position.x, z`, and
its manifest `offset` is `position - chunk.origin`. Blender applies any rotation and scale to
the vertices before writing, and splits very large meshes (terrain, long road) into tiles so
each fits its chunk bounds (chunk-local boxes may overhang the square by up to half a chunk;
the checker names a mesh that does not fit).

### Placed instances

`id`, `species`, `count`, `mesh_lods`, `impostor` as in the manifest, plus
`file`: `placements/<name>.bin`. Each transform is placed by its **origin**; the packager makes
one manifest set and one buffer per chunk it lands in, named `<id>_<chunk id>`. The first mesh
in `mesh_lods` bounds every instance (its eight corners go through the transform), so it must
be one of `meshes`; it need not be drawn at its own position, but it adds to its own chunk.

### Placements file (`STBP`)

Little-endian, like the instance buffers but f64 and in world space:

| Offset | Type | Value |
| --- | --- | --- |
| 0 | 4 bytes | Magic `STBP` |
| 4 | u16 | Layout major version, 0 |
| 6 | u16 | Layout minor version, 1 |
| 8 | u32 | Count (equals `count`) |
| 12 | u32 | Floats per transform, 12 |
| 16 | f64 x 12 x count | 3x4 matrices in Godot `MultiMesh` order (`bx.x, by.x, bz.x, o.x, bx.y, ...`), origin in world metres |

The file is exactly `16 + 96 * count` bytes and every number is finite.

## Chunking

For each mesh and instance the packager takes its world box (mesh: bounds moved by
`position`; instance: the species mesh's bounds through the transform), puts it in the chunk of
its origin, and unions the boxes per chunk. A chunk's `origin` is the square's centre at the
middle of its height range; its bounds are the union relative to that origin, subtracted in f64
before narrowing to float32 (STBG-3). Chunks and sets come out in a fixed order, so the same
handoff always gives the same package.

## What the Godot tool does with it

`stbg-pack <handoff> <out.stbg> [--progress file]` (engine-free, `crates/stb-stbg`) and the
headless Godot tool (`tools/stbg_tool/`) both run the same job: pack, check with the
`stbg-check` rules, then load every `.glb` and image the package holds (the Godot tool uses
the engine's own loaders; the command skips this step). They share the kn5 package's contract:

- Progress file, one line per event: `STEP <n>/<total> <label>`, then `DONE <report file>` or
  `FAILED <reason>`; a run that ends without either crashed.
- Exit codes: 0 passed, 1 the package has errors, 2 the job could not run (unreadable handoff,
  output folder not empty). Warnings do not fail a run.
- Report: `<out>.report.json` with counts and one text line per finding.
- The output folder must not exist or must be empty; the tool never merges into a package.

## Not in 0.1.0

- Streaming textures (`.stex` per target format, STBG-2) need a package layout change; see the
  slice note. Until then textures ship as PNG or EXR.
- Rotated single placements: bake the rotation into the vertices, or use a one-instance set.
- Packing the folder into one file.
