## The selected profile slice's card in the inspector: where it is, a preset row
## (flat, crowned, camber left, camber right), its pivot, and the cross-section
## editor (drag points, double-click to add, remove the selected one). The selection
## itself lives in the Road profile card.
extends "res://ui/panel.gd"

const ProfileCurve := preload("res://ui/profile_curve.gd")
const UnitSpin := preload("res://ui/unit_spin.gd")
const UserPresetsRow := preload("res://ui/user_presets_row.gd")

## Words shown in the card.
const TITLE_TEXT := "Slice %d"
const WHERE_TEXT := "On element %d · %.0f m along the lap"
const POINT_TEXT := "Point at %+.0f%% across, %+.1f cm"
const POSITION_TEXT := "Position along the lap"
const COPY_TEXT := "Copy curve"
const PASTE_TEXT := "Paste curve"
const DISTANCE_TEXT := "Distance along the lap"
const DUPLICATE_TEXT := "Duplicate ahead"
## How far ahead of the selected slice Duplicate ahead puts the copy, metres.
const DUPLICATE_AHEAD_M := 50.0
## Step of the distance field, metres.
const DISTANCE_STEP_M := 0.5
const NOTHING_COPIED_TEXT := "Copy a slice's curve first"
## Slider step, metres: the layout's sample spacing.
const POSITION_STEP_M := 0.5
const NO_POINT_TEXT := "Drag a point. Double-click to add one."
const HINT_TEXT := "Heights are drawn ten times taller than they are. The end points stay on the road's edges. Delete removes the selected point, or the slice. Copy curve and Paste curve move a cross-section between slices."
const PIVOT_LABELS := {"centre": "Centre", "leftEdge": "Left edge", "rightEdge": "Right edge"}
## Samples across the road for the drawn curve, the factor turning fractions into
## percent, and centimetres per metre.
const CURVE_SAMPLES := 60
const PERCENT := 100.0
const CM_PER_M := 100.0

