## The schematic with the start/finish and the racing line on top (LINE-3, LINE-5): draws the line the AI
## drives and, while line editing is on, its entry, apex and exit points. A left press
## on a point claims the drag (so it moves the point instead of panning the map); a
## click on the road while adding a point reports where. The view only reports what the
## user did; the line panel makes the edits.
extends "res://ui/start_view.gd"

## A point was pressed (to select it); `id` is the point's id.
signal line_point_picked(id: String)
## Point `id` was dragged to map position `at`, metres.
signal line_point_moved(id: String, at: Vector2)
## The road was clicked at map position `at` while a point is being added.
signal line_tapped(at: Vector2)

## Colours of the racing line and of each kind of point.
const RACING_LINE := Color(0.95, 0.35, 0.3)
const KIND_COLOURS := {
	"entry": Color(0.3, 0.75, 1.0),
	"apex": Color(1.0, 0.8, 0.25),
	"exit": Color(0.4, 0.9, 0.5),
	"point": Color(0.85, 0.85, 0.9),
}
const POINT_OUTLINE := Color(0.08, 0.09, 0.1)
const EDITED_RING := Color(1, 1, 1)
const SELECTED_RING := Color(0.25, 0.55, 0.95)
## Width of the racing line, pixels.
const RACING_LINE_PX := 2.0
## Radius of a point, its outline width, and the gap to its edited or selected ring, pixels.
const POINT_RADIUS_PX := 6.0
const OUTLINE_PX := 1.5
const RING_GAP_PX := 3.0
## How close a press must be to a point to pick it, pixels.
const PICK_RADIUS_PX := 10.0

## Map points along the racing line, and its points as given by TrackSession.line_handles().
var _line := PackedVector2Array()
var _points: Array = []
## Whether the points are shown and can be dragged, set by the editor from the line panel.
var line_editing := false
## The selected point's id, or empty; and whether the next road click adds a point.
var line_selected := ""
var line_adding := false
## The point being dragged, or empty.
var _drag_id := ""


## Shows the layout and its racing line.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_line = track_session.line_points()
	_points = track_session.line_handles()


## Map metres covered by `pixels` at the current zoom.
func metres(pixels: float) -> float:
	return pixels / camera.scale


## The id of the point under `pixel`, or empty when none is (or editing is off).
func point_under(pixel: Vector2) -> String:
	if not line_editing or session == null:
		return ""
	return session.line_handle_at(camera.to_map(pixel), metres(PICK_RADIUS_PX))


## A click on the road adds a point while adding; otherwise it picks an element as usual.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if line_adding:
		line_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_point_drag(event):
		super._gui_input(event)


## Handles a press on a point, the drag that follows and its release. Returns true if used.
func _handle_point_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_drag_id = point_under(button.position)
			if _drag_id != "":
				line_point_picked.emit(_drag_id)
			return _drag_id != ""
		var was_dragging := _drag_id != ""
		_drag_id = ""
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _drag_id != "":
		line_point_moved.emit(_drag_id, camera.to_map(motion.position))
		return true
	return false


## The fill colour of a point of `kind`.
static func kind_colour(kind: String) -> Color:
	return KIND_COLOURS.get(kind, KIND_COLOURS["point"])


func _draw_overlays() -> void:
	super._draw_overlays()
	if _line.size() >= 2 and layer_drawn(MapLayers.RACING_LINE, line_editing):
		draw_polyline(Painter.to_pixels(_line, camera, MAX_DRAW_SEGMENTS), RACING_LINE, RACING_LINE_PX, ANTIALIAS)
	if not line_editing:
		return
	for point: Dictionary in _points:
		_draw_point(point)


## Draws one point: a filled dot, with a ring when edited and a wider one when selected.
func _draw_point(point: Dictionary) -> void:
	var at := camera.to_view(point["at"])
	draw_circle(at, POINT_RADIUS_PX + OUTLINE_PX, POINT_OUTLINE, true, -1.0, ANTIALIAS)
	draw_circle(at, POINT_RADIUS_PX, kind_colour(point["kind"]), true, -1.0, ANTIALIAS)
	if point["edited"] or point["added"]:
		draw_arc(at, POINT_RADIUS_PX + RING_GAP_PX, 0.0, TAU, 24, EDITED_RING, OUTLINE_PX, ANTIALIAS)
	if point["id"] == line_selected:
		draw_arc(at, POINT_RADIUS_PX + RING_GAP_PX * 2.0, 0.0, TAU, 24, SELECTED_RING, OUTLINE_PX * 2.0, ANTIALIAS)
