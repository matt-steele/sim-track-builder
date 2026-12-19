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
const KEY_TILE_M := "tile_m"
const KEY_MAX := "max_instances"
## Per tier: the cell step, most instances in a stepped cell, the distance range it is drawn
## over (tiers overlap so the switch can fade), how much larger than a blade it is, the side of
## the square tiles it is split into (a tile's own bounds make the visibility range local) and
## the most instances it may hold (about 64 bytes each), so a huge terrain stays within memory.
const TIERS: Array[Dictionary] = [
	{KEY_NAME: TIER_NEAR, KEY_STRIDE: 1, KEY_PER_CELL: 4, KEY_BEGIN_M: 0.0, KEY_END_M: 45.0, KEY_SCALE: 1.0, KEY_TILE_M: 32.0, KEY_MAX: 300000},
	{KEY_NAME: TIER_MID, KEY_STRIDE: 2, KEY_PER_CELL: 2, KEY_BEGIN_M: 35.0, KEY_END_M: 160.0, KEY_SCALE: 2.5, KEY_TILE_M: 64.0, KEY_MAX: 100000},
	{KEY_NAME: TIER_FAR, KEY_STRIDE: 4, KEY_PER_CELL: 1, KEY_BEGIN_M: 140.0, KEY_END_M: 500.0, KEY_SCALE: 6.0, KEY_TILE_M: 128.0, KEY_MAX: 50000},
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


## The terrain height at (`x`, `z`) in grid metres from the first sample, interpolated between the
## four samples around it and clamped at the grid's edge. `ground` is one float per cell.
static func ground_at(ground: PackedFloat32Array, width: int, rows: int, cell_m: float, x: float, z: float) -> float:
	var fx := clampf(x / cell_m, 0.0, float(width - 1))
	var fz := clampf(z / cell_m, 0.0, float(rows - 1))
	var col := mini(int(fx), width - 2) if width > 1 else 0
	var row := mini(int(fz), rows - 2) if rows > 1 else 0
	var col2 := mini(col + 1, width - 1)
	var row2 := mini(row + 1, rows - 1)
	var tx := fx - float(col)
	var tz := fz - float(row)
	var top := lerpf(ground[row * width + col], ground[row * width + col2], tx)
	var bottom := lerpf(ground[row2 * width + col], ground[row2 * width + col2], tx)
	return lerpf(top, bottom, tz)


## The share of `tier`'s wanted instances that fits its budget (1 when they all fit).
static func keep_share(tier: Dictionary, density: PackedByteArray, width: int, rows: int) -> float:
	var wanted := 0
	var step: int = tier[KEY_STRIDE]
	for row in range(0, rows, step):
		for col in range(0, width, step):
			wanted += roundi(float(density[row * width + col]) / BYTE_MAX * int(tier[KEY_PER_CELL]))
	return minf(1.0, float(tier[KEY_MAX]) / float(maxi(wanted, 1)))


## The instances of `tier` over a `width` x `rows` grid of `cell_m` cells whose first sample is at
## `origin`. `density` and `heights` are one byte per cell, `colours` RGBA8 bytes, `ground` the
## terrain height per cell. Returns `{"count": int, "tiles": {Vector2i: PackedFloat32Array}}`:
## the buffers by square tile. A tier over its budget keeps an even share of its instances.
static func build(tier: Dictionary, density: PackedByteArray, heights: PackedByteArray, colours: PackedByteArray, ground: PackedFloat32Array, width: int, rows: int, cell_m: float, origin: Vector3) -> Dictionary:
	var tiles := {}
	var step: int = tier[KEY_STRIDE]
	var share := keep_share(tier, density, width, rows)
	var count := 0
	for row in range(0, rows, step):
		for col in range(0, width, step):
			var cell := row * width + col
			# A fuller cell holds more of the tier's instances, up to its per-cell limit.
			var wanted := roundi(float(density[cell]) / BYTE_MAX * int(tier[KEY_PER_CELL]))
			var tall := float(heights[cell]) / BYTE_MAX * MAX_HEIGHT_M * float(tier[KEY_SCALE])
			for i in range(wanted):
				# Over budget: drop an even share, and never pass the limit.
				if count >= int(tier[KEY_MAX]) or unit(cell, i, 4) >= share:
					continue
				# Spread over the cells the step covers, and turned at random.
				var gx := (float(col) + unit(cell, i, 1) * step) * cell_m
				var gz := (float(row) + unit(cell, i, 2) * step) * cell_m
				var at := Vector3(origin.x + gx, origin.y + ground_at(ground, width, rows, cell_m, gx, gz), origin.z + gz)
				var key := Vector2i(floori(gx / float(tier[KEY_TILE_M])), floori(gz / float(tier[KEY_TILE_M])))
				if not tiles.has(key):
					tiles[key] = PackedFloat32Array()
				var colour := colours.slice(cell * RGBA_BYTES, (cell + 1) * RGBA_BYTES)
				tiles[key].append_array(instance_floats(unit(cell, i, 3) * TAU, float(tier[KEY_SCALE]), tall, at, colour))
				count += 1
	return {"count": count, "tiles": tiles}
