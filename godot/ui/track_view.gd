## The top-down schematic (VIZ-12): draws the layout from above with north up,
## highlights the selected element, and shows a + button at each open end.
## Left click selects the element under the mouse or presses a + button; the
## wheel zooms and a right or middle drag pans. Points are map metres (x east, y south).
extends Control

## The user clicked the road; `index` is the element under the mouse, or -1 for none.
signal element_picked(index: int)
## The user pressed the + button at the start (`at_start`) or at the finish.
signal end_pressed(at_start: bool)

## Colours, named once so the look can be changed in one place.
const BACKGROUND := Color(0.11, 0.12, 0.14)
const GRID := Color(1, 1, 1, 0.04)
const ROAD := Color(0.35, 0.37, 0.40)
const SELECTED := Color(0.25, 0.55, 0.95)
const EDGE := Color(0.9, 0.9, 0.9)
const CENTRE := Color(0.95, 0.8, 0.2, 0.6)
const START := Color(1, 1, 1)
const ADD_BUTTON := Color(0.2, 0.7, 0.4)
const ADD_SIGN := Color(1, 1, 1)
## Space kept free round the track when fitting, pixels.
const MARGIN_PX := 64.0
## Width of the edge and start lines, pixels.
const LINE_PX := 2.0
## Grid spacing, metres, and the closest the grid lines may be drawn, pixels.
const GRID_M := 50.0
const MIN_GRID_PX := 8.0
## Zoom step per wheel notch, and the zoom limits, pixels per metre.
const ZOOM_STEP := 1.15
const MIN_SCALE := 0.01
const MAX_SCALE := 50.0
## The + buttons: radius, distance beyond the end, and the arm length of the sign, pixels.
const ADD_RADIUS_PX := 12.0
const ADD_GAP_PX := 24.0
const ADD_ARM_PX := 6.0
## Most road segments drawn; longer layouts are thinned so drawing stays fast.
const MAX_DRAW_SEGMENTS := 4000

var _left := PackedVector2Array()
var _right := PackedVector2Array()
var _centre := PackedVector2Array()
var _sel_left := PackedVector2Array()
var _sel_right := PackedVector2Array()
## Open ends as given by TrackSession.open_ends(): empty when closed.
var _ends: Array = []
## Pixels per metre, and the pixel position of the map origin.
var _scale := 1.0
var _offset := Vector2.ZERO
var _fit_pending := true
var _panning := false
## The session whose layout is shown, set by the editor so clicks can pick elements.
var session: TrackSession


func _ready() -> void:
	clip_contents = true
	resized.connect(queue_redraw)


## Shows the layout held by `session` and its selected element.
func show_session(session: TrackSession) -> void:
	_left = session.edge(TrackSession.EDGE_LEFT)
	_right = session.edge(TrackSession.EDGE_RIGHT)
	_centre = session.edge(TrackSession.EDGE_CENTRE)
	var selected: int = session.selected()
	_sel_left = session.element_edge(selected, TrackSession.EDGE_LEFT)
	_sel_right = session.element_edge(selected, TrackSession.EDGE_RIGHT)
	_ends = session.open_ends()
	queue_redraw()


## Fits the whole layout in the view on the next draw.
func fit() -> void:
	_fit_pending = true
	queue_redraw()


## Map point (metres) under a view pixel.
func to_map(pixel: Vector2) -> Vector2:
	return (pixel - _offset) / _scale


## View pixel of a map point.
func to_view(point: Vector2) -> Vector2:
	return point * _scale + _offset


## Scale and offset that fit the layout inside the view, leaving a margin.
func _apply_fit() -> void:
	_fit_pending = false
	if _left.size() < 2 or size.x <= 0.0:
		return
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for p in _left + _right:
		lo = lo.min(p)
		hi = hi.max(p)
	var span := (hi - lo).max(Vector2.ONE)
	var room := (size - Vector2.ONE * MARGIN_PX * 2.0).max(Vector2.ONE)
	_scale = clampf(minf(room.x / span.x, room.y / span.y), MIN_SCALE, MAX_SCALE)
	_offset = (size - span * _scale) / 2.0 - lo * _scale


## Pixel centre of the + button at an open end.
func _add_button_at(end: Dictionary) -> Vector2:
	var outward: Vector2 = end["outward"]
	return to_view(end["at"]) + outward * (ADD_GAP_PX + ADD_RADIUS_PX)


