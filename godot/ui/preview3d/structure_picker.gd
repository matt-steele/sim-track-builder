## Finds the placed structure under a mouse ray in the 3D preview (T-251). A structure is a
## turned box standing on the ground, so its footprint (the four map corners) is extruded
## from its foot to its top and the ray is clipped against that prism. Engine-free maths on
## plain values, so it needs no scene.
extends RefCounted

## How far below the ground a structure's foot sits, metres (the export sinks it by this much).
const FOOT_SINK_M := 0.3
## Smallest ray component treated as non-parallel to a face.
const PARALLEL_EPSILON := 1e-9


## The distance along the ray from `origin` in `direction` at which it enters the prism over
## the footprint `corners` (map points, x and z) between heights `foot` and `top`, or -1.0
## when it misses. A ray that starts inside enters at 0.
static func ray_distance(corners: PackedVector2Array, foot: float, top: float, origin: Vector3, direction: Vector3) -> float:
	if corners.size() < 3:
		return -1.0
	# Clip the ray's parameter span against the height slab, then each footprint edge.
	var span := _clip_slab(foot, top, origin.y, direction.y, Vector2(0.0, INF))
	var turn := _winding(corners)
	for index in corners.size():
		if span.x > span.y:
			return -1.0
		var edge := corners[(index + 1) % corners.size()] - corners[index]
		# The inside is to the left of each edge for a counter-clockwise footprint.
		var inward := Vector2(-edge.y, edge.x) * turn
		var start := Vector2(origin.x, origin.z) - corners[index]
		var rate := inward.dot(Vector2(direction.x, direction.z))
		span = _clip_half(inward.dot(start), rate, span)
	return span.x if span.x <= span.y else -1.0


## The id of the structure nearest the ray, or "" when it hits none. `structures` are as
## TrackSession.structures() gives them; `height_at` is `Callable(x, z) -> ground height`.
static func pick(structures: Array, height_at: Callable, origin: Vector3, direction: Vector3) -> String:
	var best := ""
	var best_distance := INF
	for structure: Dictionary in structures:
		var at: Vector2 = structure["at"]
		var foot: float = float(height_at.call(at.x, at.y)) - FOOT_SINK_M
		var distance := ray_distance(structure["corners"], foot, foot + float(structure["heightM"]) + FOOT_SINK_M, origin, direction)
		if distance >= 0.0 and distance < best_distance:
			best_distance = distance
			best = structure["id"]
	return best


## 1.0 when the footprint runs counter-clockwise (in x, z), else -1.0.
static func _winding(corners: PackedVector2Array) -> float:
	var area := 0.0
	for index in corners.size():
		var next := corners[(index + 1) % corners.size()]
		area += corners[index].x * next.y - next.x * corners[index].y
	return 1.0 if area >= 0.0 else -1.0


## `span` (entry, exit) clipped to where `from + t * rate` lies between `low` and `high`.
static func _clip_slab(low: float, high: float, from: float, rate: float, span: Vector2) -> Vector2:
	if absf(rate) < PARALLEL_EPSILON:
		return span if from >= low and from <= high else Vector2(1.0, 0.0)
	var near := (low - from) / rate
	var far := (high - from) / rate
	return Vector2(maxf(span.x, minf(near, far)), minf(span.y, maxf(near, far)))


## `span` clipped to where `start + t * rate` is not negative (the inner side of an edge).
static func _clip_half(start: float, rate: float, span: Vector2) -> Vector2:
	if absf(rate) < PARALLEL_EPSILON:
		return span if start >= 0.0 else Vector2(1.0, 0.0)
	var cut := -start / rate
	if rate > 0.0:
		return Vector2(maxf(span.x, cut), span.y)
	return Vector2(span.x, minf(span.y, cut))
