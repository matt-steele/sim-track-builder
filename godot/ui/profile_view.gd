## The map with profile slices on top: while slice editing is on it shades the road
## by its fall across (blue falls left, orange falls right) and draws each slice as a
## numbered bar across the road. A left press on a bar claims the drag (so it slides
## the slice instead of panning); a click on the road while slices are edited reports
## where, and a right-click on a bar asks to remove it. The view only reports what the user did; the Road profile card edits.
extends "res://ui/line_view.gd"

## Slice `id` was pressed (to select it).
signal profile_slice_picked(id: String)
## Slice `id` was dragged to map position `at`, metres.
signal profile_slice_moved(id: String, at: Vector2)
## The map was clicked at `at` (map metres) while slices are edited: add a slice if
## that is within `grace_m` of the road.
signal profile_tapped(at: Vector2, grace_m: float)
## A slice's bar was right-clicked, asking to remove slice `id`.
signal profile_slice_delete_requested(id: String)

## Shading colours: a level road keeps its own colour; a fall tints it towards these.
const FALLS_LEFT := Color(0.35, 0.66, 0.9)
const FALLS_RIGHT := Color(0.95, 0.64, 0.29)
## The fall (fraction of the half-width) shown at full tint, and the tint's strength.
const FULL_TINT_FALL := 0.05
const TINT_STRENGTH := 0.85
## Shading samples round the lap.
const FALL_SAMPLES := 400
## Width of the shading line along the centreline, pixels.
const SHADE_PX := 6.0
## Slice bars: colours, widths, how far they reach past the road, the label disc.
const BAR := Color(0.9, 0.92, 0.95)
const BAR_SELECTED := Color(0.3, 0.55, 1.0)
const BAR_PX := 3.0
const BAR_SELECTED_PX := 5.0
const BAR_OVERHANG_M := 1.5
const LABEL_RADIUS_PX := 10.0
const LABEL_GAP_PX := 16.0
const LABEL_FILL := Color(0.12, 0.14, 0.18)
const LABEL_FONT_PX := 12
## How close a press must be to a bar to pick it, pixels.
const SLICE_PICK_PX := 8.0
## How far past the road's edge a click still adds a slice, pixels (U-12).
const SLICE_SNAP_PX := 20.0

## The slices as TrackSession.profile_slices() gives them, and the shading samples.
var _slices: Array = []
var _fall := {}
## Whether slices are shown and can be dragged, set by the editor from the card.
var profile_editing := false
## The selected slice's id, and whether the next road click adds a slice.
var profile_selected := ""
var profile_adding := false
## The slice being dragged, or empty.
var _slice_drag := ""


## Shows the layout, its racing line and its profile slices.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_slices = track_session.profile_slices()
	_fall = track_session.profile_fall(FALL_SAMPLES) if profile_editing else {}


## The id of the slice under `pixel`, or empty when none is (or editing is off).
func slice_under(pixel: Vector2) -> String:
	if not profile_editing or session == null:
		return ""
	return session.profile_slice_at(camera.to_map(pixel), metres(SLICE_PICK_PX))


## While slices are edited, a click that is not on a bar or a + button tries to add a
## slice there (T-104); otherwise as the line view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if profile_editing and _end_under(pixel) < 0:
		profile_tapped.emit(camera.to_map(pixel), metres(SLICE_SNAP_PX))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_slice_drag(event):
		super._gui_input(event)


## Handles a press on a slice bar, the drag that follows and its release. Returns true if used.
func _handle_slice_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_RIGHT and button.pressed:
		var doomed := slice_under(button.position)
		if doomed != "":
			profile_slice_picked.emit(doomed)
			profile_slice_delete_requested.emit(doomed)
		return doomed != ""
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_slice_drag = slice_under(button.position)
			if _slice_drag != "":
				profile_slice_picked.emit(_slice_drag)
			return _slice_drag != ""
		var was_dragging := _slice_drag != ""
		_slice_drag = ""
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _slice_drag != "":
		profile_slice_moved.emit(_slice_drag, camera.to_map(motion.position))
		return true
	return false


## The shading colour for a fall (positive falls right): the road colour tinted by how much it falls.
static func fall_colour(fall: float) -> Color:
	var target := FALLS_RIGHT if fall > 0.0 else FALLS_LEFT
	var amount := clampf(absf(fall) / FULL_TINT_FALL, 0.0, 1.0) * TINT_STRENGTH
	return ROAD.lerp(target, amount)


func _draw_overlays() -> void:
	if profile_editing:
		_draw_fall()
	super._draw_overlays()
	if not profile_editing:
		return
	for slice: Dictionary in _slices:
		_draw_slice(slice)


## Draws the road's fall along the centreline, one coloured segment per sample.
func _draw_fall() -> void:
	if _fall.is_empty():
		return
	var points: PackedVector2Array = _fall["at"]
	var falls: PackedFloat64Array = _fall["fall"]
	for k in range(points.size() - 1):
		var a := camera.to_view(points[k])
		var b := camera.to_view(points[k + 1])
		draw_line(a, b, fall_colour(falls[k]), SHADE_PX, ANTIALIAS)


## Draws one slice: a bar across the road, a little past each edge, with its number beside it.
func _draw_slice(slice: Dictionary) -> void:
	var left: Vector2 = slice["left"]
	var right: Vector2 = slice["right"]
	var across := (left - right).normalized() * BAR_OVERHANG_M
	var a := camera.to_view(left + across)
	var b := camera.to_view(right - across)
	var selected: bool = slice["id"] == profile_selected
	var colour := BAR_SELECTED if selected else BAR
	draw_line(a, b, colour, BAR_SELECTED_PX if selected else BAR_PX, ANTIALIAS)
	var label_at := a + (a - b).normalized() * LABEL_GAP_PX
	draw_circle(label_at, LABEL_RADIUS_PX, colour if selected else LABEL_FILL, true, -1.0, ANTIALIAS)
	draw_arc(label_at, LABEL_RADIUS_PX, 0.0, TAU, 24, colour, 1.5, ANTIALIAS)
	var text := str(slice["number"])
	var font := get_theme_default_font()
	var text_size := font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, LABEL_FONT_PX)
	var baseline := label_at + Vector2(-text_size.x / 2.0, text_size.y / 4.0)
	draw_string(font, baseline, text, HORIZONTAL_ALIGNMENT_LEFT, -1, LABEL_FONT_PX, Color.WHITE)
