## Plans the grass field round the camera (STBG-FR-12, STBG-15): short, fine, dense turf that
## covers the ground, as a mown verge does. Two rings of square chunks follow the camera: a near
## ring of very dense blades and a mid ring of fewer that reaches further. Each ring is one blade
## layout (one mesh) drawn by every chunk of the ring; the shader reads the grass maps to keep or
## drop each blade, size it and stand it on the terrain, and fades it out with distance, where the
## grass-textured ground carries on. The field never changes size with the track, so it costs no
## load time and the same memory on every track.
## Grass map meaning, read by the shader: `density_map` byte / 255 is the share of blades kept in
## a cell, `height_map` byte / 255 * `MAX_HEIGHT_M` the blade height, `color_map` the tint.
## Loader layer: engine-free, works on numbers and packed arrays only.
extends RefCounted

## Ring names, nearest first.
const RING_NEAR := "near"
const RING_MID := "mid"
const RING_FAR := "far"
## Ring table keys.
const KEY_NAME := "name"
const KEY_CHUNK_M := "chunk_m"
const KEY_GRID := "grid"
const KEY_PER_M2 := "per_m2"
const KEY_FADE_BEGIN_M := "fade_begin_m"
const KEY_FADE_END_M := "fade_end_m"
const KEY_WIDTH_M := "width_m"
## Optional ring keys: the distances over which an outer ring's blades grow in (0 when left out).
const KEY_FADE_IN_BEGIN_M := "fade_in_begin_m"
const KEY_FADE_IN_END_M := "fade_in_end_m"
## Per ring: the side of a chunk in metres, the chunks a side of the ring's square (it is centred
## on the camera, so it reaches grid * chunk / 2 out), blades per square metre where the grass is
## full, the distances over which its blades shrink into the ground, and a blade's root width in
## metres. The near ring adds to the mid one, which runs from the camera out, so the cover thins
## smoothly with distance and never pops. The mid ring's blades are fewer but wider, so it covers
## the ground as well as the near ring does, with blades that are about a pixel wide out there
## anyway. The far ring grows in as the mid ring fades and carries the turf out to about 34 m with
## still fewer, wider blades. The rings end inside their squares, so no blade stands at a square's edge.
const RINGS: Array[Dictionary] = [
	{KEY_NAME: RING_NEAR, KEY_CHUNK_M: 3.0, KEY_GRID: 7, KEY_PER_M2: 2000.0, KEY_FADE_BEGIN_M: 6.5, KEY_FADE_END_M: 10.0, KEY_WIDTH_M: 0.0035},
	{KEY_NAME: RING_MID, KEY_CHUNK_M: 5.0, KEY_GRID: 9, KEY_PER_M2: 280.0, KEY_FADE_BEGIN_M: 14.0, KEY_FADE_END_M: 21.0, KEY_WIDTH_M: 0.01},
	{KEY_NAME: RING_FAR, KEY_CHUNK_M: 8.0, KEY_GRID: 9, KEY_PER_M2: 45.0, KEY_FADE_IN_BEGIN_M: 15.0, KEY_FADE_IN_END_M: 20.0, KEY_FADE_BEGIN_M: 26.0, KEY_FADE_END_M: 34.0, KEY_WIDTH_M: 0.02},
]
## Tallest blade a full height byte means, in metres: kept turf, not a meadow.
const MAX_HEIGHT_M := 0.11
## Floats per blade in a layout: x and z in the chunk, yaw, then three numbers in [0, 1): the draw
## against the density map, the blade's share of the cell's height, and the flower draw.
const FLOATS_PER_BLADE := 6
## Fewest a blade's height may be of the cell's (blades in turf are near one height).
const MIN_HEIGHT_SHARE := 0.55
## Hash multipliers, finaliser and mask for the jitter (large odd primes; MurmurHash2's mixer).
const HASH_X := 73856093
const HASH_Y := 19349663
const HASH_Z := 83492791
const HASH_MIX := 0x5bd1e995
const HASH_SHIFT_A := 13
const HASH_SHIFT_B := 15
const HASH_WORD := 0xFFFFFFFF
const HASH_MASK := 0xFFFF
const HASH_RANGE := 65536.0


