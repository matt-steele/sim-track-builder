## Track space for the road mesh (STBG-27): finds, for a point in the scene, how far along the
## racing line it is (`s`) and how far to the right of it (`t`), and turns that into the UV2
## the road shader reads its rubber and wear layers with (docs/stbg/0.3.0 FORMAT.md "Road
## surface"). Loader layer: engine-free, plain math on arrays and vectors.
extends RefCounted

## Side of a search cell, metres. A point looks in the cells around it, so the road and its
## drivable edge (a few tens of metres wide) are always within reach.
const SEARCH_CELL_M := 24.0
## How many cells either side of the point's own cell a search covers.
const SEARCH_RINGS := 2
## What `project` returns for a point with no racing line sample in reach.
const NO_HIT := Vector2(NAN, NAN)


## A search structure for the manifest's `racing_line` samples (`distance_m`, `position`,
## `forward`, `up`). `to_local` turns a sample's f64 world position (an Array) into a scene
## position; `closed` and `length_m` come from the manifest's `track`.
static func prepare(samples: Array, to_local: Callable, closed: bool, length_m: float) -> Dictionary:
	var line := {"positions": PackedVector3Array(), "forwards": PackedVector3Array(), "ups": PackedVector3Array(), "distances": PackedFloat32Array(), "cells": {}, "closed": closed, "length": length_m}
	# Step 1: copy each sample into parallel arrays, positions in scene space.
	for sample: Dictionary in samples:
		line["positions"].append(to_local.call(sample["position"]))
		line["forwards"].append(_vector(sample["forward"]))
		line["ups"].append(_vector(sample["up"]))
		line["distances"].append(float(sample["distance_m"]))
	# Step 2: file every sample under the cell it stands in.
	for i in range(line["positions"].size()):
		var key := _cell_of(line["positions"][i])
		if not line["cells"].has(key):
			line["cells"][key] = PackedInt32Array()
		line["cells"][key].append(i)
	return line


## `[s, t]` for scene position `point`: metres along the racing line and to its right, taken
## on the nearest stretch of line. `NO_HIT` when no sample is within reach.
static func project(line: Dictionary, point: Vector3) -> Vector2:
	var nearest := _nearest(line, point)
	if nearest < 0:
		return NO_HIT
	# Try the stretch before and the stretch after the nearest sample; keep the closer one.
	var best := NO_HIT
	var best_gap := INF
	for first in [_wrap(line, nearest - 1), nearest]:
		var second := _wrap(line, first + 1)
		if second == first:
			continue
		var found := _on_segment(line, first, second, point)
		if found["gap"] < best_gap:
			best_gap = found["gap"]
			best = found["st"]
	return best if best_gap < INF else Vector2(line["distances"][nearest], 0.0)


## One UV2 per vertex of `positions` (mesh space; `shift` carries them into scene space): `x`
## along the lap and `y` across the road, both 0 to 1 over the layer texture whose cells are
## described by `grid` (`columns`, `rows`, `along_spacing_m`, `across_min_m`, `across_spacing_m`).
## A vertex off the line's reach gets (0, 0).
static func uv2_for(line: Dictionary, grid: Dictionary, positions: PackedVector3Array, shift: Vector3) -> PackedVector2Array:
	var uvs := PackedVector2Array()
	uvs.resize(positions.size())
	for i in range(positions.size()):
		var st := project(line, positions[i] + shift)
		uvs[i] = Vector2.ZERO if is_nan(st.x) else texture_uv(grid, st.x, st.y)
	return uvs


## The texture coordinate of track-space point (`s`, `t`): a cell's texel centre is half a texel
## in from its edge, so a point on a cell's own coordinates reads that cell exactly. Clamped
## to the texture.
static func texture_uv(grid: Dictionary, s: float, t: float) -> Vector2:
	var u := (s / float(grid["along_spacing_m"]) + 0.5) / float(grid["columns"])
	var v := ((t - float(grid["across_min_m"])) / float(grid["across_spacing_m"]) + 0.5) / float(grid["rows"])
	return Vector2(clampf(u, 0.0, 1.0), clampf(v, 0.0, 1.0))


## The sample nearest `point` (ground distance) among the cells in reach, or -1.
static func _nearest(line: Dictionary, point: Vector3) -> int:
	var home := _cell_of(point)
	var best := -1
	var best_gap := INF
	for dx in range(-SEARCH_RINGS, SEARCH_RINGS + 1):
		for dz in range(-SEARCH_RINGS, SEARCH_RINGS + 1):
			for i in line["cells"].get(home + Vector2i(dx, dz), PackedInt32Array()):
				var gap := _ground_gap(line["positions"][i], point)
				if gap < best_gap:
					best_gap = gap
					best = i
	return best


## Where `point` falls on the stretch from sample `first` to `second`: `{"st": Vector2, "gap": float}`.
static func _on_segment(line: Dictionary, first: int, second: int, point: Vector3) -> Dictionary:
	var a: Vector3 = line["positions"][first]
	var b: Vector3 = line["positions"][second]
	var along := b - a
	var squared := along.x * along.x + along.z * along.z
	# The fraction of the stretch the point projects to, on the ground plane, kept on the stretch.
	var fraction := 0.0 if squared <= 0.0 else clampf(((point.x - a.x) * along.x + (point.z - a.z) * along.z) / squared, 0.0, 1.0)
	var on_line := a.lerp(b, fraction)
	var forward: Vector3 = line["forwards"][first].lerp(line["forwards"][second], fraction).normalized()
	var up: Vector3 = line["ups"][first].lerp(line["ups"][second], fraction).normalized()
	# Distance along: the stretch's own length, which wraps past the lap's end when closed.
	var span: float = line["distances"][second] - line["distances"][first]
	if span < 0.0:
		span += line["length"]
	var s: float = line["distances"][first] + fraction * span
	var t := (point - on_line).dot(forward.cross(up))
	return {"st": Vector2(fmod(s, line["length"]) if line["closed"] else s, t), "gap": _ground_gap(on_line, point)}


## Index `i` kept in range: wraps round a closed lap, clamps on a point-to-point track.
static func _wrap(line: Dictionary, i: int) -> int:
	var count: int = line["positions"].size()
	if line["closed"]:
		return posmod(i, count)
	return clampi(i, 0, count - 1)


## The search cell holding `point`.
static func _cell_of(point: Vector3) -> Vector2i:
	return Vector2i(floori(point.x / SEARCH_CELL_M), floori(point.z / SEARCH_CELL_M))


## Distance between two points on the ground plane (height ignored), metres.
static func _ground_gap(a: Vector3, b: Vector3) -> float:
	return Vector2(a.x - b.x, a.z - b.z).length()


## A scene vector from a manifest's 3-number array.
static func _vector(values: Array) -> Vector3:
	return Vector3(values[0], values[1], values[2])
