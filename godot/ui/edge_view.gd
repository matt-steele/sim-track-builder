## The map with road edge trim points on top: while edge editing is on, each trim point
## is a diamond on its trimmed edge (blue on the left edge, orange on the right). A left
## press on a diamond claims the drag (it slides along the road and in or out from the
## edge instead of panning), a right-click on one removes it, and a click while adding
## reports where. The view only reports what the user did; the Road edges card edits.
extends "res://ui/wall_view.gd"

## The map was clicked at map position `at` while an edge point is being added.
signal edge_tapped(at: Vector2)
## Trim point `index` was dragged to map position `at`, metres.
signal edge_point_moved(index: int, at: Vector2)
## Trim point `index` was right-clicked, to remove it.
signal edge_point_removed(index: int)

## Diamond colours per side, its outline, and half its size in pixels.
const EDGE_LEFT_COLOUR := Color(0.3, 0.55, 1.0)
const EDGE_RIGHT_COLOUR := Color(0.95, 0.64, 0.29)
const EDGE_POINT_PX := 7.0
## How close a press must be to pick a diamond, pixels.
const EDGE_PICK_PX := 10.0

## The trim points as TrackSession.edge_trims() gives them.
var _edge_trims: Array = []
## Whether trim points show and can be dragged, set by the editor from the card.
var edge_editing := false
## Whether map clicks add a trim point.
var edge_adding := false
## The index of the point being dragged, or -1.
var _edge_drag := -1


## Shows the layout, its other layers and its trim points.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_edge_trims = track_session.edge_trims()


## The index of the trim point under `pixel`, or -1 when none is (or editing is off).
func edge_point_under(pixel: Vector2) -> int:
	if not edge_editing or session == null:
		return -1
	return session.edge_trim_at(camera.to_map(pixel), metres(EDGE_PICK_PX))


## A click adds a trim point while adding; otherwise as the wall view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if edge_adding:
		edge_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_edge_drag(event):
		super._gui_input(event)


## Handles a press on a diamond, its drag and release, and a right-click removing one.
## Returns true if the event was used.
func _handle_edge_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_RIGHT and button.pressed:
		var index := edge_point_under(button.position)
		if index < 0:
			return false
		edge_point_removed.emit(index)
		return true
	if button != null and button.button_index == MOUSE_BUTTON_LEFT and not edge_adding:
		if button.pressed:
			_edge_drag = edge_point_under(button.position)
			queue_redraw()
			return _edge_drag >= 0
		var was_dragging := _edge_drag >= 0
		_edge_drag = -1
		queue_redraw()
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _edge_drag >= 0:
		edge_point_moved.emit(_edge_drag, camera.to_map(motion.position))
		return true
	return false


func _draw_overlays() -> void:
	super._draw_overlays()
	if not edge_editing:
		return
	for trim: Dictionary in _edge_trims:
		var at := camera.to_view(trim["at"])
		var colour := EDGE_LEFT_COLOUR if trim["side"] == "left" else EDGE_RIGHT_COLOUR
		var diamond := PackedVector2Array([at + Vector2(0, -EDGE_POINT_PX), at + Vector2(EDGE_POINT_PX, 0), at + Vector2(0, EDGE_POINT_PX), at + Vector2(-EDGE_POINT_PX, 0)])
		draw_colored_polygon(diamond, colour)
		diamond.append(diamond[0])
		draw_polyline(diamond, Color.WHITE, RING_PX, ANTIALIAS)
