## Levels of detail for an instance set (STBG-16), engine-free: how many of its `mesh_lods`
## are used (at most four), where each one hands over to the next and which ones cast shadows.
## Loader layer: depends on no engine API.
extends RefCounted

## The most levels of detail an instance set draws (Terrain3D's instancer keeps four).
const MAX_LODS := 4
## Switch distance step in metres used when the manifest gives the set no distances.
const DEFAULT_STEP_M := 60.0
## Floats in one instance transform (a 3x4 matrix), as in the instance buffer.
const FLOATS_PER_TRANSFORM := 12


## The plan for an instance set: `{"mesh_ids": Array[String], "switch_m": Array[float],
## "shadow_lods": int}`. `mesh_lods` is best first; `distances_m` is the manifest's ascending
## switch distances for the set's mesh group (may be empty). `mesh_ids` keeps at most MAX_LODS
## levels, `switch_m` holds the distance at which each level after the first takes over, and
## `shadow_lods` counts the levels, from the best, that cast shadows: all of them, so a distant
## tree still shadows the ground.
static func plan(mesh_lods: Array, distances_m: Array) -> Dictionary:
	var count := mini(mesh_lods.size(), MAX_LODS)
	var mesh_ids: Array[String] = []
	var switch_m: Array[float] = []
	for index in count:
		mesh_ids.append(str(mesh_lods[index]))
		if index > 0:
			switch_m.append(switch_distance(distances_m, index))
	return {"mesh_ids": mesh_ids, "switch_m": switch_m, "shadow_lods": count}


## The distance in metres at which level `index` (1 or more) takes over: the manifest's value
## when it has one, otherwise a multiple of DEFAULT_STEP_M, kept above the level before it.
static func switch_distance(distances_m: Array, index: int) -> float:
	if index - 1 < distances_m.size():
		return float(distances_m[index - 1])
	var last := float(distances_m[distances_m.size() - 1]) if not distances_m.is_empty() else 0.0
	return maxf(last, DEFAULT_STEP_M * (index - 1)) + DEFAULT_STEP_M


## The visibility range `[begin, end]` in metres for level `index` of `plan`: it starts where
## the previous level ends, and the last level has no end (0, Godot's "never").
static func range_for(plan_value: Dictionary, index: int) -> Array[float]:
	var switch_m: Array = plan_value["switch_m"]
	var begin := 0.0 if index == 0 else float(switch_m[index - 1])
	var end := float(switch_m[index]) if index < switch_m.size() else 0.0
	return [begin, end]


## `transforms` (Godot multimesh order, 12 floats each) as origin-shifted `Transform3D`s: each
## is moved by `offset` (the chunk origin), since an instancer holds world positions.
static func to_transforms(transforms: PackedFloat32Array, count: int, offset: Vector3) -> Array[Transform3D]:
	var result: Array[Transform3D] = []
	for index in count:
		var base := index * FLOATS_PER_TRANSFORM
		var basis := Basis(
			Vector3(transforms[base], transforms[base + 4], transforms[base + 8]),
			Vector3(transforms[base + 1], transforms[base + 5], transforms[base + 9]),
			Vector3(transforms[base + 2], transforms[base + 6], transforms[base + 10]))
		var origin := Vector3(transforms[base + 3], transforms[base + 7], transforms[base + 11])
		result.append(Transform3D(basis, origin + offset))
	return result