## A number in [0, 1) from three integers; the same inputs always give the same number.
static func unit(a: int, b: int, c: int) -> float:
	var h := ((a * HASH_X) ^ (b * HASH_Y) ^ (c * HASH_Z)) & HASH_WORD
	h = ((h ^ (h >> HASH_SHIFT_A)) * HASH_MIX) & HASH_WORD
	h ^= h >> HASH_SHIFT_B
	return float(h & HASH_MASK) / HASH_RANGE


## The ring names, nearest first.
static func ring_names() -> Array[String]:
	var names: Array[String] = []
	for ring in RINGS:
		names.append(ring[KEY_NAME])
	return names


## The blades in one chunk of `ring`.
static func blades_per_chunk(ring: Dictionary) -> int:
	var side: float = ring[KEY_CHUNK_M]
	return int(round(float(ring[KEY_PER_M2]) * side * side))


## The blade layout of one chunk of `ring`: `blades_per_chunk` blades of `FLOATS_PER_BLADE`
## floats, spread over the chunk on a jittered grid (even cover, no rows) from `seed`.
static func layout(ring: Dictionary, seed: int) -> PackedFloat32Array:
	var count := blades_per_chunk(ring)
	var side: float = ring[KEY_CHUNK_M]
	# A square grid of about `count` cells; each blade sits at random inside its own cell.
	var cells := maxi(1, int(ceil(sqrt(float(count)))))
	var step := side / float(cells)
	var out := PackedFloat32Array()
	out.resize(count * FLOATS_PER_BLADE)
	for i in range(count):
		var at := i * FLOATS_PER_BLADE
		out[at] = (float(i % cells) + unit(seed, i, 1)) * step
		out[at + 1] = (float(i / cells) + unit(seed, i, 2)) * step
		out[at + 2] = unit(seed, i, 3) * TAU
		out[at + 3] = unit(seed, i, 4)
		out[at + 4] = lerpf(MIN_HEIGHT_SHARE, 1.0, unit(seed, i, 5))
		out[at + 5] = unit(seed, i, 6)
	return out


## The corner (x, z) of every chunk of `ring` for a camera at (`camera_x`, `camera_z`): the square
## snapped to whole chunks round the camera, so a chunk moves a whole chunk at a time and its
## blades stay put on the ground while the camera moves.
static func chunk_corners(ring: Dictionary, camera_x: float, camera_z: float) -> Array[Vector2]:
	var side: float = ring[KEY_CHUNK_M]
	var grid: int = ring[KEY_GRID]
	# An odd grid centres on the chunk under the camera, an even one on the nearest chunk corner;
	# either way the first chunk is half the grid back from there.
	var first_x := (floorf(camera_x / side) - float((grid - 1) / 2)) * side
	var first_z := (floorf(camera_z / side) - float((grid - 1) / 2)) * side
	if grid % 2 == 0:
		first_x = (roundf(camera_x / side) - float(grid / 2)) * side
		first_z = (roundf(camera_z / side) - float(grid / 2)) * side
	var corners: Array[Vector2] = []
	for row in range(grid):
		for col in range(grid):
			corners.append(Vector2(first_x + float(col) * side, first_z + float(row) * side))
	return corners


## The lowest and highest of `ground` heights (one float per cell), or (0, 0) when empty.
static func height_range(ground: PackedFloat32Array) -> Vector2:
	if ground.is_empty():
		return Vector2.ZERO
	var low := ground[0]
	var high := ground[0]
	for h in ground:
		low = minf(low, h)
		high = maxf(high, h)
	return Vector2(low, high)


## True when any cell of `density` (one byte per cell) has grass.
static func has_grass(density: PackedByteArray) -> bool:
	for fill in density:
		if fill > 0:
			return true
	return false
