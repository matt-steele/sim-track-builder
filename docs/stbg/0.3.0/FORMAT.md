# .stbg format 0.3.0

Requirements: STBG-FR-7 to STBG-FR-12, STBG-NFR-7 (Godot-native strategy, 18 Dec 2026);
precision design from STBG-3 item 2 (stock float32 Godot, 25 km extent, f64 world
coordinates with chunk-local float32 geometry, distance along the lap for lap data).

## Folder layout

A `.stbg` is a folder named `<track id>.stbg/`. Packing it into one file can come later
without changing what is inside.

```
<track id>.stbg/
  manifest.json        required; follows manifest.schema.json
  meshes/*.glb         render and collision meshes, glTF 2.0 binary, chunk-local
  textures/*.png|exr   material maps, full resolution
  maps/*.png|exr       terrain and vegetation maps
  instances/*.bin      instance buffers (layout below)
  impostors/*.png      baked impostor atlases per species
  physics/*.bin        road surface grid in track space (layout below)
```

- No other top-level entry is allowed. Folders may be absent when empty.
- Files sit directly in their folder (no subfolders), with a lower-case extension from the
  list above. File names use `[a-z0-9_.-]` only, so they are the same on every platform.
- **No Godot resource files**, anywhere (STBG-FR-10): no `.tscn`, `.scn`, `.tres`, `.res`,
  `.import`, `.gdshader`, `.shader`, `.gd`, `.uid`, `project.godot` or `.godot/` folder.
  Materials ship as intent; the runtime add-on owns the shaders.
- Every file the manifest names must exist; every file present should be named by the
  manifest (an unnamed file is a warning, not an error).
- Paths in the manifest are relative to the package folder, use `/`, and never contain
  `..` or start with `/`.

## Frame and units

- Metres, seconds, degrees only where a field name says `_deg`.
- Right-handed, **Y up**, the same frame as the kn5 world and the editor's intermediate
  document: +X east, +Z south. glTF uses the same handedness and up axis, so meshes need no
  conversion.
- `forward` vectors point the way a car drives.

## World positions and chunks (precision)

Formula Libre runs on stock float32 Godot. Float32 keeps about 1 mm of precision out to
16 km from its origin, so the format keeps every world position in **f64** and every piece of
geometry in **float32 relative to a nearby chunk origin**.

- `world.chunk_size_m` (default 1000) divides the XZ plane into a square grid. Chunk
  `(i, k)` covers `x` in `[i * size, (i + 1) * size)` and `z` in `[k * size, (k + 1) * size)`;
  its id is `x<i>_z<k>` (for example `x-2_z3`), and its `origin` is the centre of that square,
  with `y` set to the chunk's reference height (the writer picks it, usually the middle of its
  geometry's height range).
- Chunk origins, the racing line, timing gates, spawn points and cameras are f64 world
  positions in the manifest (JSON numbers carry full f64 precision).
- Mesh vertices, mesh `offset`s and instance transforms are float32 and relative to their
  chunk's origin. A mesh's world position is `chunk.origin + mesh.offset + vertex`.
- A chunk's `bounds_min` and `bounds_max` (chunk-local) hold everything in it. Each must lie
  within `chunk_size_m` of the origin on X and Z (geometry may overhang its square by up to
  half a chunk, so objects never have to be cut at a chunk edge), and within
  `world.max_local_height_m` (default 2000) on Y.
- **Extent limit**: every chunk's world-space bounds lie inside a square of
  `world.extent_limit_m` (25000 in 0.1.0, the only value allowed) on X and Z. The lap length is
  not capped in 0.1.0 (STBG-3 open item).
- The runtime keeps a movable world origin (the `WorldOrigin` interface in `stb-stbg`), so
  origin shifting can be added without a format change: it subtracts the current origin from
  `chunk.origin` in f64 and only then converts to float32.

## Manifest

`manifest.json` is UTF-8 JSON following `manifest.schema.json`. Unknown fields are refused,
so a typo is an error that names the field. Top-level keys:

