## The top-down schematic (VIZ-12): draws the layout from above, highlights the
## selected element, paints arrows showing the driving direction, and shows a + button
## at each open end. Navigation works with a
## mouse or a trackpad: click to select or press a + button, drag (left, middle or
## right) or two-finger scroll to pan, wheel or pinch to zoom, Shift+scroll, Option/Alt+drag
## or Q and E to turn the view, F to fit and R to put north back up.
extends Control

## The user clicked the road; `index` is the element under the mouse, or -1 for none.
signal element_picked(index: int)
## The user pressed the + button at the start (`at_start`) or at the finish.
signal end_pressed(at_start: bool)

const MapCamera := preload("res://ui/map_camera.gd")
const Painter := preload("res://ui/track_painter.gd")
const DirectionPainter := preload("res://ui/direction_painter.gd")
const MapLayers := preload("res://ui/map_layers.gd")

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
const HINT := Color(1, 1, 1, 0.45)
## Space kept free round the track when fitting, pixels.
const MARGIN_PX := 64.0
## How near the view's edge the selected element may reach before the view follows it, pixels.
const FOLLOW_MARGIN_PX := 12.0
## Width of the edge and start lines, pixels.
const LINE_PX := 2.0
## Whether lines are drawn antialiased (smooth edges).
const ANTIALIAS := true
## Grid spacing, metres, and the closest the grid lines may be drawn, pixels.
const GRID_M := 50.0
const MIN_GRID_PX := 8.0
## Zoom per wheel notch.
const ZOOM_STEP := 1.15
## View turn per wheel notch or Q/E press, and per pixel of two-finger scroll, radians.
const ROTATE_STEP := PI / 24.0
const ROTATE_PER_SCROLL_PX := 0.01
## Pixels of pan per unit of trackpad scroll.
const PAN_GESTURE_PX := 8.0
## A left press that moves further than this is a drag, not a click, pixels.
const DRAG_THRESHOLD_PX := 4.0
## The + buttons: radius, distance beyond the end, and the arm length of the sign, pixels.
const ADD_RADIUS_PX := 12.0
const ADD_GAP_PX := 24.0
const ADD_ARM_PX := 6.0
## Most road segments drawn; longer layouts are thinned so drawing stays fast.
const MAX_DRAW_SEGMENTS := 4000
## The controls hint in the corner: text, font size and inset, pixels.
const HINT_TEXT := "Drag or two-finger scroll: pan · Wheel or pinch: zoom · Shift+scroll, Alt+drag, Q/E: turn · F: fit · R: north up"
const HINT_FONT_PX := 12
const HINT_INSET_PX := 8.0

## Map points (metres) as given by the session; never changed here.
var _left := PackedVector2Array()
var _right := PackedVector2Array()
var _centre := PackedVector2Array()
var _sel_left := PackedVector2Array()
var _sel_right := PackedVector2Array()
## Open ends as given by TrackSession.open_ends(): empty when closed.
var _ends: Array = []
var camera: MapCamera = MapCamera.new()
var _fit_pending := true
## Mouse buttons held for dragging, where the left press began, and whether it became a drag.
var _held := {}
var _press_at := Vector2.ZERO
var _dragged := false
## The session whose layout is shown, set by the editor so clicks can pick elements.
var session: TrackSession
## Which feature layers are drawn (ui/map_layers.gd); null draws all of them.
var layers: RefCounted:
	set(value):
		if layers != null and layers.changed.is_connected(queue_redraw):
			layers.changed.disconnect(queue_redraw)
		layers = value
		if layers != null:
			layers.changed.connect(queue_redraw)
		queue_redraw()


func _ready() -> void:
	clip_contents = true
	resized.connect(queue_redraw)


## Shows the layout held by `track_session` and its selected element.
func show_session(track_session: TrackSession) -> void:
	_left = track_session.edge(TrackSession.EDGE_LEFT)
	_right = track_session.edge(TrackSession.EDGE_RIGHT)
	_centre = track_session.edge(TrackSession.EDGE_CENTRE)
	var selected: int = track_session.selected()
	_sel_left = track_session.element_edge(selected, TrackSession.EDGE_LEFT)
	_sel_right = track_session.element_edge(selected, TrackSession.EDGE_RIGHT)
	_ends = track_session.open_ends()
	queue_redraw()


