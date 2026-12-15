## The top-down schematic (VIZ-12): draws the layout from above, highlights the
## selected element, and reports clicks so the editor can select what was hit.
## Scroll to zoom, drag with the right or middle button to pan.
extends Control

## Sent when the user clicks the view: the ground point under the mouse, in metres.
signal ground_clicked(point: Vector2)

## Colours, named once so the look can be changed in one place.
const BACKGROUND := Color(0.11, 0.12, 0.14)
const GRID := Color(1, 1, 1, 0.04)
const ROAD := Color(0.35, 0.37, 0.40)
const SELECTED := Color(0.25, 0.55, 0.95)
const EDGE := Color(0.9, 0.9, 0.9)
const CENTRE := Color(0.95, 0.8, 0.2, 0.6)
const START := Color(1, 1, 1)
const END_MARK := Color(0.95, 0.35, 0.3)
## Space kept free round the track when fitting, pixels.
const MARGIN_PX := 32.0
## Width of the edge lines, pixels.
const LINE_PX := 2.0
## Grid spacing, metres.
const GRID_M := 50.0
## Zoom step per wheel notch, and the zoom limits, pixels per metre.
const ZOOM_STEP := 1.15
const MIN_SCALE := 0.05
const MAX_SCALE := 50.0
## Radius of the open-end marker, pixels.
const END_RADIUS_PX := 5.0

var _left := PackedVector2Array()
var _right := PackedVector2Array()
var _centre := PackedVector2Array()
var _elements := PackedInt32Array()
var _closed := false
var _selected := -1
## Pixels per metre, and the pixel position of the ground origin.
var _scale := 1.0
var _offset := Vector2.ZERO
var _fit_pending := true
var _panning := false


func _ready() -> void:
	clip_contents = true
	resized.connect(func() -> void: queue_redraw())


## Shows a new outline. `preview` is the dictionary from TrackEditor.preview().
func set_track(preview: Dictionary, closed: bool, selected: int) -> void:
	_left = preview["left"]
	_right = preview["right"]
	_centre = preview["centre"]
	_elements = preview["elements"]
	_closed = closed
	_selected = selected
	queue_redraw()


## Fits the whole layout in the view on the next draw.
func fit() -> void:
	_fit_pending = true
	queue_redraw()


## Ground point (metres) under a view pixel.
func to_ground(pixel: Vector2) -> Vector2:
	return (pixel - _offset) / _scale


func _apply_fit() -> void:
	_fit_pending = false
	if _left.size() < 2 or size.x <= 0.0:
		return
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for p in _left + _right:
		lo = lo.min(p)
		hi = hi.max(p)
	var span := (hi - lo).max(Vector2(1.0, 1.0))
	var room := (size - Vector2(MARGIN_PX, MARGIN_PX) * 2.0).max(Vector2(1.0, 1.0))
	_scale = clampf(minf(room.x / span.x, room.y / span.y), MIN_SCALE, MAX_SCALE)
	_offset = (size - span * _scale) / 2.0 - lo * _scale


func _gui_input(event: InputEvent) -> void:
	var button := event as InputEventMouseButton
	if button != null and button.pressed:
		match button.button_index:
			MOUSE_BUTTON_LEFT:
				ground_clicked.emit(to_ground(button.position))
			MOUSE_BUTTON_WHEEL_UP:
				_zoom_at(button.position, ZOOM_STEP)
			MOUSE_BUTTON_WHEEL_DOWN:
				_zoom_at(button.position, 1.0 / ZOOM_STEP)
	if button != null and button.button_index in [MOUSE_BUTTON_RIGHT, MOUSE_BUTTON_MIDDLE]:
		_panning = button.pressed
	var motion := event as InputEventMouseMotion
	if motion != null and _panning:
		_offset += motion.relative
		queue_redraw()


## Zooms by `factor`, keeping the ground point under `pixel` in place.
func _zoom_at(pixel: Vector2, factor: float) -> void:
	var anchor := to_ground(pixel)
	_scale = clampf(_scale * factor, MIN_SCALE, MAX_SCALE)
	_offset = pixel - anchor * _scale
	queue_redraw()


func _to_view(points: PackedVector2Array) -> PackedVector2Array:
	var out := PackedVector2Array()
	out.resize(points.size())
	for i in points.size():
		out[i] = points[i] * _scale + _offset
	return out


func _draw_grid() -> void:
	var step := GRID_M * _scale
	if step < 8.0:
		return
	var x := fposmod(_offset.x, step)
	while x < size.x:
		draw_line(Vector2(x, 0), Vector2(x, size.y), GRID)
		x += step
	var y := fposmod(_offset.y, step)
	while y < size.y:
		draw_line(Vector2(0, y), Vector2(size.x, y), GRID)
		y += step


func _draw() -> void:
	if _fit_pending:
		_apply_fit()
	draw_rect(Rect2(Vector2.ZERO, size), BACKGROUND)
	_draw_grid()
	if _left.size() < 2:
		return
	var left := _to_view(_left)
	var right := _to_view(_right)
	# The road is drawn quad by quad so a bending track never self-overlaps in one polygon.
	for i in left.size() - 1:
		var colour := SELECTED if _elements[i] == _selected else ROAD
		draw_colored_polygon(PackedVector2Array([left[i], left[i + 1], right[i + 1], right[i]]), colour)
	draw_polyline(left, EDGE, LINE_PX)
	draw_polyline(right, EDGE, LINE_PX)
	draw_polyline(_to_view(_centre), CENTRE, 1.0)
	draw_line(left[0], right[0], START, LINE_PX * 2.0)
	if not _closed:
		draw_circle((left[-1] + right[-1]) / 2.0, END_RADIUS_PX, END_MARK)
