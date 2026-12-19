## The map with walls on top (T-022): every wall is drawn as a thick line along its
## road-facing face, coloured by kind. While wall editing is on, each wall's ends get
## round handles; a left press on a handle claims the drag (so it slides that end
## along the road instead of panning), a press on a wall selects it, and clicks while
## adding report where. The view only reports what the user did; the Walls card edits.
extends "res://ui/curve_view.gd"

## Wall `id` was pressed (to select it).
signal wall_picked(id: String)
## Wall end `handle` (`w1/start`) was dragged to map position `at`, metres.
signal wall_handle_moved(handle: String, at: Vector2)
## The map was clicked at map position `at` while a wall is being added.
signal wall_tapped(at: Vector2)
## The map was clicked at map position `at` while a curve point is being added.
signal wall_point_tapped(at: Vector2)
## Curve point `handle` (`w1/p0`) was right-clicked, to remove it.
signal wall_point_removed(handle: String)

## Colours per kind, in TrackSession.wall_kind_names() order, and for the selection.
const WALL_COLOURS := {
	"concrete": Color(0.78, 0.78, 0.76),
	"tyreWall": Color(0.16, 0.16, 0.18),
	"armco": Color(0.62, 0.7, 0.78),
	"catchFence": Color(0.86, 0.86, 0.5),
}
const WALL_OUTLINE := Color(0.05, 0.05, 0.06, 0.8)
const WALL_SELECTED := Color(0.3, 0.55, 1.0)
const WALL_HANDLE_FILL := Color(0.12, 0.14, 0.18)
## Least drawn width of a wall, pixels, so thin fences still show when zoomed out.
const WALL_MIN_PX := 2.0
## Extra width of the outline and of a selected wall, pixels.
const WALL_OUTLINE_PX := 1.5
const WALL_SELECTED_PX := 3.0
## Handle radius, pixels, and how close a press must be to pick a handle or a wall.
const WALL_HANDLE_PX := 7.0
const WALL_PICK_PX := 10.0
## The road a dragged end follows is lit in this colour, width in pixels, with a ring
## of this radius, pixels, where the end stands on it (T-185).
const WALL_FOLLOW_COLOUR := Color(1.0, 0.8, 0.2, 0.55)
const WALL_FOLLOW_PX := 8.0
const WALL_FOLLOW_RING_PX := 11.0
## Half the size of a curve point's diamond, pixels.
const WALL_POINT_PX := 6.0
## Radius of the dots marking a wall's points while it is drawn on the map, pixels.
const WALL_DRAFT_DOT_PX := 4.0
## Where a half-placed wall starts is marked with a ring this big, pixels.
const WALL_FIRST_RING_PX := 9.0

## The walls as TrackSession.walls() gives them.
var _walls: Array = []
## Whether walls can be picked and dragged, set by the editor from the card.
var wall_editing := false
## The selected wall's id, and whether map clicks add a wall.
var wall_selected := ""
var wall_adding := false
## Whether map clicks add a curve point to the selected wall.
var wall_point_adding := false
## Whether map clicks are the points of a wall drawn on the map, and the points so far.
var wall_drawing := false
var wall_draft := PackedVector2Array()
## Where a half-placed wall starts, when there is one (map metres).
var wall_first := Vector2.ZERO
var wall_has_first := false
## The handle being dragged, or empty.
var _wall_drag := ""


## Shows the layout, its other layers and its walls.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_walls = track_session.walls()


## The handle id under `pixel`, or empty when none is (or editing is off).
func wall_handle_under(pixel: Vector2) -> String:
	if not wall_editing or session == null:
		return ""
	return session.wall_handle_at(camera.to_map(pixel), metres(WALL_PICK_PX))


## The id of the wall under `pixel`, or empty when none is (or editing is off).
func wall_under(pixel: Vector2) -> String:
	if not wall_editing or session == null:
		return ""
	return session.wall_at(camera.to_map(pixel), metres(WALL_PICK_PX))


## A click adds a wall's end while adding; otherwise as the terrain view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if wall_adding or wall_drawing:
		wall_tapped.emit(camera.to_map(pixel))
	elif wall_point_adding:
		wall_point_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_wall_drag(event):
		super._gui_input(event)


## Handles a press on a handle or a wall, a handle's drag and its release. Returns true if used.
func _handle_wall_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_RIGHT and button.pressed:
		var handle := wall_handle_under(button.position)
		if parse_point_handle(handle).is_empty():
			return false
		wall_point_removed.emit(handle)
		return true
	if button != null and button.button_index == MOUSE_BUTTON_LEFT and not wall_adding and not wall_drawing and not wall_point_adding:
		if button.pressed:
			_wall_drag = wall_handle_under(button.position)
			queue_redraw()
			var id := _wall_drag.get_slice("/", 0) if _wall_drag != "" else wall_under(button.position)
			if id != "":
				wall_picked.emit(id)
			return id != ""
		var was_dragging := _wall_drag != ""
		_wall_drag = ""
		queue_redraw()
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _wall_drag != "":
		wall_handle_moved.emit(_wall_drag, camera.to_map(motion.position))
		return true
	return false


