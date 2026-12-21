# AC1 track format notes for Formula Libre (from the Mugello reference track)

Formula Libre is the simulator this track builder targets. It loads tracks in the AC1 format, the track format of the original Assetto Corsa that most track mods use, so the builder's export has to write that format.

Source: `mugello.zip` in the project files (45 files, about 400 MB unpacked). Everything below was read straight from those files with a throwaway parser, unless marked *(from memory)* or *(guide)*. *(guide)* means the assettocorsamods.net "Build your first track" guide: community knowledge, not a spec, so the validator only warns on it. The full list from that guide is in "Rules from the AC track guide" at the end.

## Folder layout

```
mugello/
  models.ini            which .kn5 files make up the track, each with POSITION and ROTATION
  mugello.kn5           visual model (369 MB: 112 DDS textures, 62 materials, 3.7M vertices)
  1.kn5                 collision/physics mesh (18 MB, 555 meshes, 1 texture)
  2.kn5                 extra visual set (crowd, flags; "global_add.FBX")
  100.kn5               start lights (KS_START_LIGHT_0..4)
  ai/fast_lane.ai       AI racing line (binary)
  ai/pit_lane.ai        AI pit lane line (binary)
  data/                 ini and csv files: surfaces, cameras, sections, map, lighting, etc.
  map.png               1495x627 track map, placed by data/map.ini
  skins/default/*.dds   swappable textures (flags, adverts)
  ui/ui_track.json      name, description, tags, country, city, length, width, pitboxes, run
  ui/outline.png, ui/preview.png
```

All the text files use Windows line endings (CRLF). Coordinates are metres, Y up (the start line is around y=0.6, the hills reach y=30).

## models.ini

One `[MODEL_n]` section per kn5: `FILE=`, `POSITION=0,0,0`, `ROTATION=0,0,0`. A generated track can ship one kn5, or split visual and collision like Mugello does.

## kn5 (binary, little-endian), version 6

I parsed all four files end to end with no bytes left over, so this layout is confirmed:

1. Header: `"sc6969"` (6 bytes), int32 version (6), and for version > 5 one extra int32 (0 here).
2. Textures: int32 count, then each: int32 type, string name, int32 byte size, raw bytes. Every texture here is `.dds`.
3. Materials: int32 count, then each: string name, string shader, byte blend mode, byte alpha tested, int32 depth mode, int32 property count, then each property: string name, float value, 36 bytes (vec2, vec3, vec4); then int32 texture count, then each: string sampler (such as `txDiffuse`), int32 slot, string texture name.
   Shaders used: ksPerPixel, ksPerPixelAT, ksPerPixelMultiMap, ksMultilayer, ksFlags, ksPerPixelReflection, ksPerPixelAlpha, ksPerPixelMultiMapSimpleRefl.
4. Node tree, depth first, starting at one root: int32 type, string name, int32 child count, byte active, then:
   - type 1 (dummy or transform): 4x4 float matrix (64 bytes).
   - type 2 (mesh): 3 bytes (cast shadows, visible, transparent), int32 vertex count, then 44 bytes per vertex (position 3f, normal 3f, uv 2f, tangent 3f), int32 index count, uint16 indices, int32 material id, int32 layer, float LOD in, float LOD out, bounding sphere (3f centre + 1f radius), byte renderable.
   - type 3 (skinned mesh): the same idea with bones and 76-byte vertices. None appear in this track.

Strings are an int32 length followed by the bytes, with no terminator. Indices are uint16, so each mesh can have at most 65,535 vertices: big road surfaces have to be split into chunks.

### Naming rules that drive gameplay

- **Collision meshes** are named `<digits><SURFACE KEY><anything>`, such as `01ROAD1`, `19KERB1415`, `04GRASS53`, `11TARMAC-MUG-A…`. The KEY must match a `KEY=` in `data/surfaces.ini`. In Mugello they all sit in `1.kn5`, cut into numbered sectors 01 to 19. *(guide)* The leading number is the physics ID: only an ID above 0 is physical, so `0ROAD` (or no number) is graphics only. Name one key per mesh: `1GRASS_road` makes AC pick a surface unpredictably, and `WALL` anywhere in a physical mesh's name makes it a wall.
- **Dummies**, each a type 1 node with a type 2 mesh under it of the same name:
  - `AC_START_0..23`: grid slots
  - `AC_PIT_0..23`: pit boxes (count = `pitboxes` in ui_track.json)
  - `AC_HOTLAP_START_0`: hotlap start
  - `AC_TIME_0_L/R` .. `AC_TIME_2_L/R`: timing gates (0 is start/finish). *(guide)* Only two intermediates (1 and 2) are read.
  - `AC_CREW_n_LODA/B`: pit crew, `AC_POBJECT_n`: movable objects, `AC_AUDIO_*`: audio emitters
