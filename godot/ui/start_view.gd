## The schematic with the start/finish on top (T-073): the checkered start line, the grid
## slots marked like a real grid, and a badge counting the grid spots and pit boxes that
## fit. On a start/finish straight the user chose, a left press near the start line claims
## the drag, so it slides the line along the straight instead of panning the map. The view
## only reports where the line was dragged; the editor makes the edit.
extends "res://ui/pit_view.gd"

## The start line was dragged to map position `at`, metres.
signal start_line_moved(at: Vector2)

const StartPainter := preload("res://ui/start_painter.gd")

## How close a press must be to the start line to grab it, pixels.
const START_PICK_PX := 10.0

## The start/finish as given by TrackSession.start_view(): empty when there is none.
var _start := {}
## Whether the start line is being dragged.
var _dragging_start := false


## Shows the layout and its start/finish.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_start = track_session.start_view()


## True while there is a start/finish to draw, which replaces the plain layout-start line.
func _draws_start() -> bool:
	return not _start.is_empty()


## Whether `pixel` is close enough to the start line to drag it (only on a chosen straight).
func start_line_under(pixel: Vector2) -> bool:
	if _start.is_empty() or not _start["chosen"]:
		return false
	var a := camera.to_view(_start["left"])
	var b := camera.to_view(_start["right"])
	return Geometry2D.get_closest_point_to_segment(pixel, a, b).distance_to(pixel) <= START_PICK_PX


func _gui_input(event: InputEvent) -> void:
	if not _handle_start_drag(event):
		super._gui_input(event)


## Handles a press on the start line, the drag that follows and its release. Returns true if used.
func _handle_start_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_dragging_start = start_line_under(button.position)
			return _dragging_start
		var was_dragging := _dragging_start
		_dragging_start = false
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _dragging_start:
		start_line_moved.emit(camera.to_map(motion.position))
		return true
	return false


func _draw_overlays() -> void:
	super._draw_overlays()
	if not _start.is_empty():
		StartPainter.draw_start(self, camera, _start, ANTIALIAS)
