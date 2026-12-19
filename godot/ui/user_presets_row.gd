## A "My presets" control for an inspector card: a menu of the presets the user saved to
## their local file (choosing one applies it), a Delete button for the chosen one, and a
## name box with a Save button that saves what the card is showing under that name. It
## knows nothing about road profiles or kerbs: the card hands it four callables. Each
## action ends in `finished` with the reason it failed, or "" on success, which the card
## passes to its `report`. Limits come from the core (NFR-18).
extends VBoxContainer

## An action finished; `error` is "" or why it was refused.
signal finished(error: String)

## Words shown in the control.
const TITLE_TEXT := "My presets"
const PLACEHOLDER_TEXT := "Choose a saved preset…"
const DELETE_TEXT := "Delete"
const NAME_HINT_TEXT := "Name for a new preset"
const SAVE_TEXT := "Save"
const SAVE_TOOLTIP := "Saves what this card shows under that name, or replaces the preset of the same name. Presets are kept in a file on this computer and can be used on any track."
const NOTHING_CHOSEN_TEXT := "Choose a preset to delete"
## Index of the menu's placeholder entry; saved presets follow it.
const PLACEHOLDER_INDEX := 0

## Returns the saved names (a PackedStringArray).
var names_fn: Callable
## Called with a name; each returns "" or the reason it was refused.
var save_fn: Callable
var apply_fn: Callable
var delete_fn: Callable

var title := Label.new()
var menu := OptionButton.new()
var delete_button := Button.new()
var name_edit := LineEdit.new()
var save_button := Button.new()
## The preset the menu shows as chosen, or "".
var chosen := ""


## Builds the controls; call once, after the callables are set.
func build() -> void:
	title.text = TITLE_TEXT
	add_child(title)
	var pick_row := HBoxContainer.new()
	menu.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	menu.item_selected.connect(choose)
	pick_row.add_child(menu)
	delete_button.text = DELETE_TEXT
	delete_button.pressed.connect(delete_chosen)
	pick_row.add_child(delete_button)
	add_child(pick_row)
	var save_row := HBoxContainer.new()
	name_edit.placeholder_text = NAME_HINT_TEXT
	name_edit.max_length = TrackSession.preset_name_limit()
	name_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_edit.text_submitted.connect(func(_text: String) -> void: save_named())
	save_row.add_child(name_edit)
	save_button.text = SAVE_TEXT
	save_button.tooltip_text = SAVE_TOOLTIP
	save_button.pressed.connect(save_named)
	save_row.add_child(save_button)
	add_child(save_row)
	refresh()


## Rebuilds the menu from the saved names, keeping the chosen preset if it still exists.
func refresh() -> void:
	var saved: PackedStringArray = names_fn.call()
	menu.clear()
	menu.add_item(PLACEHOLDER_TEXT)
	for saved_name in saved:
		menu.add_item(saved_name)
	var index := saved.find(chosen)
	chosen = chosen if index >= 0 else ""
	menu.select(PLACEHOLDER_INDEX if index < 0 else index + 1)
	delete_button.disabled = chosen == ""
	delete_button.tooltip_text = NOTHING_CHOSEN_TEXT if chosen == "" else ""


## Applies the preset at menu `index` (the placeholder does nothing).
func choose(index: int) -> void:
	if index == PLACEHOLDER_INDEX:
		chosen = ""
		refresh()
		return
	chosen = menu.get_item_text(index)
	delete_button.disabled = false
	finished.emit(apply_fn.call(chosen))


## Saves the card's current look under the typed name.
func save_named() -> void:
	var preset_name := name_edit.text.strip_edges()
	var error: String = save_fn.call(preset_name)
	if error == "":
		chosen = preset_name
		name_edit.text = ""
		refresh()
	finished.emit(error)


## Deletes the chosen preset.
func delete_chosen() -> void:
	if chosen == "":
		return
	var error: String = delete_fn.call(chosen)
	if error == "":
		chosen = ""
		refresh()
	finished.emit(error)