- *(from memory)* A minimal drivable track needs at least AC_START_0, AC_PIT_0, AC_HOTLAP_START_0 and AC_TIME_0_L/R, plus a road mesh whose name matches a surface.

## data/surfaces.ini

One `[SURFACE_n]` section per surface: KEY, FRICTION, DAMPING, WAV, WAV_PITCH, FF_EFFECT, DIRT_ADDITIVE, BLACK_FLAG_TIME, IS_VALID_TRACK, SIN_HEIGHT, SIN_LENGTH, IS_PITLANE, VIBRATION_GAIN, VIBRATION_LENGTH.
Mugello's keys and friction: CONCRETE 0.96, CARPET 0.96, PITS-MUG 0.96 (pit lane), CURB 0.99, OUT 0.91, TARMAC-MUG-A 0.99, KERB 0.92, CUTRD 0.95, GRS-CUT 0.6. ROAD, GRASS, SAND and KERB are Assetto Corsa's built-in default surfaces *(guide, which confirms the earlier from-memory list; still to confirm for Formula Libre)*, which explains why `01ROAD1` and `GRASS` meshes appear without their own section here. *(guide)* `WALL` and `PIT` (`1PIT`, the pit lane) are built in too; a custom pit surface sets `IS_PITLANE=1`. A dedicated server only needs `data/surfaces.ini` from the track. This maps straight onto our planned "surface attribute" controls: each surface type in the editor becomes a mesh name prefix plus a surfaces.ini entry.

## ai/fast_lane.ai and pit_lane.ai (binary, version 7)

- Header: 4 int32: version (7), point count (3,374 for fast lane, 1,210 for pit lane), lap time (0), sample count (0).
- Points: 20 bytes each: x, y, z, distance along the line (float, metres), int32 index. Mugello's fast lane measures 5,196 m against 5,245 m in ui_track.json.
- Then int32 count (same as the point count), and 18 floats (72 bytes) per point. Reading the values, this block holds speed, gas, brake, radius, the distance to the left and right track edges (7.64 + 6.95 m, which is about the 14 m width), camber, the normal vector, the forward vector and a few unknowns. The pit lane file ends there.
- The fast lane file has another 1.2 MB after that block, which is not decoded yet *(probably a spatial lookup grid)*.
- *(from memory)* In Assetto Corsa these files are normally recorded by driving the track in-game. We can write them straight from our sampled centreline, which already has distances, edges and widths.

`data/ideal_line.ai` is a different, older layout (version 3) that the hotlap challenge (Time Attack) and the race engineer time against. Decoded from Mugello's file and confirmed in AC (T-193); our export writes it (`acdata::write_ideal_line`):

