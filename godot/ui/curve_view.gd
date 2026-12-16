## The map with terrain curves on top: while terrain editing is on, each curve is drawn
## as its smooth line over a pale band as wide as the land it shapes, with a dot at each
## point (warm for a raise, cool for a sink). A left press on a dot claims the drag (so
## it moves the point instead of panning); a press on a curve's line selects the curve,
## or adds a point there when that curve is already selected; a click while drawing
## reports where. The view only reports what the user did; the Land terrain card edits.
extends "res://ui/terrain_view.gd"

## Point `index` of curve `id` was pressed (to select it).
signal curve_point_picked(id: String, index: int)
## Point `index` of curve `id` was dragged to map position `at`, metres.
signal curve_point_moved(id: String, index: int, at: Vector2)
## The selected curve's line was pressed at `at`: a point there would take `index`.
signal curve_line_tapped(id: String, index: int, at: Vector2)
## The map was clicked at map position `at` while a curve is being drawn.
signal curve_tapped(at: Vector2)

## Opacity of the falloff band and of the flat top band.
const FALLOFF_ALPHA := 0.1
const TOP_ALPHA := 0.25
## Line width and point dot radius, pixels.
const CURVE_LINE_PX := 2.0
const CURVE_DOT_PX := 6.0
## A one-point curve's line is drawn as this short stub, pixels, so its bands still show.
const LONE_POINT_STUB := Vector2(0.5, 0.0)
## How close a press must be to a curve's line to pick it, pixels.
const CURVE_LINE_PICK_PX := 8.0
## A pick that found nothing.
const NO_HIT := {"id": "", "index": -1}

## The curves as TrackSession.land_curves() gives them.
var _curves: Array = []
## The selected curve's id and point (-1 for the whole curve), and whether clicks draw.
var curve_selected := ""
var curve_point_selected := -1
var curve_drawing := false
## The point being dragged as `{id, index}`, or NO_HIT.
var _curve_drag: Dictionary = NO_HIT


## Shows the layout, its other layers and its terrain curves.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_curves = track_session.land_curves()


## The curve point under `pixel` as `{id, index}`, or NO_HIT (also while not editing).
func curve_point_under(pixel: Vector2) -> Dictionary:
	if not terrain_editing or session == null:
		return NO_HIT
	return session.land_curve_point_at(camera.to_map(pixel), metres(POINT_PICK_PX))


## The curve line under `pixel` as `{id, index}`, or NO_HIT (also while not editing).
func curve_line_under(pixel: Vector2) -> Dictionary:
	if not terrain_editing or session == null:
		return NO_HIT
	return session.land_curve_line_at(camera.to_map(pixel), metres(CURVE_LINE_PICK_PX))


## A click adds a point to the curve being drawn; otherwise as the terrain view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if curve_drawing:
		curve_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_curve_press(event):
		super._gui_input(event)


## Handles a press on a curve's point or line, the drag that follows and its release.
## While drawing, presses are left for the click that adds a point. Returns true if used.
func _handle_curve_press(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if not button.pressed:
			var was_dragging: bool = _curve_drag["id"] != ""
			_curve_drag = NO_HIT
			return was_dragging
		return not curve_drawing and _press_curve(button.position)
	var motion := event as InputEventMouseMotion
	if motion != null and _curve_drag["id"] != "":
		curve_point_moved.emit(_curve_drag["id"], _curve_drag["index"], camera.to_map(motion.position))
		return true
	return false


## A press at `pixel`: a point starts a drag; a line selects its curve or, when already
## selected, adds a point there. A terrain point under the press wins, so one lying on a
## curve can still be picked. Returns true when the press hit a curve.
func _press_curve(pixel: Vector2) -> bool:
	if terrain_under(pixel) != "":
		return false
	var point := curve_point_under(pixel)
	if point["id"] != "":
		_curve_drag = point
		curve_point_picked.emit(point["id"], point["index"])
		return true
	var line := curve_line_under(pixel)
	if line["id"] == "":
		return false
	if line["id"] == curve_selected:
		curve_line_tapped.emit(line["id"], line["index"], camera.to_map(pixel))
	else:
		curve_point_picked.emit(line["id"], -1)
	return true


## The colour of `curve`: warm when it raises the land on the whole, cool when it sinks it.
static func curve_colour(curve: Dictionary) -> Color:
	var total := 0.0
	for h: float in curve["heights"]:
		total += h
	return point_colour(total)


func _draw_overlays() -> void:
	super._draw_overlays()
	if not layer_drawn(MapLayers.TERRAIN, terrain_editing):
		return
	for curve: Dictionary in _curves:
		_draw_curve(curve, terrain_editing)


## Draws one curve: its falloff and flat top bands, its line, and (while editing) a dot
## per point. While the tool is closed only the muted line shows.
func _draw_curve(curve: Dictionary, editing: bool) -> void:
	var line := PackedVector2Array()
	for at: Vector2 in curve["line"]:
		line.append(camera.to_view(at))
	if line.is_empty():
		return
	if line.size() == 1:
		line.append(line[0] + LONE_POINT_STUB)
	var selected: bool = curve["id"] == curve_selected
	var colour := TERRAIN_SELECTED if selected else curve_colour(curve)
	if not editing:
		colour.a = MUTED_ALPHA
		draw_polyline(line, colour, RING_PX, ANTIALIAS)
		return
	var reach: float = curve["top_width"] + 2.0 * curve["falloff"]
	draw_polyline(line, Color(colour, FALLOFF_ALPHA), maxf(reach * camera.scale, CURVE_LINE_PX))
	draw_polyline(line, Color(colour, TOP_ALPHA), maxf(curve["top_width"] * camera.scale, CURVE_LINE_PX))
	draw_polyline(line, colour, RING_SELECTED_PX if selected else CURVE_LINE_PX, ANTIALIAS)
	var points: PackedVector2Array = curve["points"]
	for i in points.size():
		var centre := camera.to_view(points[i])
		var picked := selected and i == curve_point_selected
		draw_circle(centre, CURVE_DOT_PX, colour if picked else DOT_FILL, true, -1.0, ANTIALIAS)
		draw_arc(centre, CURVE_DOT_PX, 0.0, TAU, 24, colour, RING_PX, ANTIALIAS)
