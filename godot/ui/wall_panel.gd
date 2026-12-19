## The Walls card (T-022): turn wall editing on (walls show their end handles on the
## map and can be dragged), pick a kind and add a wall with two clicks beside the road
## (where it starts, then where it ends), and pick a wall from the list. The selected
## wall's kind, side, height and gap are edited in the inspector (wall_inspector.gd).
extends "res://ui/panel.gd"

const WallViewScript := preload("res://ui/wall_view.gd")

## Words shown in the card.
const ADD_TEXT := "Add wall"
const FIRST_TEXT := "Click beside the road where it starts"
const SECOND_TEXT := "Click where it ends"
const DRAW_TEXT := "Draw wall on the map"
const DRAW_PICK_TEXT := "Click each point (%d so far)"
const FINISH_TEXT := "Finish wall"
const POINT_TEXT := "Add curve point"
const POINT_PICK_TEXT := "Click the wall where the point goes"
const NONE_TEXT := "No walls"
const COUNT_TEXT := "%d walls"
const ROW_TEXT := "%d · %s · %s · %.0f m"
const FREE_ROW_TEXT := "%d · %s · on the map · %.0f m"
const BROKEN_ROW_TEXT := "%d · %s · does not fit"
const HINT_TEXT := "A wall stands 3 m from the road on the side of your first click; hold Shift to put it as far out as that click. Drag its end handles along the road. Add curve points to fine-tune its line: click a wall, press Add curve point, click on the wall, then drag the diamond in or out; right-click a diamond to remove it. Draw wall on the map puts a wall anywhere, not beside the road: click each point, then Finish wall; drag its points, add points the same way and right-click a point to remove it. Walls export as solid barriers cars stop against."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var kind_picker := OptionButton.new()
var add_button := Button.new()
var draw_button := Button.new()
var finish_button := Button.new()
var point_button := Button.new()
var wall_list := VBoxContainer.new()
var hint := Label.new()
## The selected wall's id, or empty.
var selected_wall := ""
## Where the wall being added starts (map metres), once the first click is in.
var first_point := Vector2.ZERO
var has_first_point := false
## The points clicked so far for a wall drawn on the map (map metres).
var draft := PackedVector2Array()


