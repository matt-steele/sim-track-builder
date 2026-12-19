## The schematic with the pit lane on top (T-039): the lane as a band with its edges,
## the parked spot of each pit box, the speed limiter's start and end, and a tick at each
## body element's start. While pit editing is on it also draws the lane's handles: the
## entry and exit merges, the body's start and the blend points. A left press on a handle
## claims the drag (so it moves the handle instead of panning the map); a click while
## adding a blend point reports where. The view only reports what the user did; the pit
## panel makes the edits.
extends "res://ui/runoff_view.gd"

## A handle was pressed (to select it); `id` is its handle id, such as `entry` or `exit/n1`.
signal pit_handle_picked(id: String)
## Handle `id` was dragged to map position `at`, metres.
signal pit_handle_moved(id: String, at: Vector2)
## The map was clicked at map position `at` while a blend point is being added.
signal pit_tapped(at: Vector2)


## Colours of the lane, its edges (amber when export would refuse it), boxes and limiter.
const PIT_LANE := Color(0.28, 0.32, 0.42)
const PIT_LANE_EDGE := Color(0.75, 0.8, 0.9)
const PIT_LANE_EDGE_WARNING := Color(1.0, 0.7, 0.2)
const PIT_LANE_CENTRE := Color(0.75, 0.8, 0.9, 0.35)
const PIT_BOX := Color(0.95, 0.95, 1.0)
const PIT_LIMITER := Color(0.95, 0.3, 0.3)
const PIT_ELEMENT_TICK := Color(1, 1, 1, 0.5)
## Colours of each kind of handle; the merges differ by end.
const PIT_HANDLE_COLOURS := {
	"entry": Color(0.3, 0.75, 1.0),
	"exit": Color(0.4, 0.9, 0.5),
	"body": Color(0.95, 0.95, 1.0),
	"area": Color(0.95, 0.55, 0.9),
	"blend": Color(1.0, 0.8, 0.25),
}
const PIT_HANDLE_OUTLINE := Color(0.08, 0.09, 0.1)
const PIT_SELECTED_RING := Color(0.25, 0.55, 0.95)
## Line widths of the lane's edges, the limiter and the element ticks, pixels.
const PIT_LANE_EDGE_PX := 1.5
const PIT_LIMITER_PX := 3.0
const PIT_TICK_PX := 1.0
## Radius of a box marker, pixels.
const PIT_BOX_RADIUS_PX := 2.5
## Outline width of a box's rectangle (the box at its real size), pixels.
const PIT_BOX_OUTLINE_PX := 1.0
## Fill of a box's rectangle: the box colour, mostly transparent.
const PIT_BOX_FILL_ALPHA := 0.18
## Radius of a merge or body handle, of a blend point, the outline width and the ring gap, pixels.
const PIT_HANDLE_RADIUS_PX := 7.0
const PIT_BLEND_RADIUS_PX := 5.0
const PIT_OUTLINE_PX := 1.5
const PIT_RING_GAP_PX := 3.0
## How close a press must be to a handle to pick it, pixels.
const PIT_PICK_RADIUS_PX := 10.0

## The built lane as given by TrackSession.pit_view(): empty without a pit lane.
var _pit := {}
## The lane's handles as given by TrackSession.pit_handles().
var _pit_handles: Array = []
## Whether the handles are shown and can be dragged, set by the editor from the pit panel.
var pit_editing := false
## The selected handle's id, or empty; and whether the next click adds a blend point.
var pit_selected := ""
var pit_adding := false
## The handle being dragged, or empty.
var _pit_drag_id := ""


## Shows the layout and its pit lane.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_pit = track_session.pit_view()
	_pit_handles = track_session.pit_handles()


## True when there is a built pit lane to draw.
func has_pit_shape() -> bool:
	return _pit.has("centre")


## The id of the pit handle under `pixel`, or empty when none is (or pit editing is off).
func pit_handle_under(pixel: Vector2) -> String:
	if not pit_editing or session == null:
		return ""
	return session.pit_handle_at(camera.to_map(pixel), PIT_PICK_RADIUS_PX / camera.scale)


## A click adds a blend point while adding; otherwise it picks an element as usual.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if pit_adding:
		pit_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_pit_drag(event):
		super._gui_input(event)