## Whether the selected element reaches past the edge of the view (or off it).
func selection_off_screen() -> bool:
	if size.x <= 0.0 or _sel_left.is_empty():
		return false
	var visible_box := Rect2(Vector2.ZERO, size).grow(-FOLLOW_MARGIN_PX)
	for edge: PackedVector2Array in [_sel_left, _sel_right]:
		for point in edge:
			if not visible_box.has_point(camera.to_view(point)):
				return true
	return false


## Refits the view when the selected element has run off it (U-05): adding or
## lengthening an element at the end of a layout that already fills the view. Returns
## true when it refits.
func follow_selection() -> bool:
	if not selection_off_screen():
		return false
	fit()
	return true


## Fits the whole layout in the view on the next draw.
func fit() -> void:
	_fit_pending = true
	queue_redraw()


## Centres the view on map point `point` (metres) without changing the zoom, so a
## problem in the problems list can be looked at.
func center_on(point: Vector2) -> void:
	_fit_pending = false
	camera.center_on(point, size)
	queue_redraw()


## Restores a saved camera (pan, zoom, rotation) instead of fitting the layout. Returns true if `data` was valid.
func restore_camera(data: Variant) -> bool:
	if not camera.from_dict(data):
		return false
	_fit_pending = false
	queue_redraw()
	return true


## Puts north back up, keeping the view's centre in place.
func reset_rotation() -> void:
	camera.rotate_at(size / 2.0, -camera.angle)
	queue_redraw()


## Pixel centre of the + button at an open end.
func _add_button_at(end: Dictionary) -> Vector2:
	var outward: Vector2 = end["outward"]
	return camera.to_view(end["at"]) + outward.rotated(camera.angle) * (ADD_GAP_PX + ADD_RADIUS_PX)


## Which + button is under `pixel`: 0 start, 1 finish, or -1 for none.
func _end_under(pixel: Vector2) -> int:
	for i in _ends.size():
		if pixel.distance_to(_add_button_at(_ends[i])) <= ADD_RADIUS_PX:
			return i
	return -1


## Handles a left click: a + button first, else the road.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	var end := _end_under(pixel)
	if end >= 0:
		end_pressed.emit(end == 0)
	else:
		element_picked.emit(track_session.pick(camera.to_map(pixel)))


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		_on_button(event)
	elif event is InputEventMouseMotion:
		_on_motion(event)
	elif event is InputEventPanGesture:
		_on_scroll(event)
	elif event is InputEventMagnifyGesture:
		zoom_at(event.position, event.factor)


## Wheel zooms (Shift+wheel turns); presses start drags; a left release that did not drag is a click.
func _on_button(button: InputEventMouseButton) -> void:
	var notches := button.factor if button.factor > 0.0 else 1.0
	match button.button_index:
		MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN:
			if not button.pressed:
				return
			var sign := 1.0 if button.button_index == MOUSE_BUTTON_WHEEL_UP else -1.0
			if button.shift_pressed:
				rotate_at(button.position, sign * ROTATE_STEP * notches)
			else:
				zoom_at(button.position, pow(ZOOM_STEP, sign * notches))
		MOUSE_BUTTON_LEFT, MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_RIGHT:
			_held[button.button_index] = button.pressed
			if button.button_index != MOUSE_BUTTON_LEFT:
				return
			if button.pressed:
				_press_at = button.position
				_dragged = false
			elif not _dragged and session != null:
				click(button.position, session)


## A drag with any held button pans; Alt with the left button turns the view about its centre.
func _on_motion(motion: InputEventMouseMotion) -> void:
	if _held.get(MOUSE_BUTTON_LEFT, false) and not _dragged:
		_dragged = motion.position.distance_to(_press_at) > DRAG_THRESHOLD_PX
		if not _dragged:
			return
	if not _held.values().has(true):
		return
	if motion.alt_pressed and _held.get(MOUSE_BUTTON_LEFT, false):
		var centre := size / 2.0
		var before := (motion.position - motion.relative - centre).angle()
		rotate_at(centre, (motion.position - centre).angle() - before)
	else:
		pan(motion.relative)


