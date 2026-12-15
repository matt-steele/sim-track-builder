## The Elevation view (T-052, VIZ-13): the lap seen side-on, distance along the
## bottom and height up the side, with the road's left edge, centre and right edge,
## the elements as a band underneath, and the start line. Elevation points can be
## edited here directly: drag a knob up or down to set its height (a split point
## has a knob per edge and one that moves both), drag the arrow under the plot to
## slide it along the lap, double-click (or click while adding) to add one. Every
## edit goes through TrackSession, so undo, saving and live export work as in 3D.
## Wheel or pinch zooms along the lap, dragging the background or a sideways
## scroll pans, F shows the whole lap.
extends Control

const SideScale := preload("res://ui/elevation/side_scale.gd")
const SideKnobs := preload("res://ui/elevation/side_knobs.gd")
const SidePainter := preload("res://ui/elevation/side_painter.gd")
const ElementList := preload("res://ui/element_list.gd")

## An elevation point's handle was pressed.
signal point_picked(id: String)
## A click added elevation point `id`.
signal point_added(id: String)
## A drag changed an elevation point; the editor should refresh and save.
signal point_edited
## An element's band was clicked.
signal element_picked(index: int)

## Height samples along the lap: enough for a smooth line on a wide window.
const SAMPLES := 600
## Drags snap heights to this many metres and distances to this many.
const HEIGHT_SNAP_M := 0.1
const DISTANCE_SNAP_M := 0.5
## Zoom per wheel notch, and pixels panned per unit of trackpad scroll.
const WHEEL_ZOOM := 1.2
const SCROLL_PAN_PX := 8.0

var axes := SideScale.new()
## Whether the next click on the plot adds a point (the Elevation card's Add point).
var adding := false
## The selected elevation point's id, or empty.
var selected_point := ""
var _session: TrackSession
## What the painter draws (see SidePainter.draw).
var _data := {"section": PackedVector4Array(), "spans": PackedVector3Array(), "points": [], "labels": PackedStringArray(), "start_s": -1.0, "selected_element": -1, "selected_point": ""}
## The grabbed handle (`{id, part, offset}`, offset from the mouse in metres), or empty.
var _grab := {}
var _moved := false
## Where a background press started, for panning, or null.
var _pan_from: Variant = null
## Whether the whole lap is showing (so a resize or a new length keeps it fitted).
var _fitted := true
## Whether the track changed while hidden, so the view re-reads it when shown.
var _dirty := false


func _init() -> void:
	focus_mode = Control.FOCUS_CLICK
	clip_contents = true
	mouse_filter = Control.MOUSE_FILTER_STOP


## Reads the track from `session`, keeping the zoom unless the whole lap was showing.
## While hidden it only remembers the session and reads it when next shown.
func show_session(session: TrackSession) -> void:
	_session = session
	_dirty = not is_visible_in_tree()
	if not _dirty:
		reload(_grab.is_empty())


## Re-reads the section, points and selection; `refit_heights` fits the height axis
## (left off while dragging, so the scale does not run away from the mouse).
func reload(refit_heights: bool) -> void:
	if _session == null:
		return
	var section: PackedVector4Array = _session.elevation_section(SAMPLES)
	_data["section"] = section
	_data["spans"] = _session.element_spans()
	_data["points"] = _session.elevation_points()
	_data["labels"] = _labels()
	_data["start_s"] = _session.start_line_s()
	_data["selected_element"] = _session.selected()
	_data["selected_point"] = selected_point
	var length := section[section.size() - 1].x if section.size() > 1 else 0.0
	if _fitted or not is_equal_approx(length, axes.length_m):
		_fit_length(length)
	if refit_heights:
		axes.fit_heights(_heights(section))
	queue_redraw()


## "1 Straight", "2 Corner", ... for the element band.
func _labels() -> PackedStringArray:
	var out := PackedStringArray()
	for i in _session.element_count():
		out.append("%d %s" % [i + 1, ElementList.kind_label(_session.kind_name(i))])
	return out


## Every height in `section` (both edges and the centre).
static func _heights(section: PackedVector4Array) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	for p in section:
		out.append_array([p.y, p.z, p.w])
	return out


## Shows the whole lap.
func fit() -> void:
	_fit_length(axes.length_m)
	queue_redraw()


func _fit_length(length: float) -> void:
	axes.size = size
	axes.fit_length(length)
	_fitted = true


func _notification(what: int) -> void:
	if what == NOTIFICATION_VISIBILITY_CHANGED and _dirty and is_visible_in_tree():
		_dirty = false
		reload(true)
	if what == NOTIFICATION_RESIZED:
		axes.size = size
		if _fitted:
			axes.fit_length(axes.length_m)
		queue_redraw()


func _draw() -> void:
	SidePainter.draw(self, axes, _data)


func _gui_input(event: InputEvent) -> void:
	if handle_input(event):
		accept_event()