var title := Label.new()
var where_label := Label.new()
var preset_row := HBoxContainer.new()
var pivot_option := OptionButton.new()
var curve: Control = ProfileCurve.new()
var point_label := Label.new()
var remove_point_button := Button.new()
var position_slider := HSlider.new()
var distance_row := HBoxContainer.new()
var distance_spin: SpinBox = UnitSpin.new()
var duplicate_button := Button.new()
var copy_button := Button.new()
## The user's saved cross-sections: pick one to apply it, or save this slice's.
var presets_row: VBoxContainer = UserPresetsRow.new()
var paste_button := Button.new()
var remove_slice_button := Button.new()
var hint := Label.new()
## The Road profile card that holds the selection; set before `setup`.
var profile_panel: VBoxContainer
## The selected point of the selected slice, or -1.
var selected_point := -1
## The half-width of the road at the slice, metres, for the height readout.
var _half_width := 0.0


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	add_child(where_label)
	position_slider.step = POSITION_STEP_M
	position_slider.tooltip_text = POSITION_TEXT
	position_slider.value_changed.connect(func(value: float) -> void: slide_to(value))
	add_child(position_slider)
	_build_distance_row()
	var ids := TrackSession.profile_preset_ids()
	var labels := TrackSession.profile_preset_labels()
	for k in ids.size():
		var button := Button.new()
		button.toggle_mode = true
		button.text = labels[k]
		var id := ids[k]
		button.pressed.connect(func() -> void: set_preset(id))
		preset_row.add_child(button)
	add_child(preset_row)
	for pivot in TrackSession.profile_pivot_names():
		pivot_option.add_item("Pivot: " + PIVOT_LABELS.get(pivot, pivot))
	pivot_option.item_selected.connect(set_pivot)
	add_child(pivot_option)
	curve.max_height = TrackSession.max_profile_height()
	curve.point_selected.connect(select_point)
	curve.point_moved.connect(move_point)
	curve.point_added.connect(add_point)
	add_child(curve)
	var copy_row := HBoxContainer.new()
	copy_button.text = COPY_TEXT
	copy_button.pressed.connect(copy_curve)
	paste_button.text = PASTE_TEXT
	paste_button.pressed.connect(paste_curve)
	copy_row.add_child(copy_button)
	copy_row.add_child(paste_button)
	duplicate_button.text = DUPLICATE_TEXT
	duplicate_button.pressed.connect(duplicate_ahead)
	copy_row.add_child(duplicate_button)
	add_child(copy_row)
	_build_user_presets()
	add_child(point_label)
	remove_point_button.text = "Remove point"
	remove_point_button.pressed.connect(remove_point)
	add_child(remove_point_button)
	remove_slice_button.text = "Remove slice"
	remove_slice_button.pressed.connect(func() -> void: profile_panel.remove_selected())
	add_child(remove_slice_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## The "My presets" control: saved cross-sections kept in the user's preset file.
func _build_user_presets() -> void:
	presets_row.names_fn = func() -> PackedStringArray: return session.user_profile_presets()
	presets_row.save_fn = func(preset_name: String) -> String: return session.save_user_profile_preset(slice_id(), preset_name)
	presets_row.apply_fn = apply_user_preset
	presets_row.delete_fn = func(preset_name: String) -> String: return session.delete_user_profile_preset(preset_name)
	presets_row.finished.connect(func(error: String) -> void: report(error))
	presets_row.build()
	add_child(presets_row)


## Gives the selected slice the user's saved cross-section `preset_name`; "" or the reason.
func apply_user_preset(preset_name: String) -> String:
	selected_point = -1
	return session.apply_user_profile_preset(slice_id(), preset_name)


## The numeric box that places the selected slice exactly (T-150).
func _build_distance_row() -> void:
	var label := Label.new()
	label.text = DISTANCE_TEXT
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	distance_row.add_child(label)
	distance_spin.set_metric_range(0.0, 1.0, DISTANCE_STEP_M)
	distance_spin.metric_changed.connect(func(value: float) -> void: slide_to(value))
	distance_row.add_child(distance_spin)
	add_child(distance_row)


## Adds a copy of the selected slice DUPLICATE_AHEAD_M metres further on and selects it.
func duplicate_ahead() -> bool:
	var id: String = session.duplicate_profile_slice_ahead(slice_id(), DUPLICATE_AHEAD_M)
	if id == "":
		return report("There is no room for a copy %.0f m ahead." % DUPLICATE_AHEAD_M)
	profile_panel.selected_slice = id
	return report("")


## The selected slice's id, or empty.
func slice_id() -> String:
	return profile_panel.selected_slice


## Gives the selected slice preset `preset_id`'s points.
func set_preset(preset_id: String) -> bool:
	selected_point = -1
	return report(session.set_profile_preset(slice_id(), preset_id))


## Pins the selected slice at the `index`-th pivot.
func set_pivot(index: int) -> bool:
	return report(session.set_profile_pivot(slice_id(), TrackSession.profile_pivot_names()[index]))


## Slides the selected slice to plan distance `s_m` along the lap.
func slide_to(s_m: float) -> bool:
	return profile_panel.move_slice_to_s(slice_id(), s_m)


## Copies the selected slice's cross-section (points and pivot) for pasting onto another.
func copy_curve() -> bool:
	var error: String = session.copy_profile_shape(slice_id())
	if error != "":
		return report(error)
	# Nothing in the document changed, but Paste can now be offered.
	selection_changed.emit()
	return true


## Gives the selected slice the copied cross-section.
func paste_curve() -> bool:
	selected_point = -1
	return report(session.paste_profile_shape(slice_id()))


## Selects point `index` of the slice.
func select_point(index: int) -> void:
	selected_point = index
	selection_changed.emit()


## Moves point `index` to `u` across and height `h`.
func move_point(index: int, u: float, h: float) -> bool:
	selected_point = index
	return report(session.set_profile_point(slice_id(), index, u, h))


## Adds a point at `u` across and selects it.
func add_point(u: float) -> bool:
	var index: int = session.add_profile_point(slice_id(), u)
	if index < 0:
		return report("A point needs room between its neighbours.")
	selected_point = index
	return report("")


## Removes the selected point (the edge points stay).
func remove_point() -> bool:
	var index := selected_point
	selected_point = -1
	return report(session.remove_profile_point(slice_id(), index))


## Delete removes the selected inner point if there is one, else the slice.
func remove_selected() -> bool:
	if can_remove_point():
		return remove_point()
	return profile_panel.remove_selected()


## Whether an inner point (not an edge) is selected.
func can_remove_point() -> bool:
	return selected_point > 0 and selected_point < curve.points.size() - 1


func refresh() -> void:
	var slice: Dictionary = profile_panel.selected_view(session.profile_slices())
	visible = not slice.is_empty()
	if slice.is_empty():
		selected_point = -1
		return
	title.text = (TITLE_TEXT % slice["number"]).to_upper()
	where_label.text = Units.convert_text(WHERE_TEXT % [slice["element"] + 1, slice["s"]])
	var ids := TrackSession.profile_preset_ids()
	for k in preset_row.get_child_count():
		(preset_row.get_child(k) as Button).set_pressed_no_signal(ids[k] == slice["preset"])
	pivot_option.select(TrackSession.profile_pivot_names().find(slice["pivot"]))
	position_slider.max_value = profile_panel.lap_length()
	position_slider.set_value_no_signal(slice["s"])
	distance_spin.set_metric_range(0.0, profile_panel.lap_length(), DISTANCE_STEP_M)
	distance_spin.show_metric(slice["s"])
	presets_row.refresh()
	paste_button.disabled = not session.has_profile_clipboard()
	paste_button.tooltip_text = "" if session.has_profile_clipboard() else NOTHING_COPIED_TEXT
	var points: PackedVector2Array = session.profile_points(slice["id"])
	if selected_point >= points.size():
		selected_point = -1
	curve.show_curve(points, session.profile_curve(slice["id"], CURVE_SAMPLES), selected_point)
	var left: Vector2 = slice["left"]
	_half_width = left.distance_to(slice["right"]) / 2.0
	_show_point(points)


## The selected point's readout, and whether it can be removed.
func _show_point(points: PackedVector2Array) -> void:
	remove_point_button.disabled = not can_remove_point()
	if selected_point < 0:
		point_label.text = NO_POINT_TEXT
		return
	var p := points[selected_point]
	point_label.text = POINT_TEXT % [p.x * PERCENT, p.y * _half_width * CM_PER_M]
