## Draws the track from above: the road as a filled band, its edges, and the start line.
class_name TrackView
extends Control

## Colours, named once so the look can be changed in one place.
const BACKGROUND := Color(0.11, 0.12, 0.14)
const ROAD := Color(0.35, 0.37, 0.40)
const EDGE := Color(0.9, 0.9, 0.9)
const CENTRE := Color(0.95, 0.8, 0.2, 0.6)
## Space kept free round the track, pixels.
const MARGIN_PX := 24.0
## Width of the edge and centre lines, pixels.
const LINE_PX := 2.0

var _left := PackedVector2Array()
var _right := PackedVector2Array()
var _centre := PackedVector2Array()


## Shows a new track. Each array holds ground-plane points in metres.
func set_outline(left: PackedVector2Array, right: PackedVector2Array, centre: PackedVector2Array) -> void:
	_left = left
	_right = right
	_centre = centre
	queue_redraw()


## The scale (pixels per metre) and offset that fit the whole track in the view.
func _fit() -> Dictionary:
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for p in _left + _right:
		lo = lo.min(p)
		hi = hi.max(p)
	var span := (hi - lo).max(Vector2(1.0, 1.0))
	var room := size - Vector2(MARGIN_PX, MARGIN_PX) * 2.0
	var scale_px := minf(room.x / span.x, room.y / span.y)
	var offset := (size - span * scale_px) / 2.0 - lo * scale_px
	return {"scale": scale_px, "offset": offset}


## Converts metres to view pixels.
func _to_view(points: PackedVector2Array, fit: Dictionary) -> PackedVector2Array:
	var out := PackedVector2Array()
	for p in points:
		out.append(p * fit["scale"] + fit["offset"])
	return out


## Paints the background, then the road band, its edges and the centre line.
func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BACKGROUND)
	if _left.size() < 3:
		return
	var fit := _fit()
	var left := _to_view(_left, fit)
	var right := _to_view(_right, fit)
	# The road is drawn quad by quad so a bending track never self-overlaps in one polygon.
	for i in left.size():
		var j := (i + 1) % left.size()
		draw_colored_polygon(PackedVector2Array([left[i], left[j], right[j], right[i]]), ROAD)
	left.append(left[0])
	right.append(right[0])
	draw_polyline(left, EDGE, LINE_PX)
	draw_polyline(right, EDGE, LINE_PX)
	var centre := _to_view(_centre, fit)
	centre.append(centre[0])
	draw_polyline(centre, CENTRE, 1.0)