## Which + button is under `pixel`: 0 start, 1 finish, or -1 for none.
func _end_under(pixel: Vector2) -> int:
	for i in _ends.size():
		if pixel.distance_to(_add_button_at(_ends[i])) <= ADD_RADIUS_PX:
			return i
	return -1


## Handles a left click: a + button first, else the road.
func click(pixel: Vector2, session: TrackSession) -> void:
	var end := _end_under(pixel)
	if end >= 0:
		end_pressed.emit(end == 0)
	else:
		element_picked.emit(session.pick(to_map(pixel)))



func _gui_input(event: InputEvent) -> void:
	var button := event as InputEventMouseButton
	if button != null and button.pressed:
		match button.button_index:
			MOUSE_BUTTON_LEFT:
				if session != null:
					click(button.position, session)
			MOUSE_BUTTON_WHEEL_UP:
				zoom_at(button.position, ZOOM_STEP)
			MOUSE_BUTTON_WHEEL_DOWN:
				zoom_at(button.position, 1.0 / ZOOM_STEP)
	if button != null and button.button_index in [MOUSE_BUTTON_RIGHT, MOUSE_BUTTON_MIDDLE]:
		_panning = button.pressed
	var motion := event as InputEventMouseMotion
	if motion != null and _panning:
		pan(motion.relative)


## Zooms by `factor`, keeping the map point under `pixel` in place.
func zoom_at(pixel: Vector2, factor: float) -> void:
	var anchor := to_map(pixel)
	_scale = clampf(_scale * factor, MIN_SCALE, MAX_SCALE)
	_offset = pixel - anchor * _scale
	queue_redraw()


## Moves the view by `pixels`.
func pan(pixels: Vector2) -> void:
	_offset += pixels
	queue_redraw()


## Every `stride`-th point (always keeping the last), so long layouts draw quickly.
static func thin(points: PackedVector2Array, stride: int) -> PackedVector2Array:
	if stride <= 1:
		return points
	var out := PackedVector2Array()
	for i in range(0, points.size(), stride):
		out.append(points[i])
	if (points.size() - 1) % stride != 0:
		out.append(points[points.size() - 1])
	return out


## Map points as view pixels, thinned to at most MAX_DRAW_SEGMENTS segments.
func _to_view_thin(points: PackedVector2Array) -> PackedVector2Array:
	var stride := ceili(float(points.size()) / MAX_DRAW_SEGMENTS)
	var out := thin(points, stride)
	for i in out.size():
		out[i] = to_view(out[i])
	return out


## Fills the band between two edges as one triangle list (two triangles per segment).
## Triangles are drawn as given, so a road that folds on a tight inside edge still draws.
func _fill_band(left: PackedVector2Array, right: PackedVector2Array, colour: Color) -> void:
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
	RenderingServer.canvas_item_add_triangle_array(get_canvas_item(), indices, points, colours)


func _draw_grid() -> void:
	var step := GRID_M * _scale
	if step < MIN_GRID_PX:
		return
	var x := fposmod(_offset.x, step)
	while x < size.x:
		draw_line(Vector2(x, 0), Vector2(x, size.y), GRID)
		x += step
	var y := fposmod(_offset.y, step)
	while y < size.y:
		draw_line(Vector2(0, y), Vector2(size.x, y), GRID)
		y += step


## A green circle with a + sign at each open end.
func _draw_add_buttons() -> void:
	for end in _ends:
		var at := _add_button_at(end)
		draw_circle(at, ADD_RADIUS_PX, ADD_BUTTON)
		draw_line(at - Vector2(ADD_ARM_PX, 0), at + Vector2(ADD_ARM_PX, 0), ADD_SIGN, LINE_PX)
		draw_line(at - Vector2(0, ADD_ARM_PX), at + Vector2(0, ADD_ARM_PX), ADD_SIGN, LINE_PX)


func _draw() -> void:
	if _fit_pending:
		_apply_fit()
	draw_rect(Rect2(Vector2.ZERO, size), BACKGROUND)
	_draw_grid()
	if _left.size() < 2:
		return
	var left := _to_view_thin(_left)
	var right := _to_view_thin(_right)
	_fill_band(left, right, ROAD)
	_fill_band(_to_view_thin(_sel_left), _to_view_thin(_sel_right), SELECTED)
	draw_polyline(left, EDGE, LINE_PX)
	draw_polyline(right, EDGE, LINE_PX)
	draw_polyline(_to_view_thin(_centre), CENTRE, 1.0)
	draw_line(left[0], right[0], START, LINE_PX * 2.0)
	_draw_add_buttons()