## Two-finger scroll pans; with Shift it turns the view, with Ctrl or Cmd it zooms.
func _on_scroll(gesture: InputEventPanGesture) -> void:
	if gesture.shift_pressed:
		rotate_at(gesture.position, gesture.delta.y * ROTATE_PER_SCROLL_PX * PAN_GESTURE_PX)
	elif gesture.ctrl_pressed or gesture.meta_pressed:
		zoom_at(gesture.position, pow(ZOOM_STEP, -gesture.delta.y))
	else:
		pan(-gesture.delta * PAN_GESTURE_PX)


func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key != null and key.pressed and not key.echo and not (key.ctrl_pressed or key.meta_pressed):
		handle_key(key.keycode)


## Q and E turn the view, F fits it, R puts north up. Returns true if handled.
func handle_key(keycode: Key) -> bool:
	match keycode:
		KEY_Q:
			rotate_at(size / 2.0, -ROTATE_STEP)
		KEY_E:
			rotate_at(size / 2.0, ROTATE_STEP)
		KEY_F:
			fit()
		KEY_R:
			reset_rotation()
		_:
			return false
	return true


## Zooms by `factor`, keeping the map point under `pixel` in place.
func zoom_at(pixel: Vector2, factor: float) -> void:
	camera.zoom_at(pixel, factor)
	queue_redraw()


## Turns the view by `radians` about `pixel`.
func rotate_at(pixel: Vector2, radians: float) -> void:
	camera.rotate_at(pixel, radians)
	queue_redraw()


## Moves the view by `pixels`.
func pan(pixels: Vector2) -> void:
	camera.pan(pixels)
	queue_redraw()


## Whether feature layer `id` (MapLayers ids) is drawn: switched on, or its tool is open
## (`editing`). With no layers object everything is drawn.
func layer_drawn(id: String, editing := false) -> bool:
	return layers == null or layers.is_drawn(id, editing)


## Whether a layer above draws the start/finish itself, so the plain line at the layout's
## start is left out. False here; a view that draws the start/finish overrides it.
func _draws_start() -> bool:
	return false


## Draws anything layered under the track (over the grid). Does nothing here; a view that adds layers overrides it.
func _draw_underlays() -> void:
	pass


## Draws anything layered over the track. Does nothing here; a view that adds layers overrides it.
func _draw_overlays() -> void:
	pass


func _draw() -> void:
	if _fit_pending:
		_fit_pending = false
		camera.fit(_left + _right, size, MARGIN_PX)
	draw_rect(Rect2(Vector2.ZERO, size), BACKGROUND)
	Painter.draw_grid(self, camera, size, GRID_M, MIN_GRID_PX, GRID)
	_draw_underlays()
	if _left.size() >= 2:
		var left := Painter.to_pixels(_left, camera, MAX_DRAW_SEGMENTS)
		var right := Painter.to_pixels(_right, camera, MAX_DRAW_SEGMENTS)
		Painter.fill_band(self, left, right, ROAD)
		var sel_left := Painter.to_pixels(_sel_left, camera, MAX_DRAW_SEGMENTS)
		Painter.fill_band(self, sel_left, Painter.to_pixels(_sel_right, camera, MAX_DRAW_SEGMENTS), SELECTED)
		draw_polyline(left, EDGE, LINE_PX, ANTIALIAS)
		draw_polyline(right, EDGE, LINE_PX, ANTIALIAS)
		draw_polyline(Painter.to_pixels(_centre, camera, MAX_DRAW_SEGMENTS), CENTRE, 1.0, ANTIALIAS)
		DirectionPainter.draw_arrows(self, camera, _centre, ANTIALIAS)
		if not _draws_start():
			draw_line(left[0], right[0], START, LINE_PX * 2.0, ANTIALIAS)
		for end in _ends:
			Painter.draw_add_button(self, _add_button_at(end), ADD_RADIUS_PX, ADD_ARM_PX, LINE_PX, ADD_BUTTON, ADD_SIGN)
	_draw_overlays()
	var font := ThemeDB.fallback_font
	draw_string(font, Vector2(HINT_INSET_PX, size.y - HINT_INSET_PX), HINT_TEXT, HORIZONTAL_ALIGNMENT_LEFT, size.x - HINT_INSET_PX * 2.0, HINT_FONT_PX, HINT)