## Handles a press on a pit handle, the drag that follows and its release. Returns true if used.
func _handle_pit_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_pit_drag_id = pit_handle_under(button.position)
			if _pit_drag_id != "":
				pit_handle_picked.emit(_pit_drag_id)
			return _pit_drag_id != ""
		var was_dragging := _pit_drag_id != ""
		_pit_drag_id = ""
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _pit_drag_id != "":
		pit_handle_moved.emit(_pit_drag_id, camera.to_map(motion.position))
		return true
	return false


## The fill colour of a handle: by end for the merges, else by kind.
static func handle_colour(handle: Dictionary) -> Color:
	var key: String = handle["id"] if handle["kind"] == "merge" else handle["kind"]
	return PIT_HANDLE_COLOURS.get(key, PIT_HANDLE_COLOURS["blend"])


## The drawn radius of a handle: blend points are smaller.
static func handle_radius(handle: Dictionary) -> float:
	return PIT_BLEND_RADIUS_PX if handle["kind"] == "blend" else PIT_HANDLE_RADIUS_PX


func _draw_overlays() -> void:
	super._draw_overlays()
	if not has_pit_shape() or not layer_drawn(MapLayers.PIT_LANE, pit_editing):
		return
	_draw_lane()
	if pit_editing:
		for handle: Dictionary in _pit_handles:
			_draw_handle(handle)


## Draws the lane band, its edges and centre, element ticks, limiter lines and boxes.
func _draw_lane() -> void:
	var left := Painter.to_pixels(_pit["left"], camera, MAX_DRAW_SEGMENTS)
	var right := Painter.to_pixels(_pit["right"], camera, MAX_DRAW_SEGMENTS)
	if left.size() < 2:
		return
	Painter.fill_band(self, left, right, PIT_LANE)
	var edge := PIT_LANE_EDGE if _pit["can_export"] else PIT_LANE_EDGE_WARNING
	draw_polyline(left, edge, PIT_LANE_EDGE_PX, ANTIALIAS)
	draw_polyline(right, edge, PIT_LANE_EDGE_PX, ANTIALIAS)
	draw_polyline(Painter.to_pixels(_pit["centre"], camera, MAX_DRAW_SEGMENTS), PIT_LANE_CENTRE, PIT_TICK_PX, ANTIALIAS)
	for line: PackedVector2Array in _pit["element_starts"]:
		draw_line(camera.to_view(line[0]), camera.to_view(line[1]), PIT_ELEMENT_TICK, PIT_TICK_PX, ANTIALIAS)
	for line: PackedVector2Array in _pit["limiter"]:
		draw_line(camera.to_view(line[0]), camera.to_view(line[1]), PIT_LIMITER, PIT_LIMITER_PX, ANTIALIAS)
	# Each box as its real rectangle (T-280), so a size or spacing change shows overlap.
	for rect: PackedVector2Array in _pit["box_rects"]:
		var corners := PackedVector2Array()
		for corner: Vector2 in rect:
			corners.append(camera.to_view(corner))
		draw_colored_polygon(corners, Color(PIT_BOX, PIT_BOX_FILL_ALPHA))
		corners.append(corners[0])
		draw_polyline(corners, PIT_BOX, PIT_BOX_OUTLINE_PX, ANTIALIAS)
	for spot: Vector2 in _pit["boxes"]:
		draw_circle(camera.to_view(spot), PIT_BOX_RADIUS_PX, PIT_BOX, true, -1.0, ANTIALIAS)


## Draws one handle: a filled dot with an outline, and a ring when selected.
func _draw_handle(handle: Dictionary) -> void:
	var at := camera.to_view(handle["at"])
	var radius := handle_radius(handle)
	draw_circle(at, radius + PIT_OUTLINE_PX, PIT_HANDLE_OUTLINE, true, -1.0, ANTIALIAS)
	draw_circle(at, radius, handle_colour(handle), true, -1.0, ANTIALIAS)
	if handle["id"] == pit_selected:
		draw_arc(at, radius + PIT_RING_GAP_PX, 0.0, TAU, 24, PIT_SELECTED_RING, PIT_OUTLINE_PX * 2.0, ANTIALIAS)
