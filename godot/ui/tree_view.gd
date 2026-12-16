## The map with tree bands on top (T-043): every band is drawn as a tinted outline
## beside the road. While tree editing is on, each band's trees show as dots coloured
## by species and its ends get round handles; a left press on a handle claims the drag
## (so it slides that end along the road instead of panning), a press inside a band
## selects it, and clicks while adding report where. The trees are only fetched while
## editing, so a map edit on a wooded track never waits for the scatter. The view only
## reports what the user did; the Trees card edits.
extends "res://ui/wall_view.gd"

## Band `id` was pressed (to select it).
signal tree_band_picked(id: String)
## Band end `handle` (`t1/start`) was dragged to map position `at`, metres.
signal tree_handle_moved(handle: String, at: Vector2)
## The map was clicked at map position `at` while a band is being added.
signal tree_tapped(at: Vector2)

## Colours per species, in TrackSession.tree_species_names() order.
const TREE_COLOURS := [Color(0.3, 0.6, 0.25), Color(0.15, 0.4, 0.22), Color(0.2, 0.5, 0.35), Color(0.55, 0.65, 0.3)]
const BAND_FILL := Color(0.25, 0.55, 0.25, 0.18)
const BAND_LINE := Color(0.3, 0.65, 0.3, 0.8)
const BAND_SELECTED := Color(0.3, 0.55, 1.0)
const BAND_HANDLE_FILL := Color(0.12, 0.14, 0.18)
## Outline width, and that of a selected band, pixels.
const BAND_LINE_PX := 1.5
const BAND_SELECTED_PX := 3.0
## Tree dot radius, pixels.
const TREE_DOT_PX := 2.0
## Handle radius, pixels, and how close a press must be to pick a handle.
const BAND_HANDLE_PX := 7.0
const BAND_PICK_PX := 10.0
## Where a half-placed band starts is marked with a ring this big, pixels.
const BAND_FIRST_RING_PX := 9.0

## The bands as TrackSession.tree_bands() gives them.
var _bands: Array = []
## The trees as TrackSession.tree_points() gives them, fetched while editing; empty until then.
var _trees := {}
## Whether bands can be picked and dragged and show their trees, set by the editor from the card.
var tree_editing := false
## The selected band's id, and whether map clicks add a band.
var tree_selected := ""
var tree_adding := false
## Where a half-placed band starts, when there is one (map metres).
var tree_first := Vector2.ZERO
var tree_has_first := false
## The handle being dragged, or empty.
var _tree_drag := ""


## Shows the layout, its other layers and its tree bands; the trees are fetched again when drawn.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_bands = track_session.tree_bands()
	_trees = {}


## The trees to draw, fetched from the session on first use after a change.
func trees() -> Dictionary:
	if _trees.is_empty() and session != null:
		_trees = session.tree_points()
	return _trees


## The handle id under `pixel`, or empty when none is (or editing is off).
func tree_handle_under(pixel: Vector2) -> String:
	if not tree_editing or session == null:
		return ""
	return session.tree_handle_at(camera.to_map(pixel), metres(BAND_PICK_PX))


## The id of the band under `pixel`, or empty when none is (or editing is off).
func tree_band_under(pixel: Vector2) -> String:
	if not tree_editing or session == null:
		return ""
	return session.tree_band_at(camera.to_map(pixel))


## A click adds a band's end while adding; otherwise as the wall view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if tree_adding:
		tree_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_tree_drag(event):
		super._gui_input(event)


## Handles a press on a handle or a band, a handle's drag and its release. Returns true if used.
func _handle_tree_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT and not tree_adding:
		if button.pressed:
			_tree_drag = tree_handle_under(button.position)
			var id := _tree_drag.get_slice("/", 0) if _tree_drag != "" else tree_band_under(button.position)
			if id != "":
				tree_band_picked.emit(id)
			return id != ""
		var was_dragging := _tree_drag != ""
		_tree_drag = ""
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _tree_drag != "":
		tree_handle_moved.emit(_tree_drag, camera.to_map(motion.position))
		return true
	return false


## The colour trees of the `index`-th species are dotted in.
static func tree_colour(index: int) -> Color:
	return TREE_COLOURS[index] if index >= 0 and index < TREE_COLOURS.size() else Color.WHITE


func _draw_overlays() -> void:
	super._draw_overlays()
	if layer_drawn(MapLayers.TREES, tree_editing):
		for band: Dictionary in _bands:
			_draw_band(band)
	if tree_editing:
		_draw_trees()
		for band: Dictionary in _bands:
			_draw_handles(band)
	if tree_adding and tree_has_first:
		draw_arc(camera.to_view(tree_first), BAND_FIRST_RING_PX, 0.0, TAU, 24, BAND_SELECTED, RING_SELECTED_PX, ANTIALIAS)


## Draws one band's outline, tinted; a band that crosses itself on a tight turn is only outlined.
func _draw_band(band: Dictionary) -> void:
	var outline: PackedVector2Array = band["outline"]
	if outline.size() < 3:
		return
	var pixels := PackedVector2Array()
	for p in outline:
		pixels.append(camera.to_view(p))
	if not Geometry2D.triangulate_polygon(pixels).is_empty():
		draw_colored_polygon(pixels, BAND_FILL)
	pixels.append(pixels[0])
	var selected: bool = band["id"] == tree_selected
	draw_polyline(pixels, BAND_SELECTED if selected else BAND_LINE, BAND_SELECTED_PX if selected else BAND_LINE_PX, ANTIALIAS)


## Draws every tree as a dot coloured by its species.
func _draw_trees() -> void:
	var data := trees()
	if data.is_empty():
		return
	var points: PackedVector2Array = data["points"]
	var species: PackedByteArray = data["species"]
	for i in points.size():
		draw_circle(camera.to_view(points[i]), TREE_DOT_PX, tree_colour(species[i]))


## Draws a band's end handles.
func _draw_handles(band: Dictionary) -> void:
	if not band.has("start"):
		return
	var selected: bool = band["id"] == tree_selected
	for end: Vector2 in [band["start"], band["end"]]:
		var at := camera.to_view(end)
		draw_circle(at, BAND_HANDLE_PX, BAND_SELECTED if selected else BAND_HANDLE_FILL, true, -1.0, ANTIALIAS)
		draw_arc(at, BAND_HANDLE_PX, 0.0, TAU, 24, BAND_LINE, RING_PX, ANTIALIAS)
