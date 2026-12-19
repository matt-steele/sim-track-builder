## Plans the grass in three tiers from the manifest's grass maps (STBG-FR-12, STBG-15):
## near (single blades, close to the camera), mid (larger clumps, fewer of them) and far
## (wide low patches, sparsest). Each tier is one multimesh buffer, switched by distance.
## Grass map meaning, read by the runtime: `density_map` byte / 255 is how full a cell is,
## `height_map` byte / 255 * `MAX_HEIGHT_M` is the blade height, `color_map` is the tint.
## Loader layer: engine-free, works on byte and float arrays only.
extends RefCounted

## Tier names, nearest first.
const TIER_NEAR := "near"
const TIER_MID := "mid"
const TIER_FAR := "far"
## Tier table keys.
const KEY_NAME := "name"
const KEY_STRIDE := "stride"
const KEY_PER_CELL := "per_cell"
const KEY_BEGIN_M := "begin_m"
const KEY_END_M := "end_m"
const KEY_SCALE := "scale"
## Per tier: the cell step, most instances in a stepped cell, the distance range it is drawn
## over (tiers overlap so the switch can fade) and how much larger than a blade it is.
const TIERS: Array[Dictionary] = [
	{KEY_NAME: TIER_NEAR, KEY_STRIDE: 1, KEY_PER_CELL: 4, KEY_BEGIN_M: 0.0, KEY_END_M: 45.0, KEY_SCALE: 1.0},
	{KEY_NAME: TIER_MID, KEY_STRIDE: 2, KEY_PER_CELL: 2, KEY_BEGIN_M: 35.0, KEY_END_M: 160.0, KEY_SCALE: 2.5},
	{KEY_NAME: TIER_FAR, KEY_STRIDE: 4, KEY_PER_CELL: 1, KEY_BEGIN_M: 140.0, KEY_END_M: 500.0, KEY_SCALE: 6.0},
]
## Tallest blade a full height byte means, in metres.
const MAX_HEIGHT_M := 0.6
## Floats per instance: a 3x4 transform then a colour (RGBA).
const FLOATS_PER_INSTANCE := 16
## Bytes per pixel of the RGBA8 colour map, and the range of a byte.
const RGBA_BYTES := 4
const BYTE_MAX := 255.0
## Hash multipliers and mask for the placement jitter (large odd primes).
const HASH_X := 73856093
const HASH_Y := 19349663
const HASH_Z := 83492791
const HASH_MASK := 0xFFFF
const HASH_RANGE := 65536.0


## A number in [0, 1) from three integers; the same inputs always give the same number.
static func unit(a: int, b: int, c: int) -> float:
	return float(((a * HASH_X) ^ (b * HASH_Y) ^ (c * HASH_Z)) & HASH_MASK) / HASH_RANGE


## The tier names, nearest first.
static func tier_names() -> Array[String]:
	var names: Array[String] = []
	for tier in TIERS:
		names.append(tier[KEY_NAME])
	return names


## One 16-float instance: yaw `yaw` radians, width scale `wide`, height `tall`, at (`x`, `y`, `z`),
## tinted `colour` (RGBA bytes). Floats are in Godot's multimesh order (rows of the 3x4 transform).
static func instance_floats(yaw: float, wide: float, tall: float, at: Vector3, colour: PackedByteArray) -> PackedFloat32Array:
	var c := cos(yaw)
	var s := sin(yaw)
	var out := PackedFloat32Array([
		c * wide, 0.0, s * wide, at.x,
		0.0, tall, 0.0, at.y,
		-s * wide, 0.0, c * wide, at.z,
	])
	for channel in range(RGBA_BYTES):
		out.append(float(colour[channel]) / BYTE_MAX)
	return out


## The instances of `tier` over a `width` x `rows` grid of `cell_m` cells whose first sample is at
## `origin`. `density` and `heights` are one byte per cell, `colours` RGBA8 bytes, `ground` the
## terrain height per cell. Returns `{"count": int, "buffer": PackedFloat32Array}`.
static func build(tier: Dictionary, density: PackedByteArray, heights: PackedByteArray, colours: PackedByteArray, ground: PackedFloat32Array, width: int, rows: int, cell_m: float, origin: Vector3) -> Dictionary:
	var buffer := PackedFloat32Array()
	var step: int = tier[KEY_STRIDE]
	var count := 0
	for row in range(0, rows, step):
		for col in range(0, width, step):
			var cell := row * width + col
			# A fuller cell holds more of the tier's instances, up to its per-cell limit.
			var wanted := roundi(float(density[cell]) / BYTE_MAX * int(tier[KEY_PER_CELL]))
			var tall := float(heights[cell]) / BYTE_MAX * MAX_HEIGHT_M * float(tier[KEY_SCALE])
			for i in range(wanted):
				# Spread over the cells the step covers, and turned at random.
				var x := origin.x + (float(col) + unit(cell, i, 1) * step) * cell_m
				var z := origin.z + (float(row) + unit(cell, i, 2) * step) * cell_m
				var at := Vector3(x, origin.y + ground[cell], z)
				var colour := colours.slice(cell * RGBA_BYTES, (cell + 1) * RGBA_BYTES)
				buffer.append_array(instance_floats(unit(cell, i, 3) * TAU, float(tier[KEY_SCALE]), tall, at, colour))
				count += 1
	return {"count": count, "buffer": buffer}
