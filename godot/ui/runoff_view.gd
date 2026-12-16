## The schematic with drivable off-track areas (ground model G 4/5): each area filled
## in its surface's colour under the road, stacked bottom to top. While area editing is
## on it also draws each area's boundary curve and its handles: square anchors on the
## road edge and round boundary points, with a point's height offset beside it. A left
## press on a handle claims the drag (so it moves the handle instead of panning); a
## click on an area selects it; a click while adding reports where. The view only
## reports what the user did; the drivable areas panel makes the edits.
extends "res://ui/track_view.gd"

## A handle was pressed (to select it); `id` is its handle id, such as `a1/start` or `a1/0`.
signal runoff_handle_picked(id: String)
## Handle `id` was dragged to map position `at`, metres.
signal runoff_handle_moved(id: String, at: Vector2)
## An area's fill was clicked while editing; `id` is the area's id.
signal runoff_area_picked(id: String)
## The map was clicked at map position `at` while an area or point is being added.
signal runoff_tapped(at: Vector2)

## Fill colours by surface save name, as in the design mockup.
const AREA_SURFACE_COLOURS := {
	"asphalt": Color("5b616c"),
	"gravel": Color("b89a6a"),
	"grass": Color("3f6b3a"),
	"sand": Color("d8c48e"),
}
## Fill opacity, so the grid shows through faintly.
const AREA_FILL_ALPHA := 0.9
## Colours of the boundary curves (the selected area's brighter), a broken area's knot
## line, the handles and the selection ring.
const AREA_BOUNDARY := Color(0.87, 0.9, 0.93, 0.6)
const AREA_BOUNDARY_SELECTED := Color(1, 1, 1)
const AREA_BROKEN := Color(1.0, 0.55, 0.5)
const AREA_POINT_FILL := Color(0.87, 0.9, 0.93)
const AREA_ANCHOR_FILL := Color(0.08, 0.09, 0.11)
const AREA_HANDLE_OUTLINE := Color(0.06, 0.07, 0.1)
const AREA_SELECTED_FILL := Color(0.3, 0.55, 1.0)
const AREA_LABEL := Color(0.87, 0.9, 0.93)
## Line widths of a boundary and of the selected area's boundary, pixels.
const AREA_BOUNDARY_PX := 1.4
const AREA_BOUNDARY_SELECTED_PX := 2.4
## Radius of a boundary point and half the size of an anchor square, pixels.
const AREA_POINT_RADIUS_PX := 6.0
const AREA_ANCHOR_HALF_PX := 6.0
## Outline width round handles, pixels.
const AREA_HANDLE_OUTLINE_PX := 2.0
## How close a press must be to a handle to pick it, pixels.
const RUNOFF_PICK_RADIUS_PX := 10.0
## Precision of a point's height label, metres.
const AREA_HEIGHT_LABEL_STEP_M := 0.1
## Offset of a point's height label from the point, pixels, and its font size.
const AREA_LABEL_OFFSET := Vector2(10, -8)
const AREA_LABEL_FONT_PX := 11
## Colour, line width and dot radius (pixels) of the curve being drawn.
const AREA_CURVE_COLOUR := Color(1.0, 0.85, 0.3)
const AREA_CURVE_PX := 2.0
const AREA_CURVE_DOT_PX := 4.0
## Handle kinds as TrackSession.runoff_handles() names them.
const AREA_KIND_ANCHOR := "anchor"

## The areas as given by TrackSession.runoff_views(), bottom of the stack first.
var _areas: Array = []
## The handles as given by TrackSession.runoff_handles().
var _runoff_handles: Array = []
## Whether the boundaries and handles are shown and can be dragged, set from the panel.
var runoff_editing := false
## The selected area's id and handle id (either may be empty), and whether the next click adds.
var runoff_area := ""
var runoff_selected := ""
var runoff_adding := false
## The curve being drawn (map metres), shown as a line with a dot at each click.
var runoff_curve := PackedVector2Array()
## The handle being dragged, or empty.
var _runoff_drag_id := ""


## Shows the layout and its drivable areas.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_areas = track_session.runoff_views()
	_runoff_handles = track_session.runoff_handles()


## The id of the area handle under `pixel`, or empty when none is (or editing is off).
func runoff_handle_under(pixel: Vector2) -> String:
	if not runoff_editing or session == null:
		return ""
	var id: String = session.runoff_handle_at(camera.to_map(pixel), RUNOFF_PICK_RADIUS_PX / camera.scale)
	return id if handle_shown(id) else ""


## Whether handle `id` is drawn and can be picked: only the selected area's handles are,
## so an area's boundary points do not bury the map (U-15). Empty ids never are.
func handle_shown(id: String) -> bool:
	return id != "" and area_of(id) == runoff_area


## The id of the topmost area whose fill is under `pixel`, or empty.
func runoff_area_under(pixel: Vector2) -> String:
	var at := camera.to_map(pixel)
	for i in range(_areas.size() - 1, -1, -1):
		var ring: PackedVector2Array = _areas[i]["ring"]
		if ring.size() >= 3 and Geometry2D.is_point_in_polygon(at, ring):
			return _areas[i]["id"]
	return ""


## A click adds while adding; selects an area while editing; otherwise acts as usual.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if runoff_editing and runoff_adding:
		runoff_tapped.emit(camera.to_map(pixel))
		return
	var area := runoff_area_under(pixel) if runoff_editing else ""
	if area != "":
		runoff_area_picked.emit(area)
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_runoff_drag(event):
		super._gui_input(event)


