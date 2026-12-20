## Splits an instance set's transforms into square ground cells (STBG-16), engine-free, so the
## renderer can cull and distance-switch each cell on its own instead of drawing a whole chunk's
## trees at once. Loader layer: depends on no engine API.
extends RefCounted

## Floats in one instance transform (a 3x4 matrix), as in the instance buffer.
const FLOATS_PER_TRANSFORM := 12
## Index of the origin's X and Z in one transform.
const ORIGIN_X := 3
const ORIGIN_Z := 11
## Default cell side in metres: small enough to cull well, large enough to keep draw calls few.
const DEFAULT_CELL_M := 64.0


## The cell `[ix, iz]` that holds the point (`x`, `z`), for cells `cell_m` metres on a side.
static func cell_of(x: float, z: float, cell_m: float) -> Vector2i:
	return Vector2i(floori(x / cell_m), floori(z / cell_m))


## Splits `count` transforms (12 floats each) into cells of `cell_m` metres. Returns an Array of
## `{"cell": Vector2i, "count": int, "transforms": PackedFloat32Array}`, ordered by cell so the
## result is repeatable. A `cell_m` of zero or less keeps everything in one cell at (0, 0).
static func split(transforms: PackedFloat32Array, count: int, cell_m: float) -> Array[Dictionary]:
	var by_cell := {}
	for index in count:
		var base := index * FLOATS_PER_TRANSFORM
		var cell := Vector2i.ZERO
		if cell_m > 0.0:
			cell = cell_of(transforms[base + ORIGIN_X], transforms[base + ORIGIN_Z], cell_m)
		if not by_cell.has(cell):
			by_cell[cell] = PackedFloat32Array()
		by_cell[cell].append_array(transforms.slice(base, base + FLOATS_PER_TRANSFORM))
	var keys := by_cell.keys()
	keys.sort_custom(func(a: Vector2i, b: Vector2i) -> bool: return a.x < b.x or (a.x == b.x and a.y < b.y))
	var result: Array[Dictionary] = []
	for cell: Vector2i in keys:
		var cell_transforms: PackedFloat32Array = by_cell[cell]
		result.append({"cell": cell, "count": cell_transforms.size() / FLOATS_PER_TRANSFORM, "transforms": cell_transforms})
	return result
