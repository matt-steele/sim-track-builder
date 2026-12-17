## The map with placed structures on top (T-047): each structure is drawn as its
## turned footprint with a mark on its front edge, tinted by kind. While structure
## editing is on, a left press inside a footprint selects it and claims the drag (so it
## moves the structure instead of panning), and a click while adding reports where. The
## view only reports what the user did; the Structures card edits.
extends "res://ui/split_view.gd"

## Structure `id` was pressed (to select it).
signal structure_picked(id: String)
## Structure `id` was dragged to map position `at`, metres.
signal structure_moved(id: String, at: Vector2)
## The map was clicked at map position `at` while a structure is being added.
signal structure_tapped(at: Vector2)

## Colours: the footprint's fill and outline, the selected one, and the front-edge mark.
const STRUCTURE_FILL := Color(0.7, 0.55, 0.35, 0.22)
const STRUCTURE_LINE := Color(0.85, 0.68, 0.42, 0.9)
const STRUCTURE_SELECTED := Color(0.3, 0.55, 1.0)
## Outline width, and that of a selected structure, pixels.
const STRUCTURE_LINE_PX := 1.5
const STRUCTURE_SELECTED_PX := 3.0
## How far beyond its footprint a press still picks a structure, pixels.
const STRUCTURE_PICK_PX := 6.0

## The structures as TrackSession.structures() gives them.
var _structures: Array = []
## Whether structures can be picked and dragged, set by the editor from the card.
var structure_editing := false
## The selected structure's id, and whether map clicks add one.
var structure_selected := ""
var structure_adding := false
## The structure being dragged, or empty.
var _structure_drag := ""


## Shows the layout, its other layers and its structures.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_structures = track_session.structures()


## The id of the structure under `pixel`, or empty when none is (or editing is off).
func structure_under(pixel: Vector2) -> String:
	if not structure_editing or session == null:
		return ""
	return session.structure_at(camera.to_map(pixel), metres(STRUCTURE_PICK_PX))


## A click adds a structure while adding; otherwise as the split view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if structure_adding:
		structure_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_structure_drag(event):
		super._gui_input(event)


## Handles a press on a structure, the drag that follows and its release. Returns true if used.
func _handle_structure_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_structure_drag = structure_under(button.position)
			if _structure_drag != "":
				structure_picked.emit(_structure_drag)
			return _structure_drag != ""
		var was_dragging := _structure_drag != ""
		_structure_drag = ""
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _structure_drag != "":
		structure_moved.emit(_structure_drag, camera.to_map(motion.position))
		return true
	return false


func _draw_overlays() -> void:
	super._draw_overlays()
	if not layer_drawn(MapLayers.STRUCTURES, structure_editing):
		return
	for structure: Dictionary in _structures:
		_draw_structure(structure)


## Draws one structure: its footprint, filled, with its front edge in a heavier line.
func _draw_structure(structure: Dictionary) -> void:
	var corners: PackedVector2Array = structure["corners"]
	if corners.size() != 4:
		return
	var pixels := PackedVector2Array()
	for corner in corners:
		pixels.append(camera.to_view(corner))
	draw_colored_polygon(pixels, STRUCTURE_FILL)
	var selected: bool = structure["id"] == structure_selected
	var colour := STRUCTURE_SELECTED if selected else STRUCTURE_LINE
	pixels.append(pixels[0])
	draw_polyline(pixels, colour, STRUCTURE_SELECTED_PX if selected else STRUCTURE_LINE_PX, ANTIALIAS)
	# The front is the first edge (front-left to front-right): drawn heavier so the turn reads.
	draw_line(pixels[0], pixels[1], colour, STRUCTURE_SELECTED_PX, ANTIALIAS)