## Handles a press on an area handle, the drag that follows and its release. Returns true if used.
func _handle_runoff_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_runoff_drag_id = runoff_handle_under(button.position)
			if _runoff_drag_id != "":
				runoff_handle_picked.emit(_runoff_drag_id)
			return _runoff_drag_id != ""
		var was_dragging := _runoff_drag_id != ""
		_runoff_drag_id = ""
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _runoff_drag_id != "":
		runoff_handle_moved.emit(_runoff_drag_id, camera.to_map(motion.position))
		return true
	return false


## The fill colour of a surface by its save name.
static func surface_colour(surface: String) -> Color:
	var colour: Color = AREA_SURFACE_COLOURS.get(surface, AREA_SURFACE_COLOURS["grass"])
	colour.a = AREA_FILL_ALPHA
	return colour


## The area id a handle id belongs to (`a1` for `a1/0`).
static func area_of(handle_id: String) -> String:
	return handle_id.get_slice("/", 0)


## The label shown beside a point raised or lowered by `offset_m`, empty for none. The value
## is snapped (halves round up) before formatting, because the C formatter rounds exact
## halves differently on Windows and Linux.
static func height_label(offset_m: float) -> String:
	if is_zero_approx(offset_m):
		return ""
	return "%+.1f m" % snappedf(offset_m, AREA_HEIGHT_LABEL_STEP_M)


## Fills every area under the road, bottom of the stack first.
func _draw_underlays() -> void:
	super._draw_underlays()
	if not layer_drawn(MapLayers.AREAS, runoff_editing):
		return
	for area: Dictionary in _areas:
		_fill_area(area["ring"], surface_colour(area["surface"]))


## Fills one closed ring; a ring that will not triangulate is left out.
func _fill_area(ring: PackedVector2Array, colour: Color) -> void:
	if ring.size() < 3:
		return
	var pixels := Painter.to_pixels(ring, camera, MAX_DRAW_SEGMENTS)
	var indices := Geometry2D.triangulate_polygon(pixels)
	if indices.is_empty():
		return
	var colours := PackedColorArray()
	colours.resize(pixels.size())
	colours.fill(colour)
	RenderingServer.canvas_item_add_triangle_array(get_canvas_item(), indices, pixels, colours)


func _draw_overlays() -> void:
	super._draw_overlays()
	if not runoff_editing:
		return
	_draw_drawn_curve()
	for area: Dictionary in _areas:
		_draw_area_boundary(area)
	for handle: Dictionary in _runoff_handles:
		if handle_shown(handle["id"]):
			_draw_area_handle(handle)


## Draws the curve being drawn: a line through the clicks and a dot at each.
func _draw_drawn_curve() -> void:
	if runoff_curve.is_empty():
		return
	var pixels := Painter.to_pixels(runoff_curve, camera, MAX_DRAW_SEGMENTS)
	if pixels.size() >= 2:
		draw_polyline(pixels, AREA_CURVE_COLOUR, AREA_CURVE_PX, ANTIALIAS)
	for pixel in pixels:
		draw_circle(pixel, AREA_CURVE_DOT_PX, AREA_CURVE_COLOUR, true, -1.0, ANTIALIAS)


## Draws an area's boundary curve; a broken area shows the straight line through its knots.
func _draw_area_boundary(area: Dictionary) -> void:
	var selected: bool = area["id"] == runoff_area
	var width := AREA_BOUNDARY_SELECTED_PX if selected else AREA_BOUNDARY_PX
	var outer: PackedVector2Array = area["outer"]
	if outer.size() >= 2:
		draw_polyline(Painter.to_pixels(outer, camera, MAX_DRAW_SEGMENTS), AREA_BOUNDARY_SELECTED if selected else AREA_BOUNDARY, width, ANTIALIAS)
	elif area["knots"].size() >= 2:
		draw_polyline(Painter.to_pixels(area["knots"], camera, MAX_DRAW_SEGMENTS), AREA_BROKEN, width, ANTIALIAS)


## Draws one handle: a square for an anchor, a dot for a point, filled blue when selected.
func _draw_area_handle(handle: Dictionary) -> void:
	var at := camera.to_view(handle["at"])
	var selected: bool = handle["id"] == runoff_selected
	if handle["kind"] == AREA_KIND_ANCHOR:
		var half := Vector2(AREA_ANCHOR_HALF_PX, AREA_ANCHOR_HALF_PX)
		draw_rect(Rect2(at - half, half * 2.0), AREA_SELECTED_FILL if selected else AREA_ANCHOR_FILL)
		draw_rect(Rect2(at - half, half * 2.0), AREA_SELECTED_FILL, false, AREA_HANDLE_OUTLINE_PX)
		return
	draw_circle(at, AREA_POINT_RADIUS_PX + AREA_HANDLE_OUTLINE_PX, AREA_HANDLE_OUTLINE, true, -1.0, ANTIALIAS)
	draw_circle(at, AREA_POINT_RADIUS_PX, AREA_SELECTED_FILL if selected else AREA_POINT_FILL, true, -1.0, ANTIALIAS)
	var text := height_label(handle["height_offset_m"])
	if text != "":
		draw_string(ThemeDB.fallback_font, at + AREA_LABEL_OFFSET, text, HORIZONTAL_ALIGNMENT_LEFT, -1, AREA_LABEL_FONT_PX, AREA_LABEL)