| Key | Required | Holds |
| --- | --- | --- |
| `format` | yes | Always `"stbg"`. |
| `format_version` | yes | Semver of this spec, `"0.1.0"`. |
| `min_runtime_version` | yes | Oldest runtime add-on version that reads this package. |
| `generator` | yes | `name` and `version` of the tool that wrote it. |
| `track` | yes | `id` (`[a-z0-9_]`), `name`, `closed` (lap or point to point), `length_m` (racing line length). |
| `world` | yes | `units` (`"metres"`), `up_axis` (`"+y"`), `extent_limit_m`, `chunk_size_m`, `max_local_height_m`. |
| `chunks` | yes | `id`, `origin` (f64 world), `bounds_min`, `bounds_max` (chunk-local). |
| `surfaces` | yes | Physics surfaces: `id`, `class` (material class), `friction`, `rolling_resistance`, `is_valid_track` (counts for track limits). |
| `materials` | yes | Materials as intent: `id`, `class`, `maps` (slot to texture path) and `params` (name to number or 3- or 4-number colour). |
| `meshes` | yes | `id`, `file`, `chunk`, `offset`, `role`, `render`, `collision`, `surface` (when `collision`), `materials` (glTF material name to manifest material id), `lod_group` and `lod`. |
| `lod_groups` | yes | `id`, `distances_m` (switch distance for each LOD after the first, ascending). |
| `instances` | yes | `id`, `species`, `file`, `chunk`, `count`, `mesh_lods` (mesh ids, best first), `impostor` (optional texture path). |
| `racing_line` | yes | `spacing_m` and `samples` (`distance_m`, `position`, `forward`, `up`). |
| `timing` | yes | `gates`: `id`, `kind` (`start_finish`, `sector`, `pit_in`, `pit_out`, `finish`), `distance_m`, `left`, `right`. |
| `spawns` | yes | `kind` (`grid`, `pit`, `hotlap`), `index`, `position`, `forward`. |
| `cameras` | yes | `id`, `position`, `forward`, `fov_deg` (trackside cameras; may be empty). |
| `lighting` | yes | `time_of_day` (`"dynamic"`), `start_time_h`, `latitude_deg`, `sky`, `fog`, `exposure_ev`, `gi_mode`; optional `post` (post-processing and light strength: `tonemap` linear/reinhard/filmic/aces/agx, `tonemap_white`, `sun_energy`, `ambient_energy`, `shadow_distance_m`, `ssao_intensity`, `ssao_radius_m`, `sky_top_color`, `sky_horizon_color`, `ground_horizon_color` and `sun_color` (linear RGB triples; the procedural sky and sun light; giving a sky colour switches the sky to the runtime sky shader, replacing any HDRI, with clouds and a sun disc), `sky_cloud_cover` (0 to 1), `sun_disc_deg`, `ssao_quality` (very_low/low/medium/high, default low), `ssao_half_res` (default true), `volumetric_fog_range_m` (default 80), `volumetric_fog_grid` (cells, default 48), `glow_intensity`, `glow_threshold`, `ssr`, `volumetric_fog_density`, `fog_aerial_perspective`, `fog_sky_affect` (how much distance fog tints the sky, default 0.2), `sky_model` (`atmosphere`, the default physically based sky, or `gradient`, the older colour gradient), `turbidity`, `sun_strength`, `sun_bloom` (strength of the additive bloom around the sun's brightest light, 0 for none) and `sun_bloom_threshold`, `altitude_m` and `visibility_km` (the atmosphere sky's haze, sun strength, viewer altitude and haze visibility), `brightness`, `contrast`, `saturation`, `instance_cell_m` (ground cell side for culling instances, default 64), `instance_cull_m` (stop drawing instances beyond, 0 never); optional `water` (open water: `level_m` world height, optional `size_m`, `centre`, `shallow_color`, `deep_color`, `depth_fade_m`, `wave_height_m`, `wave_length_m`, `wave_speed`, `normal_strength`, `sun_glitter`, `foam_width_m`, and the ground shader's shore band `shore_band_m`, `shore_colour`, `wet_colour`); each defaults to the look before the block existed, so a partial block is fine); optional `ground` (ground-shader overrides: `tint`, `horizon_colour`, `horizon_strength`, `rock_colour_a`, `rock_colour_b`, `macro_strength`, `strata_strength`, the fine ground grain (`grain_strength` 0 to 1, `grain_hue` linear RGB, `grain_hue_mix`, `grain_value`, `grain_cell_m`, `grain_contrast`, `patch_m`, `patch_contrast`: turf or gravel detail that stays sharp to the pixel; the runtime turns it on for `grass` ground by itself), the rock edge (`rock_slope_start`, `rock_slope_end` in slope units 1 - normal.y, `rock_breakup` and `rock_breakup_m` for noise that brings outcrops onto moderate slopes), far-ground detail (`untile` 1 to sample each tile twice at noise-picked offsets so no repeat shows from altitude; `relief_strength`, `relief_cell_m`, `relief_gully`, `relief_shade` for procedural bumps and downhill gullies that bend the normal; `strata_relief` for ledges on rock strata, which show at three band periods so far cliffs keep their layering; `speckle_density`, `speckle_cell_m`, `speckle_colour`, `speckle_start_m`, `speckle_full_m` for dark scrub dots on far ground where scattered plants are no longer drawn; each 0 or absent leaves it off), and `shader_classes`, a list of material classes such as `terrain` and `grass` that the runtime draws with the ground shader so the tint, the water's shore sand band and the horizon fade reach them); optional `foliage` (leaf-card overrides: `albedo_tint` (linear RGB multiplier on every tree's colour), `translucency`, `tone_variation`, `hue_variation`, `lower_crown_shade`, `leaf_gain` (brightness of the leaf colour) and `leaf_greening` (0 to 1, how far leaves are pushed towards green) and `materials`, per-material overrides by manifest material id (`albedo_tint`, `translucency`, `leaf_gain`, `leaf_greening`) that win over the environment-wide values). |
| `terrain` | no | `origin` (f64 world XZ of the map's first sample), `cell_size_m`, `size` (columns, rows), `height`, `materials` (up to 32 classes), `material_map`, `color_map`, `hole_map`. |
| `road_surface` | no | `file`, `columns`, `rows`, `along_spacing_m`, `across_min_m`, `across_spacing_m`: the road heightfield and surface map in track space (STBG-FR-25). |
| `vegetation` | no | `grass`: `density_map`, `height_map`, `color_map` (share the terrain grid); optional `look`, grass shader settings by name, each a number or an RGB triple (such as `blade_colour`, `blade_colour_mix`, `density_gain`, `width_gain`, `max_height_m`, `clump_m`, `clump_cover`, `flower_share`, `lean`), so a region's grass reads as straw bunch grass rather than turf; left out, the runtime's turf. |

### Material classes

A material names one class the runtime knows. 0.1.0 classes: `asphalt`, `concrete`,
`kerb_paint`, `line_paint`, `grass`, `grass_blade`, `gravel`, `sand`, `dirt`, `rock`,
`terrain`, `barrier`, `fence`, `foliage`, `bark`, `building`, `glass`, `metal`, `decal`,
`generic`. Map slots: `albedo`, `normal`, `orm` (occlusion, roughness, metallic in R, G, B),
`emission`, `opacity`, `detail_albedo`, `detail_normal`.

### Distance along the lap

Lap data uses `distance_m`, metres along the racing line from the start line, never a world
position alone. `racing_line.samples` start at 0 and never go backwards; a closed lap does not
repeat its first sample. A gate's `distance_m` lies in `[0, track.length_m]`.

## Meshes

- glTF 2.0 binary (`.glb`), one file per mesh entry, vertices float32 relative to
  `chunk.origin + offset`. Indices may be 32-bit (no AC1 16-bit limit).
- Each glTF material is named; `meshes[].materials` maps every name to a manifest material.
- `role` is one of `road`, `kerb`, `verge`, `runoff`, `terrain`, `barrier`, `fence`, `wall`,
  `building`, `prop`, `vegetation`, `decal`, `pit`, `collision_only`.
- A mesh with `collision: true` names its `surface`. `render: false` with `collision: true`
  is a collision-only mesh.

## Instance buffers

`instances/*.bin`, little-endian, read without conversion (STBG-FR-12):

| Offset | Type | Value |
| --- | --- | --- |
| 0 | 4 bytes | Magic `STBI` |
| 4 | u16 | Layout major version, 0 |
| 6 | u16 | Layout minor version, 1 |
| 8 | u32 | Instance count (equals the manifest's `count`) |
| 12 | u32 | Floats per instance, 12 |
| 16 | f32 × 12 × count | Transforms |

Each transform is a 3x4 matrix in **Godot MultiMesh order** (row-major, origin last in each
row): `bx.x, by.x, bz.x, o.x, bx.y, by.y, bz.y, o.y, bx.z, by.z, bz.z, o.z`, where `bx`, `by`,
`bz` are the basis columns and `o` the origin, relative to the chunk origin. The 16-byte header
keeps the float data 16-byte aligned. The file is exactly `16 + 48 * count` bytes.

## Terrain

- `height`: a single-channel 32-bit float EXR, metres, world Y (STBG-FR-11). Sample `(c, r)`
  sits at world `x = origin[0] + c * cell_size_m`, `z = origin[1] + r * cell_size_m`.
- `materials`: up to 32 material classes, in slot order; `material_map` is an RGBA8 PNG with
  the base slot in R, the overlay slot in G and the blend weight in B (Terrain3D's model).
- `color_map`: RGB8 PNG; `hole_map`: 8-bit PNG, non-zero for a hole (tunnel mouths, cliffs).

## Road surface (track space)

STBG-FR-25: the sim's physics reads the road as a grid in **track space**, not from mesh
triangles. Track space has two coordinates: `s`, metres along the racing line from the start
line (the same distance as `racing_line`), and `t`, metres to the right of the racing line when
facing forward (`forward x up`, so +X when driving north). Grid cell `(c, r)` sits at
`s = c * along_spacing_m` and `t = across_min_m + r * across_spacing_m`.

- Columns: a closed lap has `ceil(length_m / along_spacing_m)` columns and wraps from the last
  column back to the first; a point-to-point track has one more, so its last column reaches
  the end. `rows` and `across_spacing_m` cover the road and its drivable edge; a cell off the
  road holds the value "none".
- `physics/*.bin`, little-endian, built from the finished road (the conformed road surface,
  kerbs and drivable areas), not from the editor's pre-conformed layout:

| Offset | Type | Value |
| --- | --- | --- |
| 0 | 4 bytes | Magic `STBR` |
| 4 | u16 | Layout major version, 0 |
| 6 | u16 | Layout minor version, 1 |
| 8 | u32 | Columns (equals the manifest's `columns`) |
| 12 | u32 | Rows (equals the manifest's `rows`) |
| 16 | f32 x columns x rows | Height offsets in metres: world Y of the road surface minus the racing line's Y at the same `s`. Cell `(c, r)` is at index `c * rows + r`, so each cross-section is contiguous. Always finite. |
| 16 + 4 n | u8 x columns x rows | Surface ids, same order: an index into the manifest's `surfaces` array, or 255 for none (off the road). A none cell's height is 0. |

  `n` is `columns * rows`; the file is exactly `16 + 5 n` bytes and holds at most 16 million cells.
- Reading: height is bilinear between the four nearest cells that are not none, the surface is
  the nearest cell's, and a point outside the grid or on a none cell has no road surface.
- Heights are relative to the racing line so they stay small float32 numbers anywhere in the
  25 km world; the runtime adds the line's own Y (f64 position in the manifest, interpolated
  by distance).

## Compatibility

- The runtime refuses `format_version` with another major version, or a newer minor
  version than it knows.
- `stbg-check <folder>` checks a package: exit code 0 when it passes, 1 when it has errors,
  2 when it cannot be read (the same codes as `stb-plus`).