- Header: 3 `i32`: version (3), point count (3,350), and what reads as the lap time in ms (144,516, 2:24.5). No sample count.
- Then 64 bytes per point, no separate detail block: x, y, z, 4 bytes of what looks like uninitialised memory (the same `0x010570cc` in every record), speed (m/s), gas, brake, radius (m), then a side distance (about 8.7 m, close to the fast lane's left edge), an unknown (0.2 or 0), camber, direction (-1), the normal vector (3 floats) and the length to the next point. The first and last records carry sentinels: speed 277,777.5 and radius 999,999.
- Without it AC logs "IDEAL LINE FROM AI LINE" and practice works, but **Time Attack crashes** while it sets up (`timeattack.cpp` line 91, "RaceEngineer :: NO IDEAL LINE FOUND"), on a closed circuit too. With a file in this layout AC logs "AI SPLINE VERSION 3 / LOADING AI POINTS n / LAPTIME ms".
- On a point-to-point road the line must run from the start gate to the finish gate: a line over the whole road (run-up and run-out included) loaded but crashed at `timeattack.cpp` line 174; the trimmed one with the sentinels loaded (Matt's tests, 17 Dec). Circuits start it on the timing line, like Mugello.

## data/overlays.ini (Time Attack checkpoints)

The hotlap challenge (Time Attack) checkpoints. `[MAIN] OVERLAYS_COUNT=n`, then `[CHECKPOINT_i]` with `WORLD_POSITION` (on the road, `x ,y ,z` written with a space before each comma), `OFFSET` (Mugello: a small sideways value, 3 up, 0), `WIDTH=15`, `HEIGHT=1.5` and `ORIENTATION`, a unit vector pointing back against the direction of travel (checked on all three of Mugello's against its fast lane's forward vectors). Mugello's three sit at about 0, 0.25 and 0.56 of the lap, the first on the start line. Time Attack needs it with `ideal_line.ai` (a modding forum thread blames a missing `overlays.ini` for Time Attack failing). Our export writes it for every track (`acdata::overlays_ini`, `scene::time_attack_checkpoints`).

## Other data files

- `map.ini`: WIDTH, HEIGHT, MARGIN, SCALE_FACTOR, MAX_SIZE, X_OFFSET, Z_OFFSET, DRAWING_SIZE. This ties `map.png` pixels to world X and Z, so we can render map.png from our 2D view.
- `sections.ini`: named corners as fractions of a lap (IN/OUT 0 to 1, TEXT). This fits our elements well: each corner element can become a section.
- `drs_zones.ini`: DETECTION, START and END as lap fractions.
- `cameras*.ini`: TV camera sets (POSITION, FORWARD, UP, FOV, IN_POINT/OUT_POINT as lap fractions). We can generate these later.
- `overlays.ini`: checkpoint overlays with WORLD_POSITION and ORIENTATION.
- `lighting.ini`: SUN_PITCH_ANGLE, SUN_HEADING_ANGLE. The guide spells it `lightning.ini`; Mugello's file is `lighting.ini`, so trust Mugello.
- `groove.ini`, `crew.ini` (pit crew side: 1 is left, -1 is right, per the guide), `audio_sources.ini` (reverb zones tied to AC_PIT nodes), `startinglights.ini`, `camera_facing.ini` (crowd billboards, which point at `content/texture/people_sit.dds`).
- `*.csv` (up5m_soft, down10m_hard, mug1, mug2, dolly1…): lists of x, y, z points, most likely camera or animation splines. Not needed for a first export.

## What a first flat-track export needs

1. One kn5 with a road mesh named `1ROAD…` (or split into visual and `1.kn5` collision), grass either side, a simple material using `ksPerPixel` and one DDS texture, and the AC_START_0, AC_PIT_0, AC_HOTLAP_START_0 and AC_TIME_0_L/R dummies.
2. `models.ini` (or a kn5 named after the folder).
3. `data/surfaces.ini` if we use custom keys.
4. `ai/fast_lane.ai` written from the centreline.
5. `map.png` and `data/map.ini` drawn from the 2D view.
6. `ui/ui_track.json` with length, width, pitboxes and run direction taken from the track.

Two harder pieces: DDS textures (we need a DDS encoder, or a pre-made DDS asset set) and keeping meshes under the 65,535-vertex limit.

## Rules from the AC track guide

From the assettocorsamods.net "Build your first track" guide (read 2026-12-15). What the validator does with each is in brackets.

- **Track folder name:** at most 32 characters, lowercase `a-z`, `0-9` and `_`. A layout folder name: at most 15. [warns on the track folder name; our exporter still allows more, see the tracker]
- **The main kn5 shares the folder's name, in lowercase**; `models.ini` relaxes this. [already checked through models.ini]
- **Physics IDs above 0 only**; one surface key per mesh name; `WALL` anywhere makes a wall. [ID 0 is visual; warns on two keys]
- **Built-in surfaces:** ROAD, GRASS, KERB, SAND, plus WALL and PIT. [all six are known built-ins]
- **Spawn dummies** (AC_START, AC_PIT, AC_HOTLAP_START) sit 1 to 2 m above the road, pivot Y up and Z forward; too low can cause problems. Mugello's stand 0.56 to 0.71 m above its collision ground (grid 0.63, pits 0.71, hotlap 0.56); our first exports stood at 0 m and drove. [exports stand every spawn 0.6 m above the ground under it; `spawn-height` errors on a buried spawn or one over no ground, warns above 2 m (T-070)]
- **No leading zeros:** `AC_PIT_01` is not read. [warns, and padded names no longer count]
- **Timing gates:** `AC_TIME_0` plus at most two intermediates. [warns past gate 2] *(from knowledge of AC; the supervised AC check is still to do)* `AC_TIME_0` is the lap timing line and does not have to sit on `AC_START_0`: a track can start the race on one line and time laps on another (Circuit of the Americas). [exports write gate 0 on the separate timing line when one is set, and count the sector gates from it (T-140)]
- **Point-to-point tracks** use `AC_AB_START_L/R` and `AC_AB_FINISH_L/R` instead of a lap gate. *(community, assettocorsamods.net)* Rally mods also set `"run": "point-to-point"` in `ui_track.json`; the finish gate must not sit where the start gate is facing the same way, or the run ends at once. [exports write both gates, the grid and pits behind and beside the start gate, no `AC_TIME` gates, an open `fast_lane.ai` and that `run` (T-071); the validator asks for the four A-to-B dummies in place of `AC_TIME_0` once a model has `AC_AB_START_L`, checks each gate crosses the AI line, and accepts an open fast lane there. A supervised AC drive is still to do.]
- **"Zero cars" in AC** means badly named spawns or a ui_track.json pit count above the AC_PIT dummies. [both already checked]
- **`AC_POBJECT_n`:** at most about 15 movable objects. `AC_AUDIO_*` dummies place sounds. [not checked: the limit is vague]
