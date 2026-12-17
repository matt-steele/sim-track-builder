## The Land terrain card (ground model, L 3/4): turn terrain editing on (points show on
## the map and can be dragged), add a point where the map is next clicked, and pick a
## point from the list. The selected point's height and radius are edited in the
## inspector (terrain_inspector.gd). Point drags on the map come here as edits too.
## Below the points, the terrain curves (terrain_curves.gd: draw a curve, pick one), the
## generated relief (terrain_relief.gd, T-042: rolling hills from a seed), the real
## ground imported from a GeoTIFF (terrain_import.gd, T-058), then
## the track's falloff settings (T-164): how the land falls away from the road, the
## steepest bank, and the widest gap between roads graded straight across.
## Ranges come from the core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")
const TerrainCurves := preload("res://ui/terrain_curves.gd")
const TerrainRelief := preload("res://ui/terrain_relief.gd")
const TerrainImport := preload("res://ui/terrain_import.gd")
const TerrainGroundMaterial := preload("res://ui/terrain_ground_material.gd")
const TerrainFit := preload("res://ui/terrain_fit.gd")

## Words shown in the card.
const ADD_TEXT := "Add point"
const ADDING_TEXT := "Click the map to place it"
const NONE_TEXT := "No terrain points: the land is flat"
const COUNT_TEXT := "%d terrain points"
const ROW_TEXT := "%d · %+.1f m · %.0f m radius"
## Added to a row whose radius is under the pointed limit (T-215).
const POINTED_MARK := "  ⚠ pointed"
const HINT_TEXT := "Each point raises (or lowers) the land in a smooth round bump. Bumps add up. The land always meets the road and the runoff areas; drag a point to move it."
const FALLOFF_TEXT := "Falloff"
const FALLOFF_HINT := "How the land falls away from the road and the runoff: over the falloff width, widening beside a high road so no bank is steeper than the steepest bank. Between two roads closer than the widest graded gap, the land runs straight from one edge to the other (0 m turns this off)."
## Steps of the falloff boxes: metres, percent and metres.
const WIDTH_STEP_M := 1.0
const SLOPE_STEP_PERCENT := 5.0
const GAP_STEP_M := 5.0
## The steepest bank is rise over run in the core and a percentage in the card.
const PERCENT := 100.0

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var point_list := VBoxContainer.new()
var hint := Label.new()
var width_spin: SpinBox = UnitSpin.new()
var slope_spin: SpinBox = UnitSpin.new()
var gap_spin: SpinBox = UnitSpin.new()
var falloff_hint := Label.new()
## The terrain curves section, which holds the curve selection.
var curves: VBoxContainer = TerrainCurves.new()
## The generated relief section.
var relief: VBoxContainer = TerrainRelief.new()
## The imported real ground section.
var ground: VBoxContainer = TerrainImport.new()
## The ground material section (T-216).
var ground_choice: VBoxContainer = TerrainGroundMaterial.new()
## The Fit to terrain section (T-229).
var fit: VBoxContainer = TerrainFit.new()
## The falloff settings, hidden once the road is fitted (the Hold and Falloff replace them).
var falloff_box := VBoxContainer.new()
## The selected point's id, or empty.
var selected_point := ""


