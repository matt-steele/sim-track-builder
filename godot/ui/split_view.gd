## The map with a split marker on it (U-06): while a straight is being split, a dashed
## line crosses the road where the cut will be, with a handle at each end. A left press
## on the marker claims the drag, so it slides along the straight instead of panning
## the map. The view only reports where it was dragged; the Elements list edits.
extends "res://ui/grid_view.gd"

## The marker was dragged to map position `at`, metres.
signal split_moved(at: Vector2)

## Colours and sizes: the marker, its handles' fill, line width, dash length, handle
## radius and how close a press must be to grab it, pixels.
const SPLIT_COLOUR := Color(0.95, 0.35, 0.55)
const SPLIT_HANDLE_FILL := Color(0.12, 0.14, 0.18)
const SPLIT_LINE_PX := 3.0
const SPLIT_DASH_PX := 8.0
const SPLIT_HANDLE_PX := 6.0
const SPLIT_PICK_PX := 12.0

## The marker as TrackSession.split_marker() gives it: `{left, right}`, or empty.
var _split := {}
## Whether the marker is being dragged.
var _dragging_split := false


## Shows the marker `marker` (`{left, right}` map points), or none when empty.
func set_split_marker(marker: Dictionary) -> void:
	_split = marker
	queue_redraw()


## Whether `pixel` is close enough to the marker to grab it.
func split_marker_under(pixel: Vector2) -> bool:
	if _split.is_empty():
		return false
	var a := camera.to_view(_split["left"])
	var b := camera.to_view(_split["right"])
	return Geometry2D.get_closest_point_to_segment(pixel, a, b).distance_to(pixel) <= SPLIT_PICK_PX


func _gui_input(event: InputEvent) -> void:
	if not _handle_split_drag(event):
		super._gui_input(event)


## Handles a press on the marker, the drag that follows and its release. Returns true if used.
func _handle_split_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_dragging_split = split_marker_under(button.position)
			return _dragging_split
		var was_dragging := _dragging_split
		_dragging_split = false
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _dragging_split:
		split_moved.emit(camera.to_map(motion.position))
		return true
	return false


## The marker goes over every other overlay.
func _draw_overlays() -> void:
	super._draw_overlays()
	if _split.is_empty():
		return
	var left := camera.to_view(_split["left"])
	var right := camera.to_view(_split["right"])
	draw_dashed_line(left, right, SPLIT_COLOUR, SPLIT_LINE_PX, SPLIT_DASH_PX, true, ANTIALIAS)
	for end in [left, right]:
		draw_circle(end, SPLIT_HANDLE_PX, SPLIT_HANDLE_FILL, true, -1.0, ANTIALIAS)
		draw_arc(end, SPLIT_HANDLE_PX, 0.0, TAU, 24, SPLIT_COLOUR, SPLIT_LINE_PX * 0.5, ANTIALIAS)
