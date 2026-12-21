## Track space for the road mesh (STBG-27): finds, for a point in the scene, how far along the
## racing line it is (`s`) and how far to the right of it (`t`), and turns that into the UV2
## the road shader reads its rubber and wear layers with (docs/stbg/0.3.0 FORMAT.md "Road
## surface"). Loader layer: engine-free, plain math on arrays and vectors.
extends RefCounted

## Side of a search cell, metres: about four racing line samples a cell, so a search that finds
## the line close by only reads a few dozen samples (STBG-29).
const SEARCH_CELL_M := 8.0
## How far from a point the line is looked for, metres, so the road and its drivable edge (a few
## tens of metres wide) are always within reach.
const SEARCH_REACH_M := 48.0
## How many rings of cells round the point's own cell a search covers at most.
const SEARCH_RINGS := ceili(SEARCH_REACH_M / SEARCH_CELL_M)
## How far a racing line sample may sit above or below a point and still be the road the point
## belongs to, metres. Banking, crowns and kerbs stay inside it; a bridge deck over a road
## (clearance is several metres more) does not, so a crossover reads its own road (STBG-29).
const HEIGHT_TOLERANCE_M := 3.0
## A triangle whose corners lie further apart than this share of the texture along the lap
## crosses the start line, where `s` wraps from the lap's end to 0 (STBG-29).
const SEAM_SPREAD := 0.5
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
	# Prefer a sample at the point's own height, so a road crossing over or under another is not
	# mistaken for it; with none in reach (a point far from its road), take the nearest at any height.
	var nearest := _nearest(line, point, HEIGHT_TOLERANCE_M)
	if nearest < 0:
		nearest = _nearest(line, point, INF)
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
## A vertex off the line's reach gets (0, 0). On a closed lap `x` is not clamped (the layer textures
## repeat along the lap), so `split_seam` can carry a triangle across the start line.
static func uv2_for(line: Dictionary, grid: Dictionary, positions: PackedVector3Array, shift: Vector3) -> PackedVector2Array:
	var uvs := PackedVector2Array()
	uvs.resize(positions.size())
	for i in range(positions.size()):
		var st := project(line, positions[i] + shift)
		uvs[i] = Vector2.ZERO if is_nan(st.x) else texture_uv(grid, st.x, st.y, line["closed"])
	return uvs


## Mends the start-line seam of a closed lap (STBG-29). A triangle with corners on both sides
## of the line would blend `x` from about 1 back to about 0 across its face and smear the whole
## lap's layers over it. Each such triangle gets its low corners as copies shifted by one lap
## (`x` + 1; the texture repeats), so `x` runs on past 1 across the line. `uv2` has one entry per
## vertex; `indices` is the triangle list (empty when the vertices are already in triples).
## Returns `{"copies": source vertex of each new vertex, appended after the existing ones,
## "uv2": all coordinates, "indices": the new triangle list}`; `copies` is empty (and the other
## two are the inputs) when no triangle crosses the line.
static func split_seam(uv2: PackedVector2Array, indices: PackedInt32Array) -> Dictionary:
	var triangles := indices
	if triangles.is_empty():
		triangles = PackedInt32Array()
		triangles.resize(uv2.size())
		for i in range(uv2.size()):
			triangles[i] = i
	var copies := PackedInt32Array()
	var coords := uv2.duplicate()
	var copy_of := {}
	var rewritten := triangles.duplicate()
	# Step 1: find each triangle that spans the seam, and move its low corners a lap on.
	for first in range(0, triangles.size() - 2, 3):
		var low := INF
		var high := -INF
		for corner in range(3):
			low = minf(low, uv2[triangles[first + corner]].x)
			high = maxf(high, uv2[triangles[first + corner]].x)
		if high - low <= SEAM_SPREAD:
			continue
		for corner in range(3):
			var source := triangles[first + corner]
			if uv2[source].x > high - SEAM_SPREAD:
				continue
			# Step 2: one copy per source vertex, shared by every triangle that needs it.
			if not copy_of.has(source):
				copy_of[source] = coords.size()
				copies.append(source)
				coords.append(Vector2(uv2[source].x + 1.0, uv2[source].y))
			rewritten[first + corner] = copy_of[source]
	if copies.is_empty():
		return {"copies": copies, "uv2": uv2, "indices": indices}
	return {"copies": copies, "uv2": coords, "indices": rewritten}


## The texture coordinate of track-space point (`s`, `t`): a cell's texel centre is half a texel
## in from its edge, so a point on a cell's own coordinates reads that cell exactly. Clamped
## to the texture; along the lap too unless `wrap_u` (a closed lap, whose texture repeats).
static func texture_uv(grid: Dictionary, s: float, t: float, wrap_u: bool = false) -> Vector2:
	var u := (s / float(grid["along_spacing_m"]) + 0.5) / float(grid["columns"])
	var v := ((t - float(grid["across_min_m"])) / float(grid["across_spacing_m"]) + 0.5) / float(grid["rows"])
	return Vector2(u if wrap_u else clampf(u, 0.0, 1.0), clampf(v, 0.0, 1.0))


## The sample nearest `point` (ground distance) among the cells in reach and within `rise_m`
## above or below it, or -1. Searches ring by ring outward and stops once the best sample found is
## closer than any cell not yet read can hold one.
static func _nearest(line: Dictionary, point: Vector3, rise_m: float) -> int:
	var home := _cell_of(point)
	var best := -1
	var best_gap := INF
	for ring in range(SEARCH_RINGS + 1):
		for cell in _ring_cells(home, ring):
			for i in line["cells"].get(cell, PackedInt32Array()):
				if absf(line["positions"][i].y - point.y) > rise_m:
					continue
				var gap := _ground_gap(line["positions"][i], point)
				if gap < best_gap:
					best_gap = gap
					best = i
		# Every cell past this ring is at least `ring` cells away from the point.
		if best_gap <= ring * SEARCH_CELL_M:
			break
	return best


## The cells at exactly `ring` cells from `home` (Chebyshev distance); `home` itself for ring 0.
static func _ring_cells(home: Vector2i, ring: int) -> Array[Vector2i]:
	var cells: Array[Vector2i] = []
	if ring == 0:
		cells.append(home)
		return cells
	# The top and bottom rows, then the sides between them.
	for dx in range(-ring, ring + 1):
		cells.append(home + Vector2i(dx, -ring))
		cells.append(home + Vector2i(dx, ring))
	for dz in range(-ring + 1, ring):
		cells.append(home + Vector2i(-ring, dz))
		cells.append(home + Vector2i(ring, dz))
	return cells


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
