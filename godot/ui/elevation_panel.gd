## The Elevation card (T-018): turn point editing on (which opens the 3D preview
## unless the side-on Elevation view is showing),
## add a point where the road is next clicked there, and for the selected point set
## its height, link or split its edges, see the grade either side, or remove it. The
## long-section strip shows the road's height round the whole lap. Knob and arrow
## drags in the 3D preview and the Elevation view come here as edits too.
extends "res://ui/panel.gd"

## The Fit view button was pressed: show the whole lap and every height (T-109).
signal fit_requested

const UnitSpin := preload("res://ui/unit_spin.gd")

const LongSection := preload("res://ui/long_section.gd")
const EditTable := preload("res://ui/edit_table.gd")
const ElevationShape := preload("res://ui/elevation_shape.gd")

## Edge names, as TrackSession.set_elevation_height takes them.
const EDGE_BOTH := "both"
const EDGE_LEFT := "left"
const EDGE_RIGHT := "right"
## Words shown in the card.
const HINT_TEXT := "In the Elevation view, click bare road to add a point, drag a knob to raise or lower that edge, drag the arrow (or use the slider) to slide the point along the road, and right-click a knob to remove it. Drag up or down on the height labels to zoom the heights. Linked edges move together; split them to bank the road. The 3D preview has the same knobs."
const ADD_TEXT := "Add point"
const ADDING_TEXT := "Click the road in the 3D preview or Elevation view"
const FLAT_TEXT := "Flat: no elevation points yet"
const COUNT_TEXT := "%d elevation points, %.1f m to %.1f m"
const NONE_SELECTED_TEXT := "Select a point's knob or arrow to edit it."
const SELECTED_TEXT := "Point at %.0f m"
const FIT_TEXT := "Fit view"
## The point table's columns (T-128): distance, then the two edge heights.
const TABLE_COLUMNS := ["Distance", "Left", "Right"]
const COLUMN_DISTANCE := 0
const COLUMN_LEFT := 1
const ROW_TEXT := "%d"
const POSITION_TEXT := "Position along the lap"
const DISTANCE_TEXT := "Distance"
## Slider step, metres: the layout's sample spacing, as the Elevation view snaps slides.
const POSITION_STEP_M := 0.5
const GRADE_TEXT := "Grade in %+.1f%%, out %+.1f%%"
## Height field step, metres, and the factor turning a grade into a percentage.
const HEIGHT_STEP_M := 0.1
const PERCENT := 100.0

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var strip: Control = LongSection.new()
var selected_label := Label.new()
var height_spin: SpinBox = UnitSpin.new()
var left_spin: SpinBox = UnitSpin.new()
var right_spin: SpinBox = UnitSpin.new()
var link_toggle := CheckBox.new()
var grade_label := Label.new()
var remove_button := Button.new()
var fit_button := Button.new()
var position_row := VBoxContainer.new()
var position_label := Label.new()
var distance_spin: SpinBox = UnitSpin.new()
var position_slider := HSlider.new()
var hint := Label.new()
var table: VBoxContainer = EditTable.new()
## The selected point's own land hold and falloff (T-229).
var shape_section: VBoxContainer = ElevationShape.new()
## The selected point's id, or empty.
var selected_point := ""


