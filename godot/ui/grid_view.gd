## The map with single grid slots and pit boxes editable (T-090): while editing is on,
## each slot and each pit box beside the road gets a handle; a left press on one claims
## the drag (so it moves the marker instead of panning) and selects it, and a click while
## adding reports where. The view only reports what the user did; the Grid and pits card
## edits.
extends "res://ui/sector_view.gd"

## Slot or box `index` of `kind` (`slot` or `box`) was pressed (to select it).
signal marker_picked(kind: String, index: int)
## Slot or box `index` of `kind` was dragged to map position `at`, metres.
signal marker_moved(kind: String, index: int, at: Vector2)
## The map was clicked at map position `at` while a marker is being added.
signal marker_tapped(at: Vector2)

## Colours: slot handles, box handles, the selected handle, and the handles' fill.
const MARKER_SLOT_COLOUR := Color(1.0, 0.82, 0.1)
const MARKER_BOX_COLOUR := Color(0.45, 0.8, 1.0)
const MARKER_SELECTED := Color(0.3, 0.55, 1.0)
const MARKER_HANDLE_FILL := Color(0.12, 0.14, 0.18)
## Handle radius, ring width and how close a press must be to pick one, pixels.
const MARKER_HANDLE_PX := 6.0
const MARKER_RING_PX := 2.0
const MARKER_PICK_PX := 10.0

## Whether markers can be picked and dragged, set by the editor from the card.
var marker_editing := false
## The selected marker's kind and number (kind empty for none).
var marker_selected_kind := ""
var marker_selected_index := -1
## Whether the next map click adds a marker.
var marker_adding := false
## The marker being dragged: its kind (empty for none) and number.
var _marker_drag_kind := ""
var _marker_drag_index := -1


## The marker under `pixel` as `{kind, index}`, or an empty dictionary (also when editing is off).
func marker_under(pixel: Vector2) -> Dictionary:
	if not marker_editing or _start.is_empty():
		return {}
	var best := {}
	var best_distance := MARKER_PICK_PX
	for kind: String in ["slot", "box"]:
		var list: Array = _start["slots" if kind == "slot" else "boxes"]
		for i in list.size():
			var distance: float = camera.to_view(list[i]["at"]).distance_to(pixel)
			if distance <= best_distance:
				best = {"kind": kind, "index": i}
				best_distance = distance
	return best


## A click adds a marker while adding; otherwise as the sector view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if marker_adding:
		marker_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_marker_drag(event):
		super._gui_input(event)


## Handles a press on a marker, the drag that follows and its release. Returns true if used.
func _handle_marker_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if not button.pressed:
			var was_dragging := _marker_drag_kind != ""
			_marker_drag_kind = ""
			return was_dragging
		if marker_adding:
			return false
		var hit := marker_under(button.position)
		_marker_drag_kind = hit.get("kind", "")
		_marker_drag_index = hit.get("index", -1)
		if _marker_drag_kind != "":
			marker_picked.emit(_marker_drag_kind, _marker_drag_index)
		return _marker_drag_kind != ""
	var motion := event as InputEventMouseMotion
	if motion != null and _marker_drag_kind != "":
		marker_moved.emit(_marker_drag_kind, _marker_drag_index, camera.to_map(motion.position))
		return true
	return false


func _draw_overlays() -> void:
	super._draw_overlays()
	if not marker_editing or _start.is_empty():
		return
	for kind: String in ["slot", "box"]:
		var list: Array = _start["slots" if kind == "slot" else "boxes"]
		for i in list.size():
			_draw_marker_handle(kind, i, camera.to_view(list[i]["at"]))


## Draws one marker's handle: a ring in the kind's colour, blue when selected.
func _draw_marker_handle(kind: String, index: int, at: Vector2) -> void:
	var selected := kind == marker_selected_kind and index == marker_selected_index
	var colour := MARKER_SELECTED if selected else (MARKER_SLOT_COLOUR if kind == "slot" else MARKER_BOX_COLOUR)
	draw_circle(at, MARKER_HANDLE_PX, MARKER_HANDLE_FILL, true, -1.0, ANTIALIAS)
	draw_arc(at, MARKER_HANDLE_PX, 0.0, TAU, 24, colour, MARKER_RING_PX, ANTIALIAS)
