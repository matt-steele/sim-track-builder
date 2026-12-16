## The Kerbs card (T-020, SURF-1): place the default kerbs (one inside every apex and
## one outside every corner exit), turn kerb editing on (end handles show on the map
## and can be dragged), add a kerb where the map is next clicked, and pick a kerb from
## the list. The selected kerb's side, profile, width and height are edited in the
## inspector (kerb_inspector.gd). End drags on the map come here as edits too.
extends "res://ui/panel.gd"

## Words shown in the card.
const DEFAULTS_TEXT := "Place default kerbs"
const ADD_TEXT := "Add kerb"
const ADDING_TEXT := "Click the map by an edge to place it"
const NONE_TEXT := "No kerbs"
const COUNT_TEXT := "%d kerbs"
const ROW_TEXT := "Kerb %d · Element %d · %s · %.0f m"
const HINT_TEXT := "Kerbs start at the road edge and run outward off the track; drivable areas and verges start past them. Default kerbs replace every kerb with one inside each apex and one outside each corner exit (corners under 15° get none); drag an end to slide it along the edge."

## The metadata key on a list button that holds its kerb's id.
const KERB_ID_META := &"kerb_id"

var state_label := Label.new()
var defaults_button := Button.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var kerb_list := VBoxContainer.new()
var hint := Label.new()
## The selected kerb's id, or empty.
var selected_kerb := ""


func _build() -> void:
	add_child(heading("Kerbs"))
	reserve_lines(state_label)
	add_child(state_label)
	defaults_button.text = DEFAULTS_TEXT
	defaults_button.pressed.connect(place_defaults)
	add_child(defaults_button)
	edit_toggle.text = "Edit kerbs"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	add_child(kerb_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether kerb ends are shown and draggable on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a kerb.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns kerb editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_kerb = ""
		add_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects kerb `id`.
func select_kerb(id: String) -> void:
	selected_kerb = id
	selection_changed.emit()


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_kerb = ""


## Replaces every kerb with the defaults (one undo step).
func place_defaults() -> bool:
	selected_kerb = ""
	return report(session.place_default_kerbs())


## Adds a kerb at map position `at`, selects it and ends adding.
func add_kerb(at: Vector2) -> bool:
	var result: Dictionary = session.add_kerb_at(at)
	if result["id"] == "":
		return report(result["error"])
	selected_kerb = result["id"]
	add_button.set_pressed_no_signal(false)
	return report("")


## Drags kerb `id`'s start (`at_start`) or end to map position `at`.
func move_end(id: String, at_start: bool, at: Vector2) -> bool:
	return report(session.move_kerb_end(id, at_start, at))


## Removes the selected kerb.
func remove_selected() -> bool:
	var id := selected_kerb
	selected_kerb = ""
	return report(session.remove_kerb(id))


## The selected kerb as TrackSession.kerbs() gives it, or empty.
func selected_view(kerbs: Array) -> Dictionary:
	for kerb: Dictionary in kerbs:
		if kerb["id"] == selected_kerb:
			return kerb
	return {}


func refresh() -> void:
	# A kerb that is gone (removed or undone) cannot stay selected.
	var kerbs: Array = session.kerbs()
	if selected_view(kerbs).is_empty():
		selected_kerb = ""
	state_label.text = NONE_TEXT if kerbs.is_empty() else COUNT_TEXT % kerbs.size()
	add_button.disabled = not editing()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	_show_list(kerbs)


## The list row for `kerb` (also the palette's label): its number, the element it starts
## on, its side and its length in the display units (U-13).
static func row_text(kerb: Dictionary) -> String:
	var side := String(kerb["side"]).capitalize()
	return Units.convert_text(ROW_TEXT % [kerb["number"], kerb["element"], side, kerb["length"]])


## Shows the kerb list: one button per kerb, the selected one pressed. Buttons are
## reused from the last refresh and only added or freed as the count changes, since
## a refresh runs on every edit and selection (T-163).
func _show_list(kerbs: Array) -> void:
	while kerb_list.get_child_count() > kerbs.size():
		var extra := kerb_list.get_child(kerb_list.get_child_count() - 1)
		kerb_list.remove_child(extra)
		extra.queue_free()
	while kerb_list.get_child_count() < kerbs.size():
		kerb_list.add_child(_list_button())
	for i in kerbs.size():
		var button: Button = kerb_list.get_child(i)
		button.text = row_text(kerbs[i])
		button.set_meta(KERB_ID_META, kerbs[i]["id"])
		button.set_pressed_no_signal(kerbs[i]["id"] == selected_kerb)


## A new kerb list button, which selects the kerb whose id it holds when pressed.
func _list_button() -> Button:
	var button := Button.new()
	button.toggle_mode = true
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.pressed.connect(func() -> void: select_kerb(button.get_meta(KERB_ID_META)))
	return button
