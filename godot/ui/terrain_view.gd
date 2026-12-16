## The map with land terrain points on top (ground model, L 3/4): while terrain editing
## is on, each point is drawn as a dot with its number and a ring at its radius (warm for
## a hill, cool for a hollow). A left press on a dot claims the drag (so it moves the
## point instead of panning); a click while adding a point reports where. The view only
## reports what the user did; the Land terrain card edits. Imported real ground (T-058)
## is shaded under the layout (over the photo), so its valleys and ridges can be lined up.
extends "res://ui/profile_view.gd"

## Point `id` was pressed (to select it).
signal terrain_point_picked(id: String)
## Point `id` was dragged to map position `at`, metres.
signal terrain_point_moved(id: String, at: Vector2)
## The map was clicked at map position `at` while a point is being added.
signal terrain_tapped(at: Vector2)

## Colours: hills, hollows, the selected point, and the dot's label disc.
const HILL := Color(0.92, 0.66, 0.3)
const HOLLOW := Color(0.4, 0.68, 0.95)
const TERRAIN_SELECTED := Color(0.3, 0.55, 1.0)
const RING_ALPHA := 0.6
## Opacity of a point drawn while the Land terrain tool is closed, and its dot radius, pixels.
const MUTED_ALPHA := 0.45
const HINT_DOT_RADIUS_PX := 3.5
const DOT_FILL := Color(0.12, 0.14, 0.18)
## Dot radius, ring width and label size, pixels; segments per ring.
const DOT_RADIUS_PX := 9.0
const RING_PX := 1.5
const RING_SELECTED_PX := 3.0
const DOT_FONT_PX := 11
const RING_SEGMENTS := 64
## How close a press must be to a dot's centre to pick it, pixels.
const POINT_PICK_PX := 12.0

## Opacity of the imported ground's shading while points are edited, and otherwise.
const GROUND_EDIT_ALPHA := 1.0
const GROUND_MUTED_ALPHA := 0.5
## Texture coordinates of the picture's corners: north-west, north-east, south-east, south-west.
const GROUND_UVS := [Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 1)]

## The imported ground as TrackSession.imported_ground() gives it, or empty.
var _ground: Dictionary = {}
## Its shaded picture, and what it was made from, so it is rebuilt only when the grid changes.
var _ground_texture: ImageTexture
var _ground_key := ""
## The points as TrackSession.land_points() gives them.
var _terrain: Array = []
## Whether points are shown and can be dragged, set by the editor from the card.
var terrain_editing := false
## The selected point's id, and whether the next map click adds a point.
var terrain_selected := ""
var terrain_adding := false
## The point being dragged, or empty.
var _terrain_drag := ""


## Shows the layout, its other layers and its terrain points.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_terrain = track_session.land_points()
	_ground = track_session.imported_ground()
	var key := "" if _ground.is_empty() else "%s|%d|%d|%f|%f" % [_ground["source"], _ground["cols"], _ground["rows"], _ground["low"], _ground["high"]]
	if key != _ground_key:
		# A new grid (or none): drop the old texture so its memory is released.
		_ground_key = key
		_ground_texture = ground_texture(track_session.imported_ground_shade())


## The shaded picture `shade` (as TrackSession.imported_ground_shade() gives it) as a
## texture, or null for an empty one.
static func ground_texture(shade: Dictionary) -> ImageTexture:
	if shade.is_empty():
		return null
	var image := Image.create_from_data(shade["width"], shade["height"], false, Image.FORMAT_RGBA8, shade["rgba"])
	return ImageTexture.create_from_image(image)


## The id of the point under `pixel`, or empty when none is (or editing is off).
func terrain_under(pixel: Vector2) -> String:
	if not terrain_editing or session == null:
		return ""
	return session.land_point_at(camera.to_map(pixel), metres(POINT_PICK_PX))


## A click adds a point while adding; otherwise as the profile view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if terrain_adding:
		terrain_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_terrain_drag(event):
		super._gui_input(event)


## Handles a press on a point, the drag that follows and its release. Returns true if used.
func _handle_terrain_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_terrain_drag = terrain_under(button.position)
			if _terrain_drag != "":
				terrain_point_picked.emit(_terrain_drag)
			return _terrain_drag != ""
		var was_dragging := _terrain_drag != ""
		_terrain_drag = ""
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _terrain_drag != "":
		terrain_point_moved.emit(_terrain_drag, camera.to_map(motion.position))
		return true
	return false


## The colour for a point of `height` metres: warm for a hill, cool for a hollow.
static func point_colour(height: float) -> Color:
	return HILL if height >= 0.0 else HOLLOW


## The imported ground's shading under every other underlay but the photo.
func _draw_underlays() -> void:
	_draw_ground()
	super._draw_underlays()


## Draws the imported ground's shading at its place, when the terrain layer is drawn.
func _draw_ground() -> void:
	if _ground_texture == null or not layer_drawn(MapLayers.TERRAIN, terrain_editing):
		return
	# The map may be turned, so the picture is drawn as a polygon through its corners.
	var rect: Rect2 = _ground["rect"]
	var points := PackedVector2Array()
	for corner in [rect.position, Vector2(rect.end.x, rect.position.y), rect.end, Vector2(rect.position.x, rect.end.y)]:
		points.append(camera.to_view(corner))
	var tint := Color(1, 1, 1, GROUND_EDIT_ALPHA if terrain_editing else GROUND_MUTED_ALPHA)
	draw_polygon(points, PackedColorArray([tint, tint, tint, tint]), PackedVector2Array(GROUND_UVS), _ground_texture)


func _draw_overlays() -> void:
	super._draw_overlays()
	if not layer_drawn(MapLayers.TERRAIN, terrain_editing):
		return
	for point: Dictionary in _terrain:
		if terrain_editing:
			_draw_terrain_point(point)
		else:
			_draw_terrain_hint(point)


## Draws a point while its tool is closed: just a muted ring at its radius and a small
## dot, no number, so the hills show without competing with the layout.
func _draw_terrain_hint(point: Dictionary) -> void:
	var colour := point_colour(point["height"])
	colour.a = MUTED_ALPHA
	var centre := camera.to_view(point["at"])
	draw_arc(centre, point["radius"] * camera.scale, 0.0, TAU, RING_SEGMENTS, colour, RING_PX, ANTIALIAS)
	draw_circle(centre, HINT_DOT_RADIUS_PX, colour, true, -1.0, ANTIALIAS)


## Draws one point: its ring at the radius, then a numbered dot at its centre.
func _draw_terrain_point(point: Dictionary) -> void:
	var centre := camera.to_view(point["at"])
	var selected: bool = point["id"] == terrain_selected
	var colour := TERRAIN_SELECTED if selected else point_colour(point["height"])
	var ring := colour
	ring.a = RING_ALPHA
	var radius_px: float = point["radius"] * camera.scale
	draw_arc(centre, radius_px, 0.0, TAU, RING_SEGMENTS, ring, RING_SELECTED_PX if selected else RING_PX, ANTIALIAS)
	draw_circle(centre, DOT_RADIUS_PX, colour if selected else DOT_FILL, true, -1.0, ANTIALIAS)
	draw_arc(centre, DOT_RADIUS_PX, 0.0, TAU, 24, colour, RING_PX, ANTIALIAS)
	var text := str(point["number"])
	var font := get_theme_default_font()
	var text_size := font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, DOT_FONT_PX)
	draw_string(font, centre + Vector2(-text_size.x / 2.0, text_size.y / 4.0), text, HORIZONTAL_ALIGNMENT_LEFT, -1, DOT_FONT_PX, Color.WHITE)
