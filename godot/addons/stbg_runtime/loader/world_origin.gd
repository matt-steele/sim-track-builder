## The movable world origin (docs/stbg/0.2.0 FORMAT.md "World positions and chunks").
## GDScript numbers are 64-bit, so world positions are subtracted from the origin here, in
## f64, and only the small difference is turned into a float32 `Vector3` for the engine.
## Loader layer: engine-free (uses only the math `Vector3`).
extends RefCounted

## World position (f64, metres) that the scene's (0, 0, 0) stands for.
var origin := PackedFloat64Array([0.0, 0.0, 0.0])


## A world origin at `world_position` (three f64 numbers, as the manifest writes them).
static func at(world_position: Array) -> RefCounted:
	var made := new()
	made.origin = to_f64(world_position)
	return made


## Three numbers from a manifest array as a vector of f64.
static func to_f64(values: Array) -> PackedFloat64Array:
	return PackedFloat64Array([float(values[0]), float(values[1]), float(values[2])])


## Scene-space position of the f64 world position `world_position`.
func to_local(world_position: Array) -> Vector3:
	# Subtract in f64 first; only the small result is narrowed to float32.
	var world := to_f64(world_position)
	return Vector3(world[0] - origin[0], world[1] - origin[1], world[2] - origin[2])
