## The Structures card (T-047): turn structure editing on (structures show on the map
## and can be dragged), pick a kind, add one where the map is next clicked, and pick
## one from the list. The selected structure's kind, turn and size are edited in the
## inspector (structure_inspector.gd). Names and ranges come from the core (NFR-18).
extends "res://ui/panel.gd"

## Words shown in the card.
const ADD_TEXT := "Add structure"
const ADDING_TEXT := "Click the map to place it"
const NONE_TEXT := "No structures"
const COUNT_TEXT := "%d structures"
const ROW_TEXT := "%d · %s · %.0f × %.0f m"
const HINT_TEXT := "Plain stand-ins for a grandstand, building, gantry or wall, placed anywhere. They show in the 3D preview and export as simple boxes tagged with their kind, which the Blender polish stage replaces with detailed models. Cars collide with them unless you switch that off in the inspector. Drag one to move it; the inspector turns and resizes it."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
## Which kind the next click places.
var kind_picker := OptionButton.new()
var add_button := Button.new()
var structure_list := VBoxContainer.new()
var hint := Label.new()
## The selected structure's id, or empty.
var selected_structure := ""


func _build() -> void:
	add_child(heading("Structures"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit structures"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	for label: String in TrackSession.structure_kind_labels():
		kind_picker.add_item(label)
	add_child(kind_picker)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	add_child(structure_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether structures are shown with their handles on the map and can be dragged.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a structure.
func adding() -> bool:
	return editing() and add_button.button_pressed


## The save name of the kind chosen for the next structure.
func chosen_kind() -> String:
	return TrackSession.structure_kind_names()[kind_picker.selected]


## Turns structure editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_structure = ""
		add_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects structure `id`.
func select_structure(id: String) -> void:
	selected_structure = id
	selection_changed.emit()


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_structure = ""


## Adds a structure of the chosen kind at map position `at`, selects it and ends adding.
func add_structure(at: Vector2) -> bool:
	var result: Dictionary = session.add_structure_at(chosen_kind(), at)
	if result["id"] == "":
		return report(result["error"])
	selected_structure = result["id"]
	add_button.set_pressed_no_signal(false)
	return report("")


## Moves structure `id` to map position `at`.
func move_structure(id: String, at: Vector2) -> bool:
	return report(session.move_structure(id, at))


## Removes the selected structure.
func remove_selected() -> bool:
	var id := selected_structure
	selected_structure = ""
	return report(session.remove_structure(id))


## The selected structure as TrackSession.structures() gives it, or empty.
func selected_view(structures: Array) -> Dictionary:
	for structure: Dictionary in structures:
		if structure["id"] == selected_structure:
			return structure
	return {}


func refresh() -> void:
	# A structure that is gone (removed or undone) cannot stay selected.
	var structures: Array = session.structures()
	if selected_view(structures).is_empty():
		selected_structure = ""
	state_label.text = NONE_TEXT if structures.is_empty() else COUNT_TEXT % structures.size()
	add_button.disabled = not editing()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	_show_list(structures)


## The list row for `structure`.
static func row_text(structure: Dictionary) -> String:
	var names := TrackSession.structure_kind_names()
	var labels := TrackSession.structure_kind_labels()
	var label: String = labels[names.find(structure["kind"])] if names.has(structure["kind"]) else structure["kind"]
	return Units.convert_text(ROW_TEXT % [structure["number"], label, structure["widthM"], structure["depthM"]])


## Rebuilds the list: one button per structure, the selected one pressed.
func _show_list(structures: Array) -> void:
	for child in structure_list.get_children():
		structure_list.remove_child(child)
		child.queue_free()
	for structure: Dictionary in structures:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text = row_text(structure)
		button.set_pressed_no_signal(structure["id"] == selected_structure)
		var id: String = structure["id"]
		button.pressed.connect(func() -> void: select_structure(id))
		structure_list.add_child(button)