func _build() -> void:
	add_child(heading("Land terrain"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit points"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(_on_add_toggled)
	add_child(add_button)
	add_child(point_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)
	curves.build(session, heading)
	curves.edit_done.connect(report)
	curves.draw_button.toggled.connect(_on_draw_toggled)
	curves.selection_changed.connect(func() -> void: selection_changed.emit())
	add_child(curves)
	relief.build(session, heading)
	relief.edit_done.connect(report)
	add_child(relief)
	ground.build(session, heading)
	ground.prefs_source = func() -> RefCounted: return prefs
	ground.edit_done.connect(report)
	add_child(ground)
	ground_choice.build(session, heading)
	ground_choice.edit_done.connect(report)
	add_child(ground_choice)
	fit.build(session, heading)
	fit.edit_done.connect(report)
	add_child(fit)
	add_child(falloff_box)
	_build_falloff()


## Adding a point and drawing a curve take turns: starting one ends the other.
func _on_add_toggled(on: bool) -> void:
	if on and curves.drawing():
		curves.set_drawing(false)
	selection_changed.emit()


## Drawing a curve ends adding a point and drops the point selection.
func _on_draw_toggled(on: bool) -> void:
	if on:
		add_button.set_pressed_no_signal(false)
		selected_point = ""
		selection_changed.emit()


## The falloff heading, its three number boxes and their hint.
func _build_falloff() -> void:
	falloff_box.add_child(heading(FALLOFF_TEXT))
	var limits: Dictionary = TrackSession.land_blend_limits()
	slope_spin.unit = "%"
	falloff_box.add_child(_row("Falloff width", width_spin, limits["min_width"], limits["max_width"], WIDTH_STEP_M))
	falloff_box.add_child(_row("Steepest bank", slope_spin, limits["min_slope"] * PERCENT, limits["max_slope"] * PERCENT, SLOPE_STEP_PERCENT))
	falloff_box.add_child(_row("Widest graded gap", gap_spin, 0.0, limits["max_gap"], GAP_STEP_M))
	falloff_hint.text = FALLOFF_HINT
	falloff_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	falloff_hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	falloff_box.add_child(falloff_hint)


## A labelled number box from `low` to `high` in `step`s that sets the falloff on change.
func _row(text: String, spin: SpinBox, low: float, high: float, step: float) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	spin.set_metric_range(low, high, step)
	spin.metric_changed.connect(func(_value: float) -> void: set_falloff())
	row.add_child(spin)
	return row


## Sets the track's falloff from the three boxes.
func set_falloff() -> bool:
	var slope: float = slope_spin.metric_value() / PERCENT
	return report(session.set_land_blend(width_spin.metric_value(), slope, gap_spin.metric_value()))


## Whether the points are shown and editable on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a point.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Whether the next map clicks add points to a terrain curve.
func drawing() -> bool:
	return editing() and curves.drawing()


## Turns terrain editing on or off; turning it off drops the selection, any pending add
## and any curve being drawn.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		clear_selection()
		add_button.set_pressed_no_signal(false)
		curves.draw_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects point `id`; it replaces any curve selection.
func select_point(id: String) -> void:
	selected_point = id
	curves.clear_selection()
	selection_changed.emit()


## Selects point `index` of terrain curve `id` (-1 for the whole curve); it replaces any
## terrain point selection.
func select_curve(id: String, index: int) -> void:
	selected_point = ""
	curves.select(id, index)


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_point = ""
	curves.clear_selection()


## Whether a terrain point or curve is selected.
func has_selection() -> bool:
	return selected_point != "" or curves.has_selection()


## Adds a point at map position `at`, selects it and ends adding.
func add_point(at: Vector2) -> bool:
	var result: Dictionary = session.add_land_point_at(at)
	if result["id"] == "":
		return report(result["error"])
	selected_point = result["id"]
	add_button.set_pressed_no_signal(false)
	return report("")


## Moves point `id` to map position `at`.
func move_point(id: String, at: Vector2) -> bool:
	return report(session.move_land_point(id, at))


## Removes the selected terrain point, else the selected curve point (or curve).
func remove_selected() -> bool:
	if selected_point == "" and curves.has_selection():
		return curves.remove_selected()
	var id := selected_point
	selected_point = ""
	return report(session.remove_land_point(id))


## The selected point as TrackSession.land_points() gives it, or empty.
func selected_view(points: Array) -> Dictionary:
	for point: Dictionary in points:
		if point["id"] == selected_point:
			return point
	return {}


func refresh() -> void:
	# A point that is gone (removed or undone) cannot stay selected.
	var points: Array = session.land_points()
	if selected_view(points).is_empty():
		selected_point = ""
	state_label.text = NONE_TEXT if points.is_empty() else COUNT_TEXT % points.size()
	add_button.disabled = not editing()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	_show_list(points)
	curves.refresh(editing())
	relief.refresh()
	ground_choice.refresh()
	ground.refresh()
	var blend: Dictionary = session.land_blend()
	width_spin.show_metric(blend["width"])
	slope_spin.show_metric(blend["max_slope"] * PERCENT)
	gap_spin.show_metric(blend["gap_fill"])
	fit.refresh()
	falloff_box.visible = not fit.fitted()


## Rebuilds the point list: one button per point, the selected one pressed.
func _show_list(points: Array) -> void:
	for child in point_list.get_children():
		point_list.remove_child(child)
		child.queue_free()
	for point: Dictionary in points:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text = Units.convert_text(ROW_TEXT % [point["number"], point["height"], point["radius"]]) + (POINTED_MARK if point["pointed"] else "")
		button.set_pressed_no_signal(point["id"] == selected_point)
		var id: String = point["id"]
		button.pressed.connect(func() -> void: select_point(id))
		point_list.add_child(button)