func _build() -> void:
	add_child(heading("Walls and barriers"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit walls"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	for label in TrackSession.wall_kind_labels():
		kind_picker.add_item(label)
	add_child(kind_picker)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(on: bool) -> void: _switch_mode(on, draw_button))
	add_child(add_button)
	draw_button.toggle_mode = true
	draw_button.text = DRAW_TEXT
	draw_button.toggled.connect(func(on: bool) -> void: _switch_mode(on, add_button))
	add_child(draw_button)
	finish_button.text = FINISH_TEXT
	finish_button.pressed.connect(finish_drawing)
	add_child(finish_button)
	point_button.toggle_mode = true
	point_button.text = POINT_TEXT
	point_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(point_button)
	add_child(wall_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether wall handles are shown and draggable on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map clicks add a wall.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Whether the next map clicks are the points of a wall drawn on the map.
func drawing() -> bool:
	return editing() and draw_button.button_pressed


## Whether the next map click adds a curve point to the selected wall.
func adding_point() -> bool:
	return editing() and selected_wall != "" and point_button.button_pressed


## The save name of the kind chosen for new walls.
func chosen_kind() -> String:
	return TrackSession.wall_kind_names()[maxi(kind_picker.selected, 0)]


## Turns wall editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_wall = ""
		add_button.set_pressed_no_signal(false)
		draw_button.set_pressed_no_signal(false)
		point_button.set_pressed_no_signal(false)
	_cancel_add_point()


## Forgets a half-placed wall (and a half-drawn one) and refreshes.
func _cancel_add_point() -> void:
	has_first_point = false
	draft = PackedVector2Array()
	selection_changed.emit()


## One of the two ways to place a wall was switched: the other one is turned off, and
## anything half-placed is forgotten.
func _switch_mode(on: bool, other: Button) -> void:
	if on:
		other.set_pressed_no_signal(false)
	_cancel_add_point()


## Selects wall `id`.
func select_wall(id: String) -> void:
	selected_wall = id
	selection_changed.emit()


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_wall = ""


## A map click while adding: the first marks the start, the second adds the wall,
## selects it and ends adding. The wall stands DEFAULT gap from the road, or as far as
## the first click with `free_gap` (Shift held), U-17.
func tapped(at: Vector2, free_gap := Input.is_key_pressed(KEY_SHIFT)) -> bool:
	# Drawing on the map: each click is one more point of the line.
	if drawing():
		draft.append(at)
		selection_changed.emit()
		return true
	if not has_first_point:
		first_point = at
		has_first_point = true
		selection_changed.emit()
		return true
	has_first_point = false
	var result: Dictionary = session.add_wall_between(chosen_kind(), first_point, at, free_gap)
	if result["id"] == "":
		return report(result["error"])
	selected_wall = result["id"]
	add_button.set_pressed_no_signal(false)
	return report("")


## Adds the wall drawn so far on the map, selects it and ends drawing. A refused line
## (too few points, two too close) is reported and kept, so it can be mended.
func finish_drawing() -> bool:
	var result: Dictionary = session.add_free_wall(chosen_kind(), draft)
	if result["id"] == "":
		return report(result["error"])
	selected_wall = result["id"]
	draft = PackedVector2Array()
	draw_button.set_pressed_no_signal(false)
	selection_changed.emit()
	return report("")


## A map click while adding a curve point: adds it to the selected wall where `at` lies
## on it, and ends adding.
func point_tapped(at: Vector2) -> bool:
	point_button.set_pressed_no_signal(false)
	var error: String = session.add_wall_point_at(selected_wall, at)
	selection_changed.emit()
	return report(error)


## Removes the curve point named by `handle` (`w1/p0`).
func remove_point(handle: String) -> bool:
	var parsed := WallViewScript.parse_point_handle(handle)
	if parsed.is_empty():
		return false
	return report(session.remove_wall_point(parsed["id"], parsed["index"]))


## Drags wall end `handle` (`w1/start`) to the road beside map position `at`.
func move_handle(handle: String, at: Vector2) -> bool:
	return report(session.move_wall_handle(handle, at))


## Removes the selected wall.
func remove_selected() -> bool:
	var id := selected_wall
	selected_wall = ""
	return report(session.remove_wall(id))


## The selected wall as TrackSession.walls() gives it, or empty.
func selected_view(walls: Array) -> Dictionary:
	for wall: Dictionary in walls:
		if wall["id"] == selected_wall:
			return wall
	return {}


func refresh() -> void:
	# A wall that is gone (removed or undone) cannot stay selected.
	var walls: Array = session.walls()
	if selected_view(walls).is_empty():
		selected_wall = ""
	state_label.text = NONE_TEXT if walls.is_empty() else COUNT_TEXT % walls.size()
	add_button.disabled = not editing()
	draw_button.disabled = not editing()
	draw_button.text = DRAW_PICK_TEXT % draft.size() if drawing() else DRAW_TEXT
	finish_button.disabled = not drawing() or draft.size() < 2
	point_button.disabled = not editing() or selected_wall == ""
	point_button.text = POINT_PICK_TEXT if adding_point() else POINT_TEXT
	if not adding():
		add_button.text = ADD_TEXT
	else:
		add_button.text = SECOND_TEXT if has_first_point else FIRST_TEXT
	_show_list(walls)


## The list row for `wall`.
static func row_text(wall: Dictionary) -> String:
	if wall["error"] != "":
		return BROKEN_ROW_TEXT % [wall["number"], wall["label"]]
	if wall.get("free", false):
		return Units.convert_text(FREE_ROW_TEXT % [wall["number"], wall["label"], wall["length"]])
	return Units.convert_text(ROW_TEXT % [wall["number"], wall["label"], wall["side"], wall["length"]])


## Rebuilds the wall list: one button per wall, the selected one pressed.
func _show_list(walls: Array) -> void:
	for child in wall_list.get_children():
		wall_list.remove_child(child)
		child.queue_free()
	for wall: Dictionary in walls:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text = row_text(wall)
		button.tooltip_text = wall["error"]
		button.set_pressed_no_signal(wall["id"] == selected_wall)
		var id: String = wall["id"]
		button.pressed.connect(func() -> void: select_wall(id))
		wall_list.add_child(button)
