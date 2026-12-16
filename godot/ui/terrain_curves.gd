## The terrain curves part of the Land terrain card: draw a curve on the map (each click
## adds a point at the end, Draw curve again finishes it), pick a curve from the list,
## and hold which curve and point are selected. A curve raises (or sinks) the land along
## a line, holding its height over a flat top and falling off beside it; the selected
## curve's heights and widths are edited in the inspector (curve_inspector.gd). The
## Land terrain card shows this section and passes its edits on.
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)
## The selection or the drawing state changed (not an edit).
signal selection_changed

const EditorTheme := preload("res://ui/editor_theme.gd")
const Units := preload("res://ui/units.gd")

## Words shown in the section.
const HEADING_TEXT := "Terrain curves"
const DRAW_TEXT := "Draw curve"
const DRAWING_TEXT := "Click the map to add points; click here to finish"
const ROW_TEXT := "Curve %d · %d points · %+.1f to %+.1f m"
const HINT_TEXT := "A curve raises (or sinks) the land along a line through its points, each with its own height. Curves and points that cross add up. Click a selected curve's line to add a point there; drag a point to move it."
## No point is selected (the whole curve is).
const NO_POINT := -1

var draw_button := Button.new()
var curve_list := VBoxContainer.new()
var hint := Label.new()
## The track being edited.
var session: TrackSession
## The selected curve's id (or empty), and its selected point (or NO_POINT).
var selected_curve := ""
var selected_index := NO_POINT
## The curve map clicks extend while drawing, empty until the first click starts one.
var drawing_curve := ""


## Builds the controls for `track_session`; `heading` makes the section's title.
func build(track_session: TrackSession, heading: Callable) -> void:
	session = track_session
	add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	add_child(heading.call(HEADING_TEXT))
	draw_button.toggle_mode = true
	draw_button.text = DRAW_TEXT
	draw_button.toggled.connect(func(on: bool) -> void: set_drawing(on))
	add_child(draw_button)
	add_child(curve_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether map clicks add points to a curve.
func drawing() -> bool:
	return draw_button.button_pressed


## Starts or finishes drawing. Finishing keeps the drawn curve selected.
func set_drawing(on: bool) -> void:
	draw_button.set_pressed_no_signal(on)
	drawing_curve = ""
	selection_changed.emit()


## While drawing, adds a point at map position `at`: the first click starts a curve, the
## next ones add to its end (a curve undone or removed meanwhile is started afresh).
## Returns true when the point was added.
func tap(at: Vector2) -> bool:
	var count := _point_count(drawing_curve)
	if count == 0:
		var result: Dictionary = session.add_land_curve_at(at)
		drawing_curve = result["id"]
		_select(drawing_curve, 0)
		return _report(result["error"])
	var error: String = session.insert_land_curve_point(drawing_curve, count, at)
	if error == "":
		_select(drawing_curve, count)
	return _report(error)


## Inserts a point into curve `id` at map position `at` before point `index`, and selects it.
func insert_on_line(id: String, index: int, at: Vector2) -> bool:
	var error: String = session.insert_land_curve_point(id, index, at)
	if error == "":
		_select(id, index)
	return _report(error)


## Moves point `index` of curve `id` to map position `at`.
func move_point(id: String, index: int, at: Vector2) -> bool:
	return _report(session.move_land_curve_point(id, index, at))


## Selects curve `id` and its point `index` (NO_POINT for the whole curve).
func select(id: String, index: int) -> void:
	_select(id, index)
	selection_changed.emit()


## Sets the selection without telling anyone.
func _select(id: String, index: int) -> void:
	selected_curve = id
	selected_index = index


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	_select("", NO_POINT)


## Whether something here can be removed.
func has_selection() -> bool:
	return selected_curve != ""


## Removes the selected point, or the whole curve when no point (or its only point) is selected.
func remove_selected() -> bool:
	var id := selected_curve
	var index := selected_index
	clear_selection()
	if index == NO_POINT or _point_count(id) <= 1:
		return _report(session.remove_land_curve(id))
	return _report(session.remove_land_curve_point(id, index))


## The selected curve as TrackSession.land_curves() gives it, or empty.
func selected_view(curves: Array) -> Dictionary:
	for curve: Dictionary in curves:
		if curve["id"] == selected_curve:
			return curve
	return {}


## Shows the curves; drawing and the list only work while terrain editing is `editing`.
func refresh(editing: bool) -> void:
	# A curve or point that is gone (removed or undone) cannot stay selected.
	var curves: Array = session.land_curves()
	var curve := selected_view(curves)
	if curve.is_empty() or selected_index >= curve["points"].size():
		clear_selection()
	if not editing and drawing():
		draw_button.set_pressed_no_signal(false)
	draw_button.disabled = not editing
	draw_button.text = DRAWING_TEXT if drawing() else DRAW_TEXT
	_show_list(curves)


## Rebuilds the curve list: one button per curve, the selected one pressed.
func _show_list(curves: Array) -> void:
	for child in curve_list.get_children():
		curve_list.remove_child(child)
		child.queue_free()
	for curve: Dictionary in curves:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text = row_text(curve)
		button.set_pressed_no_signal(curve["id"] == selected_curve)
		var id: String = curve["id"]
		button.pressed.connect(func() -> void: select(id, NO_POINT))
		curve_list.add_child(button)


## The list row for `curve`: its number, point count and height range.
static func row_text(curve: Dictionary) -> String:
	var heights: PackedFloat64Array = curve["heights"]
	var low := heights[0]
	var high := heights[0]
	for h in heights:
		low = minf(low, h)
		high = maxf(high, h)
	return Units.convert_text(ROW_TEXT % [curve["number"], heights.size(), low, high])


## How many points curve `id` has (0 when there is no such curve).
func _point_count(id: String) -> int:
	for curve: Dictionary in session.land_curves():
		if curve["id"] == id:
			return curve["points"].size()
	return 0


## Passes an edit's outcome on; returns true on success.
func _report(error: String) -> bool:
	edit_done.emit(error)
	return error == ""
