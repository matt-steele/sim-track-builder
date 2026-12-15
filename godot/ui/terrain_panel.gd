## The Land terrain card (ground model, L 3/4): turn terrain editing on (points show on
## the map and can be dragged), add a point where the map is next clicked, and pick a
## point from the list. The selected point's height and radius are edited in the
## inspector (terrain_inspector.gd). Point drags on the map come here as edits too.
extends "res://ui/panel.gd"

## Words shown in the card.
const ADD_TEXT := "Add point"
const ADDING_TEXT := "Click the map to place it"
const NONE_TEXT := "No terrain points: the land is flat"
const COUNT_TEXT := "%d terrain points"
const ROW_TEXT := "%d · %+.1f m · %.0f m across"
const HINT_TEXT := "Each point raises (or lowers) the land in a smooth round bump. Bumps add up. The land always meets the road and the runoff areas; drag a point to move it."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var point_list := VBoxContainer.new()
var hint := Label.new()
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
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	add_child(point_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether the points are shown and editable on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a point.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns terrain editing on or off; turning it off drops the selection and any pending add.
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


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_point = ""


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


## Removes the selected point.
func remove_selected() -> bool:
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


## Rebuilds the point list: one button per point, the selected one pressed.
func _show_list(points: Array) -> void:
	for child in point_list.get_children():
		point_list.remove_child(child)
		child.queue_free()
	for point: Dictionary in points:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text = Units.convert_text(ROW_TEXT % [point["number"], point["height"], point["radius"] * 2.0])
		button.set_pressed_no_signal(point["id"] == selected_point)
		var id: String = point["id"]
		button.pressed.connect(func() -> void: select_point(id))
		point_list.add_child(button)
