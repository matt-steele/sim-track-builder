## The map with sector lines on it (T-024): each placed line is drawn across the road,
## gate marker to gate marker, as a dashed line with its number beside the left gate.
## While sector editing is on, each line gets a handle at both ends; a left press on a
## line claims the drag (so it slides along the road instead of panning) and selects
## it, and a click while adding reports where. The view only reports what the user
## did; the Timing card edits.
extends "res://ui/kerb_view.gd"

## Sector line `id` was pressed (to select it).
signal sector_picked(id: String)
## Sector line `id` was dragged to map position `at`, metres.
signal sector_moved(id: String, at: Vector2)
## The map was clicked at map position `at` while a sector line is being added.
signal sector_tapped(at: Vector2)

## Colours: the line, the selected line, and the handles' fill.
const SECTOR_COLOUR := Color(1.0, 0.82, 0.2)
const SECTOR_SELECTED := Color(0.3, 0.55, 1.0)
const SECTOR_HANDLE_FILL := Color(0.12, 0.14, 0.18)
## Line width, dash length, handle radius, label size and offset, and how close a press
## must be to pick a line, pixels.
const SECTOR_LINE_PX := 3.0
const SECTOR_DASH_PX := 6.0
const SECTOR_HANDLE_PX := 6.0
const SECTOR_LABEL_PX := 14
const SECTOR_LABEL_OFFSET := Vector2(8.0, -8.0)
const SECTOR_PICK_PX := 10.0
## The label beside each line: "S" and its number.
const SECTOR_LABEL := "S%d"

## The lines as TrackSession.sector_lines() gives them.
var _sectors: Array = []
## Whether lines can be picked and dragged, set by the editor from the card.
var sector_editing := false
## The selected line's id, and whether the next map click adds a line.
var sector_selected := ""
var sector_adding := false
## The line being dragged, or empty.
var _sector_drag := ""


## Shows the layout, its other layers and its sector lines.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_sectors = track_session.sector_lines()


## The id of the sector line under `pixel`, or empty (or when editing is off).
func sector_under(pixel: Vector2) -> String:
	if not sector_editing or session == null:
		return ""
	return session.sector_at(camera.to_map(pixel), metres(SECTOR_PICK_PX))


## A click adds a sector line while adding; otherwise as the kerb view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if sector_adding:
		sector_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_sector_drag(event):
		super._gui_input(event)


## Handles a press on a sector line, the drag that follows and its release. Returns
## true if used.
func _handle_sector_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if not button.pressed:
			var was_dragging := _sector_drag != ""
			_sector_drag = ""
			return was_dragging
		if sector_adding:
			return false
		_sector_drag = sector_under(button.position)
		if _sector_drag != "":
			sector_picked.emit(_sector_drag)
		return _sector_drag != ""
	var motion := event as InputEventMouseMotion
	if motion != null and _sector_drag != "":
		sector_moved.emit(_sector_drag, camera.to_map(motion.position))
		return true
	return false


## Sector lines go over every other overlay, so they stay visible on kerbs and the line.
func _draw_overlays() -> void:
	super._draw_overlays()
	if layer_drawn(MapLayers.SECTOR_LINES, sector_editing):
		for line: Dictionary in _sectors:
			_draw_sector(line)


## Draws one line: dashed across the road, its label, and its handles while editing.
func _draw_sector(line: Dictionary) -> void:
	var left := camera.to_view(line["left"])
	var right := camera.to_view(line["right"])
	var selected: bool = sector_editing and line["id"] == sector_selected
	var colour := SECTOR_SELECTED if selected else SECTOR_COLOUR
	draw_dashed_line(left, right, colour, SECTOR_LINE_PX, SECTOR_DASH_PX, true, ANTIALIAS)
	var font := get_theme_default_font()
	draw_string(font, left + SECTOR_LABEL_OFFSET, SECTOR_LABEL % line["number"], HORIZONTAL_ALIGNMENT_LEFT, -1.0, SECTOR_LABEL_PX, colour)
	if not sector_editing:
		return
	for end in [left, right]:
		draw_circle(end, SECTOR_HANDLE_PX, SECTOR_HANDLE_FILL, true, -1.0, ANTIALIAS)
		draw_arc(end, SECTOR_HANDLE_PX, 0.0, TAU, 24, colour, SECTOR_LINE_PX * 0.5, ANTIALIAS)
