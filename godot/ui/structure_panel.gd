## The Decor card (T-047, T-267): turn decor editing on (items show on the map and can be
## dragged), pick a category and a kind, add one where the map is next clicked, and pick
## one from the list. The selected item's kind, turn, size and sign text are edited in the
## inspector (structure_inspector.gd). Categories, kinds and ranges come from the core
## (NFR-18). It is a floating card, not a modal dialog, so the map stays clickable.
extends "res://ui/panel.gd"

const CustomMeshPicker := preload("res://ui/custom_mesh_picker.gd")

## The saved name of the category that holds the person's own meshes.
const CUSTOM_CATEGORY := "custom"

## Words shown in the card.
const ADD_TEXT := "Add item"
const ADDING_TEXT := "Click the map to place it"
const NONE_TEXT := "No decor"
const COUNT_TEXT := "%d items"
const ROW_TEXT := "%d · %s · %.0f × %.0f m"
const AUTO_TEXT := "Auto-place %s"
const AUTO_ALL_TEXT := "Auto-place all"
const AUTO_PLAN_TEXT := "Keeps %d, replaces %d, adds %d."
const AUTO_SKIPPED_TEXT := " No room for: %s."
const AUTO_APPLY_TEXT := "Apply"
const AUTO_CANCEL_TEXT := "Cancel"
const AUTO_ANOTHER_TEXT := "Another layout"
const AUTO_HINT_TEXT := "Auto-place fills the track by real-circuit rules. It only replaces items it made that you have not touched; anything you moved, edited or locked stays."
const HINT_TEXT := "Everything that stands beside the track is placed here: structures, signs, marshal furniture and lights. Items show in the 3D preview and export as simple boxes tagged with their kind, which the Blender polish stage dresses in detailed art; it does not move them. Cars collide with them unless you switch that off in the inspector (your own FBX models are drawn only). Load your own FBX models under Custom (FBX). Drag one to move it; the inspector turns and resizes it, and edits a sign's text."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
## Which category's kinds the kind picker lists.
var category_picker := OptionButton.new()
## Which kind the next click places, from the chosen category.
var kind_picker := OptionButton.new()
## The Custom category's controls: load a model, and choose one from the track.
var custom := CustomMeshPicker.new()
## The save names of the kinds the picker lists, in its order.
var kind_names := PackedStringArray()
var add_button := Button.new()
## Auto-place for the chosen category, and for every category.
var auto_button := Button.new()
var auto_all_button := Button.new()
## What a pending Auto-place would do, with its apply, cancel and another-layout buttons.
var auto_plan_label := Label.new()
var auto_apply_button := Button.new()
var auto_cancel_button := Button.new()
var auto_another_button := Button.new()
## The category a pending Auto-place is for ("" when none is pending) and its layout number.
var auto_category := ""
var auto_seed := 0
var structure_list := VBoxContainer.new()
var hint := Label.new()
## The selected structure's id, or empty.
var selected_structure := ""