## The wall id and point index (`{id, index}`) a handle id such as `w1/p2` names, or an empty
## dictionary for an end handle (`w1/start`) or no handle.
static func parse_point_handle(handle: String) -> Dictionary:
	var tail := handle.get_slice("/", 1)
	if handle.get_slice_count("/") != 2 or not tail.begins_with("p") or not tail.substr(1).is_valid_int():
		return {}
	return {"id": handle.get_slice("/", 0), "index": tail.substr(1).to_int()}


## The colour a wall of save name `kind` is drawn in.
static func wall_colour(kind: String) -> Color:
	return WALL_COLOURS.get(kind, Color.WHITE)


func _draw_overlays() -> void:
	super._draw_overlays()
	if layer_drawn(MapLayers.WALLS, wall_editing):
		for wall: Dictionary in _walls:
			_draw_wall(wall)
	_draw_follow()
	_draw_draft()
	if wall_adding and wall_has_first:
		draw_arc(camera.to_view(wall_first), WALL_FIRST_RING_PX, 0.0, TAU, 24, WALL_SELECTED, RING_SELECTED_PX, ANTIALIAS)


## The wall being drawn on the map as view pixels, one per point so far; empty when none is.
func draft_pixels() -> PackedVector2Array:
	var pixels := PackedVector2Array()
	if not wall_drawing:
		return pixels
	for p in wall_draft:
		pixels.append(camera.to_view(p))
	return pixels


## Draws the wall being drawn on the map: its line so far, with a dot at every point.
func _draw_draft() -> void:
	var pixels := draft_pixels()
	if pixels.size() > 1:
		draw_polyline(pixels, WALL_SELECTED, WALL_SELECTED_PX, ANTIALIAS)
	for dot in pixels:
		draw_circle(dot, WALL_DRAFT_DOT_PX, WALL_SELECTED, true, -1.0, ANTIALIAS)


## Draws one wall: its face as a thick outlined line, then its end handles while editing.
func _draw_wall(wall: Dictionary) -> void:
	var line: PackedVector2Array = wall["points"]
	if line.size() < 2:
		return
	var pixels := PackedVector2Array()
	for p in line:
		pixels.append(camera.to_view(p))
	var selected: bool = wall["id"] == wall_selected
	var width := maxf(float(wall["thickness"]) * camera.scale, WALL_MIN_PX)
	draw_polyline(pixels, WALL_SELECTED if selected else WALL_OUTLINE, width + (WALL_SELECTED_PX if selected else WALL_OUTLINE_PX), ANTIALIAS)
	draw_polyline(pixels, wall_colour(wall["kind"]), width, ANTIALIAS)
	if not wall_editing:
		return
	for point: Vector2 in wall["curve_points"]:
		_draw_wall_point(camera.to_view(point), selected)
	for end in [pixels[0], pixels[pixels.size() - 1]]:
		draw_circle(end, WALL_HANDLE_PX, WALL_SELECTED if selected else WALL_HANDLE_FILL, true, -1.0, ANTIALIAS)
		draw_arc(end, WALL_HANDLE_PX, 0.0, TAU, 24, wall_colour(wall["kind"]), RING_PX, ANTIALIAS)


## Draws one curve point as a diamond in the wall's colour, filled when its wall is selected.
func _draw_wall_point(at: Vector2, selected: bool) -> void:
	var diamond := PackedVector2Array([at + Vector2(0, -WALL_POINT_PX), at + Vector2(WALL_POINT_PX, 0), at + Vector2(0, WALL_POINT_PX), at + Vector2(-WALL_POINT_PX, 0)])
	draw_colored_polygon(diamond, WALL_SELECTED if selected else WALL_HANDLE_FILL)
	diamond.append(diamond[0])
	draw_polyline(diamond, Color.WHITE, RING_PX, ANTIALIAS)


## The followed road as view pixels, with the end's place on it as the last point, while an
## end is dragged; empty otherwise (T-185).
func follow_pixels() -> PackedVector2Array:
	var pixels := PackedVector2Array()
	if _wall_drag == "" or session == null:
		return pixels
	var follow: Dictionary = session.wall_follow(_wall_drag)
	if follow.is_empty():
		return pixels
	for p: Vector2 in follow["stretch"]:
		pixels.append(camera.to_view(p))
	pixels.append(camera.to_view(follow["anchor"]))
	return pixels


## While an end is dragged, lights the stretch of road it follows and rings where the end
## stands on it, so it is plain which road the end will slide along (T-185).
func _draw_follow() -> void:
	var pixels := follow_pixels()
	if pixels.size() < 2:
		return
	var anchor := pixels[pixels.size() - 1]
	pixels.resize(pixels.size() - 1)
	draw_polyline(pixels, WALL_FOLLOW_COLOUR, WALL_FOLLOW_PX, ANTIALIAS)
	draw_arc(anchor, WALL_FOLLOW_RING_PX, 0.0, TAU, 24, WALL_SELECTED, RING_SELECTED_PX, ANTIALIAS)
