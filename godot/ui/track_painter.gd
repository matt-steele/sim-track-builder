## Drawing helpers for the map view: thinning long point lists, converting them to
## pixels through the camera, filling the road, the grid and the + buttons. Static
## functions that draw on the CanvasItem they are given, so the view stays small.
extends RefCounted

## Width of the antialiased outline drawn along a filled band's edges, pixels. Triangle
## fills are not smoothed on the Compatibility (GLES3) renderer, where 2D MSAA is
## unavailable, so this feathered outline in the fill colour smooths the boundary.
const BAND_OUTLINE_PX := 1.5


## Every `stride`-th point (always keeping the last) in a new array; the input is never changed.
static func thin(points: PackedVector2Array, stride: int) -> PackedVector2Array:
	if stride <= 1:
		return points.duplicate()
	var out := PackedVector2Array()
	for i in range(0, points.size(), stride):
		out.append(points[i])
	if (points.size() - 1) % stride != 0:
		out.append(points[points.size() - 1])
	return out


## Map points as view pixels, thinned to at most `max_segments` segments, in a new array.
static func to_pixels(points: PackedVector2Array, camera: RefCounted, max_segments: int) -> PackedVector2Array:
	var out := thin(points, ceili(float(points.size()) / max_segments))
	for i in out.size():
		out[i] = camera.to_view(out[i])
	return out


## Fills the band between two edges as one triangle list (two triangles per segment).
## Triangles are drawn as given, so a road that folds on a tight inside edge still draws.
static func fill_band(canvas: CanvasItem, left: PackedVector2Array, right: PackedVector2Array, colour: Color) -> void:
	var count := mini(left.size(), right.size())
	if count < 2:
		return
	var points := PackedVector2Array()
	points.resize(count * 2)
	for i in count:
		points[i * 2] = left[i]
		points[i * 2 + 1] = right[i]
	var indices := PackedInt32Array()
	indices.resize((count - 1) * 6)
	for i in count - 1:
		var k := i * 2
		var at := i * 6
		indices[at] = k
		indices[at + 1] = k + 1
		indices[at + 2] = k + 2
		indices[at + 3] = k + 1
		indices[at + 4] = k + 3
		indices[at + 5] = k + 2
	var colours := PackedColorArray()
	colours.resize(points.size())
	colours.fill(colour)
	RenderingServer.canvas_item_add_triangle_array(canvas.get_canvas_item(), indices, points, colours)
	# Smooth the jagged boundary: antialiased lines (which work on every renderer) in the fill colour.
	canvas.draw_polyline(left, colour, BAND_OUTLINE_PX, true)
	canvas.draw_polyline(right, colour, BAND_OUTLINE_PX, true)


## Map grid lines every `step_m` metres across the visible area, unless they would be closer than `min_px`.
static func draw_grid(canvas: CanvasItem, camera: RefCounted, view_size: Vector2, step_m: float, min_px: float, colour: Color) -> void:
	if step_m * camera.scale < min_px:
		return
	var box: Array[Vector2] = camera.visible_map_box(view_size)
	var lo := (box[0] / step_m).floor() * step_m
	var hi: Vector2 = box[1]
	var x := lo.x
	while x <= hi.x:
		canvas.draw_line(camera.to_view(Vector2(x, lo.y)), camera.to_view(Vector2(x, hi.y)), colour)
		x += step_m
	var y := lo.y
	while y <= hi.y:
		canvas.draw_line(camera.to_view(Vector2(lo.x, y)), camera.to_view(Vector2(hi.x, y)), colour)
		y += step_m


## A filled circle with a + sign at `at`.
static func draw_add_button(canvas: CanvasItem, at: Vector2, radius: float, arm: float, width: float, fill: Color, sign: Color) -> void:
	canvas.draw_circle(at, radius, fill, true, -1.0, true)
	canvas.draw_line(at - Vector2(arm, 0), at + Vector2(arm, 0), sign, width)
	canvas.draw_line(at - Vector2(0, arm), at + Vector2(0, arm), sign, width)