func _build() -> void:
	add_child(heading("Decor"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit decor"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	for label: String in TrackSession.decor_category_labels():
		category_picker.add_item(label)
	category_picker.item_selected.connect(func(_index: int) -> void: _fill_kinds())
	add_child(category_picker)
	add_child(kind_picker)
	custom.build(session)
	custom.edit_done.connect(func(error: String) -> void:
		report(error)
		refresh())
	add_child(custom)
	_fill_kinds()
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	_build_auto_place()
	add_child(structure_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Creates the Auto-place buttons and the plan row they lead to.
func _build_auto_place() -> void:
	auto_button.pressed.connect(func() -> void: propose_auto_place(chosen_category()))
	auto_all_button.text = AUTO_ALL_TEXT
	auto_all_button.pressed.connect(func() -> void: propose_auto_place(TrackSession.auto_place_all_name()))
	auto_plan_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	auto_apply_button.text = AUTO_APPLY_TEXT
	auto_apply_button.pressed.connect(apply_auto_place)
	auto_another_button.text = AUTO_ANOTHER_TEXT
	auto_another_button.pressed.connect(func() -> void: propose_auto_place(auto_category, auto_seed + 1))
	auto_cancel_button.text = AUTO_CANCEL_TEXT
	auto_cancel_button.pressed.connect(cancel_auto_place)
	for control: Control in [auto_button, auto_all_button, auto_plan_label, auto_apply_button, auto_another_button, auto_cancel_button]:
		add_child(control)


## Shows what Auto-place would do for `category` (a category name or the all name) with
## layout number `seed`, and waits for Apply. Returns false when it cannot be worked out.
func propose_auto_place(category: String, seed := 0) -> bool:
	var plan: Dictionary = session.auto_place_plan(category, seed)
	if plan["error"] != "":
		cancel_auto_place()
		return report(plan["error"])
	auto_category = category
	auto_seed = seed
	_show_auto_plan(plan)
	return true


## Does the pending Auto-place as one undo step and shows the items.
func apply_auto_place() -> bool:
	var result: Dictionary = session.auto_place_apply(auto_category, auto_seed)
	cancel_auto_place()
	if result["error"] == "":
		set_editing(true)
	return report(result["error"])


## Drops the pending Auto-place.
func cancel_auto_place() -> void:
	auto_category = ""
	auto_seed = 0
	_show_auto_plan({})


## Fills the plan row from `plan` (a TrackSession.auto_place_plan result), or hides it when empty.
func _show_auto_plan(plan: Dictionary) -> void:
	var pending := not plan.is_empty()
	for control: Control in [auto_plan_label, auto_apply_button, auto_another_button, auto_cancel_button]:
		control.visible = pending
	if pending:
		auto_plan_label.text = auto_plan_text(plan)


## The words for a plan: the counts, and what found no room.
static func auto_plan_text(plan: Dictionary) -> String:
	var text: String = AUTO_PLAN_TEXT % [plan["kept"], plan["replaced"], plan["added"]]
	if plan["skipped"] != "":
		text += AUTO_SKIPPED_TEXT % plan["skipped"]
	return text


## Whether structures are shown with their handles on the map and can be dragged.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a structure.
func adding() -> bool:
	return editing() and add_button.button_pressed


## The save name of the kind chosen for the next item, or "" when the category has none.
func chosen_kind() -> String:
	if kind_picker.selected < 0 or kind_picker.selected >= kind_names.size():
		return ""
	return kind_names[kind_picker.selected]


## The save name of the chosen category.
func chosen_category() -> String:
	return TrackSession.decor_category_names()[category_picker.selected]


## Lists the kinds of the chosen category in the kind picker.
func _fill_kinds() -> void:
	kind_picker.clear()
	kind_names = TrackSession.decor_kind_names(chosen_category())
	for label: String in TrackSession.decor_kind_labels(chosen_category()):
		kind_picker.add_item(label)
	if kind_picker.item_count > 0:
		kind_picker.select(0)
	# The Custom category loads models instead of choosing a kind.
	kind_picker.visible = chosen_category() != CUSTOM_CATEGORY
	custom.visible = chosen_category() == CUSTOM_CATEGORY
	# Once the card is built, show what the new list allows (the add button).
	if add_button.get_parent() != null:
		refresh()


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
	var result: Dictionary
	if chosen_category() == CUSTOM_CATEGORY:
		result = custom.place(at)
	else:
		result = session.add_structure_at(chosen_kind(), at)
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
	custom.refresh()
	add_button.disabled = not editing() or not _can_add()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	kind_picker.disabled = kind_names.is_empty()
	auto_button.text = AUTO_TEXT % TrackSession.decor_category_labels()[category_picker.selected]
	# Auto-place never makes the person's own meshes.
	auto_button.disabled = kind_names.is_empty() or chosen_category() == CUSTOM_CATEGORY
	_refresh_auto_plan()
	_show_list(structures)


## Whether a click on the map could place something from the chosen category.
func _can_add() -> bool:
	if chosen_category() == CUSTOM_CATEGORY:
		return custom.can_place()
	return chosen_kind() != ""


## Works the pending plan out again on the track as it is now (an edit or undo may have changed it).
func _refresh_auto_plan() -> void:
	if auto_category == "":
		_show_auto_plan({})
		return
	var plan: Dictionary = session.auto_place_plan(auto_category, auto_seed)
	_show_auto_plan(plan if plan["error"] == "" else {})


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