## Routes one input event; returns true if it was used.
func handle_input(event: InputEvent) -> bool:
	if event is InputEventMouseButton:
		return _on_button(event)
	if event is InputEventMouseMotion:
		return _on_motion(event)
	if event is InputEventPanGesture:
		pan(-event.delta.x * SCROLL_PAN_PX)
		return true
	if event is InputEventMagnifyGesture:
		zoom_at(event.position.x, event.factor)
		return true
	if event is InputEventKey and event.pressed and event.keycode == KEY_F:
		fit()
		return true
	return false


## Wheel zooms; a left press grabs a handle, picks an element or starts a pan; a
## release ends a drag, or adds a point; a double-click adds one.
func _on_button(button: InputEventMouseButton) -> bool:
	match button.button_index:
		MOUSE_BUTTON_WHEEL_UP:
			zoom_at(button.position.x, WHEEL_ZOOM)
		MOUSE_BUTTON_WHEEL_DOWN:
			zoom_at(button.position.x, 1.0 / WHEEL_ZOOM)
		MOUSE_BUTTON_LEFT:
			if button.double_click and _on_empty_plot(button.position):
				return add_at(button.position.x) != ""
			return press(button.position) if button.pressed else release(button.position)
		_:
			return false
	return true


## A left press at `pixel`: grab a handle, else pick an element band, else start panning.
func press(pixel: Vector2) -> bool:
	var handle := SideKnobs.handle_at(pixel, _data["points"], axes)
	if not handle.is_empty():
		var value := axes.s_at(pixel.x) if handle["part"] == SideKnobs.PART_SLIDE else axes.h_at(pixel.y)
		var start: float = _point_s(handle["id"]) if handle["part"] == SideKnobs.PART_SLIDE else handle["height_m"]
		_grab = {"id": handle["id"], "part": handle["part"], "offset": start - value}
		selected_point = handle["id"]
		point_picked.emit(handle["id"])
		return true
	var span := SideKnobs.span_at(pixel, _data["spans"], axes)
	if span >= 0:
		element_picked.emit(span)
		return true
	_pan_from = pixel
	return true


## A left release: ends a drag (reporting it if it changed the track), else a click
## that did not pan adds a point while adding.
func release(pixel: Vector2) -> bool:
	if not _grab.is_empty():
		_grab = {}
		reload(true)
		if _moved:
			_moved = false
			point_edited.emit()
		return true
	var was_click: bool = _pan_from != null and (_pan_from as Vector2).is_equal_approx(pixel)
	_pan_from = null
	if was_click and adding and axes.plot_rect().has_point(pixel):
		add_at(pixel.x)
	return true


## Mouse motion: drags the grabbed handle, or pans while the background is held.
func _on_motion(motion: InputEventMouseMotion) -> bool:
	if not _grab.is_empty():
		return drag_to(motion.position)
	if _pan_from != null:
		pan(motion.relative.x)
		_pan_from = Vector2.INF
		return true
	return false


## Moves the grabbed handle to follow the mouse at `pixel`; returns whether the track changed.
func drag_to(pixel: Vector2) -> bool:
	if _grab.is_empty() or _session == null:
		return false
	var error: String
	if _grab["part"] == SideKnobs.PART_SLIDE:
		var s := snappedf(axes.s_at(pixel.x) + _grab["offset"], DISTANCE_SNAP_M)
		error = _session.slide_elevation_to_s(_grab["id"], s)
	else:
		var h := snappedf(axes.h_at(pixel.y) + _grab["offset"], HEIGHT_SNAP_M)
		error = _session.set_elevation_height(_grab["id"], _grab["part"], h)
	if error != "":
		return false
	_moved = true
	reload(false)
	return true


## Adds a point at pixel column `x` at the road's current height; returns its id or "".
func add_at(x: float) -> String:
	if _session == null:
		return ""
	var id: String = _session.add_elevation_at_s(_session.lap_distance(axes.s_at(x)))
	if id != "":
		selected_point = id
		point_added.emit(id)
	return id


## Zooms along the lap by `factor` about pixel column `x`.
func zoom_at(x: float, factor: float) -> void:
	axes.zoom_at(x, factor)
	_fitted = false
	queue_redraw()


## Pans along the lap by `pixels`.
func pan(pixels: float) -> void:
	axes.pan(pixels)
	_fitted = false
	queue_redraw()


## Whether `pixel` is inside the plot and on no handle.
func _on_empty_plot(pixel: Vector2) -> bool:
	return axes.plot_rect().has_point(pixel) and SideKnobs.handle_at(pixel, _data["points"], axes).is_empty()


## The plan distance of point `id`, metres (0 if it is gone).
func _point_s(id: String) -> float:
	for p: Dictionary in _data["points"]:
		if p["id"] == id:
			return p["s"]
	return 0.0
