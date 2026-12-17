## The map view's camera: scale, pan offset and view rotation, and every conversion
## between map metres (x east, y south) and view pixels. Turning the view only changes
## how the map is shown; the track itself does not rotate.
extends RefCounted

## Zoom limits, pixels per metre.
const MIN_SCALE := 0.01
const MAX_SCALE := 50.0

## Pixels per metre.
var scale := 1.0
## Pixel position of the map origin.
var offset := Vector2.ZERO
## View rotation, radians clockwise on screen.
var angle := 0.0


## View pixel of a map point.
func to_view(point: Vector2) -> Vector2:
	return point.rotated(angle) * scale + offset


## The map-to-view transform as a Transform2D (the same as `to_view`), so a drawing
## built once in map metres can be drawn under it without converting every point.
func transform() -> Transform2D:
	return Transform2D(angle, Vector2(scale, scale), 0.0, offset)


## Map point under a view pixel.
func to_map(pixel: Vector2) -> Vector2:
	return ((pixel - offset) / scale).rotated(-angle)


## Zooms by `factor`, keeping the map point under `pixel` in place.
func zoom_at(pixel: Vector2, factor: float) -> void:
	var anchor := to_map(pixel)
	scale = clampf(scale * factor, MIN_SCALE, MAX_SCALE)
	offset = pixel - anchor.rotated(angle) * scale


## Turns the view by `radians`, keeping the map point under `pixel` in place.
func rotate_at(pixel: Vector2, radians: float) -> void:
	var anchor := to_map(pixel)
	angle = wrapf(angle + radians, -PI, PI)
	offset = pixel - anchor.rotated(angle) * scale


## Moves the view by `pixels`.
func pan(pixels: Vector2) -> void:
	offset += pixels


## Scale and offset that fit `points` inside a view of `view_size`, `margin` pixels in from each side, at the current rotation.
func fit(points: PackedVector2Array, view_size: Vector2, margin: float) -> void:
	if points.size() < 2 or view_size.x <= 0.0:
		return
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for p in points:
		var turned := p.rotated(angle)
		lo = lo.min(turned)
		hi = hi.max(turned)
	var span := (hi - lo).max(Vector2.ONE)
	var room := (view_size - Vector2.ONE * margin * 2.0).max(Vector2.ONE)
	scale = clampf(minf(room.x / span.x, room.y / span.y), MIN_SCALE, MAX_SCALE)
	offset = (view_size - span * scale) / 2.0 - lo * scale


## The map-space box `[lo, hi]` covering a view of `view_size` (for drawing the grid).
func visible_map_box(view_size: Vector2) -> Array[Vector2]:
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for corner in [Vector2.ZERO, Vector2(view_size.x, 0), view_size, Vector2(0, view_size.y)]:
		var p := to_map(corner)
		lo = lo.min(p)
		hi = hi.max(p)
	return [lo, hi]


## The camera as plain values, for saving.
func to_dict() -> Dictionary:
	return {"scale": scale, "offset": offset, "angle": angle}


## Restores a camera saved by `to_dict`. Returns false (changing nothing) if `data` is not a valid camera.
func from_dict(data: Variant) -> bool:
	if not (data is Dictionary and data.get("scale") is float and data.get("offset") is Vector2 and data.get("angle") is float):
		return false
	scale = clampf(data["scale"], MIN_SCALE, MAX_SCALE)
	offset = data["offset"]
	angle = wrapf(data["angle"], -PI, PI)
	return true


## Moves the view so map point `point` is at the middle of a view of `view_size`,
## keeping the zoom and rotation.
func center_on(point: Vector2, view_size: Vector2) -> void:
	offset = view_size / 2.0 - point.rotated(angle) * scale