func _build() -> void:
	add_child(heading("Elevation"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit points"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	add_child(strip)
	add_child(selected_label)
	add_child(_height_row("Height", height_spin, EDGE_BOTH))
	add_child(_height_row("Left edge", left_spin, EDGE_LEFT))
	add_child(_height_row("Right edge", right_spin, EDGE_RIGHT))
	link_toggle.text = "Link edges"
	link_toggle.toggled.connect(func(on: bool) -> void: set_linked(on))
	add_child(link_toggle)
	shape_section.build(session)
	shape_section.edit_done.connect(report)
	add_child(shape_section)
	_build_position_row()
	add_child(grade_label)
	remove_button.text = "Remove point"
	remove_button.pressed.connect(remove_selected)
	add_child(remove_button)
	fit_button.text = FIT_TEXT
	fit_button.pressed.connect(func() -> void: fit_requested.emit())
	add_child(fit_button)
	table.column_titles = PackedStringArray(TABLE_COLUMNS)
	table.row_selected.connect(select_point)
	table.cell_edited.connect(edit_cell)
	add_child(table)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## The slider that slides the selected point along the lap (T-105).
func _build_position_row() -> void:
	position_label.text = POSITION_TEXT
	position_slider.step = POSITION_STEP_M
	position_slider.value_changed.connect(func(value: float) -> void: slide_to(value))
	position_row.add_child(position_label)
	position_row.add_child(position_slider)
	var distance_row := HBoxContainer.new()
	var label := Label.new()
	label.text = DISTANCE_TEXT
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	distance_row.add_child(label)
	distance_spin.set_metric_range(0.0, 1.0, POSITION_STEP_M)
	distance_spin.metric_changed.connect(func(value: float) -> void: slide_to(value))
	distance_row.add_child(distance_spin)
	position_row.add_child(distance_row)
	add_child(position_row)


## A labelled height field that sets `edge` of the selected point.
func _height_row(text: String, spin: SpinBox, edge: String) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	var limit: float = TrackSession.max_elevation_m()
	spin.set_metric_range(-limit, limit, HEIGHT_STEP_M)
	spin.metric_changed.connect(func(value: float) -> void: set_height(edge, value))
	row.add_child(spin)
	return row


## Whether the points are shown and editable in the 3D preview.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next road click in the 3D preview adds a point.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns point editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_point = ""
		add_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects point `id`.
func select_point(id: String) -> void:
	selected_point = id
	selection_changed.emit()


## A click in the 3D preview added point `id`: select it, end adding, and report the edit.
func point_added(id: String) -> bool:
	selected_point = id
	add_button.set_pressed_no_signal(false)
	return report("")


## A drag in the 3D preview changed a point: report the edit.
func point_dragged() -> bool:
	return report("")


## Sets `edge` ("both", "left" or "right") of the selected point to `height_m`.
func set_height(edge: String, height_m: float) -> bool:
	return report(session.set_elevation_height(selected_point, edge, height_m))


## Links or splits the selected point's edges.
func set_linked(on: bool) -> bool:
	return report(session.set_elevation_linked(selected_point, on))


## Removes the selected point.
func remove_selected() -> bool:
	var id := selected_point
	selected_point = ""
	return report(session.remove_elevation(id))


## Slides the selected point to plan distance `s_m` along the lap.
func slide_to(s_m: float) -> bool:
	return report(session.slide_elevation_to_s(selected_point, s_m))


## A table box was edited: the point's distance, or an edge height (a linked point
## moves both edges together).
func edit_cell(id: String, column: int, value_m: float) -> bool:
	selected_point = id
	if column == COLUMN_DISTANCE:
		return slide_to(value_m)
	var linked: bool = selected_view(session.elevation_points()).get("linked", true)
	var edge := EDGE_BOTH if linked else (EDGE_LEFT if column == COLUMN_LEFT else EDGE_RIGHT)
	return set_height(edge, value_m)


## Shows every point in the table: distance and both edge heights.
func _show_table(points: Array) -> void:
	var limit: float = TrackSession.max_elevation_m()
	table.set_range(-limit, maxf(limit, lap_length()))
	table.show_rows(points.map(func(p: Dictionary) -> Dictionary:
		return {
			"id": p["id"],
			"label": ROW_TEXT % (points.find(p) + 1),
			"values": [p["s"], p["left_m"], p["right_m"]],
			"selected": p["id"] == selected_point,
		}))


## Selects point `id` and removes it (a right-click on its knob).
func remove_point(id: String) -> bool:
	selected_point = id
	return remove_selected()


## The lap's length, metres (the slider's far end).
func lap_length() -> float:
	var section: PackedVector4Array = session.elevation_section(2)
	return section[section.size() - 1].x if section.size() > 1 else 0.0


## The selected point as TrackSession.elevation_points() gives it, or empty.
func selected_view(points: Array) -> Dictionary:
	for point: Dictionary in points:
		if point["id"] == selected_point:
			return point
	return {}


func refresh() -> void:
	# A point that is gone (removed or undone) cannot stay selected.
	var points: Array = session.elevation_points()
	var view := selected_view(points)
	if view.is_empty():
		selected_point = ""
	state_label.text = _summary(points)
	add_button.disabled = not editing()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	strip.show_profile(session, points, selected_point)
	_show_table(points)
	_show_selected(view)


## The card's one-line summary of the points.
func _summary(points: Array) -> String:
	if points.is_empty():
		return FLAT_TEXT
	var heights := points.map(func(p: Dictionary) -> float: return (p["left_m"] + p["right_m"]) / 2.0)
	return Units.convert_text(COUNT_TEXT % [points.size(), heights.min(), heights.max()])


## Shows the selected point's controls, or hides them when nothing is selected.
func _show_selected(view: Dictionary) -> void:
	var has := not view.is_empty()
	selected_label.text = Units.convert_text(SELECTED_TEXT % view["s"]) if has else NONE_SELECTED_TEXT
	var linked: bool = has and view["linked"]
	height_spin.get_parent().visible = linked
	left_spin.get_parent().visible = has and not linked
	right_spin.get_parent().visible = has and not linked
	link_toggle.visible = has
	shape_section.show_point(view, session.land_shape())
	position_row.visible = has
	grade_label.visible = has
	remove_button.disabled = not has
	if not has:
		return
	position_slider.max_value = lap_length()
	position_slider.set_value_no_signal(view["s"])
	distance_spin.set_metric_range(0.0, position_slider.max_value, POSITION_STEP_M)
	distance_spin.show_metric(view["s"])
	height_spin.show_metric((view["left_m"] + view["right_m"]) / 2.0)
	left_spin.show_metric(view["left_m"])
	right_spin.show_metric(view["right_m"])
	link_toggle.set_pressed_no_signal(linked)
	grade_label.text = GRADE_TEXT % [view["grade_in"] * PERCENT, view["grade_out"] * PERCENT]
