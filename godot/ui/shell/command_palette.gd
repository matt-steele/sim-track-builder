## The command palette (Ctrl+K): a search box over a list of tools, commands and
## objects on the track. Typing filters the list (ui/shell/palette_search.gd), Up
## and Down move the choice, Enter or a click runs it, Esc closes.
extends PopupPanel

const EditorTheme := preload("res://ui/editor_theme.gd")
const PaletteSearch := preload("res://ui/shell/palette_search.gd")

## Size of the palette, pixels.
const PALETTE_SIZE := Vector2i(520, 380)
## Placeholder in the search box.
const PLACEHOLDER := "Search tools, commands and objects..."
## Each row: the label, then its kind or key in muted brackets.
const ROW_TEXT := "%s    %s"

var search := LineEdit.new()
var list := ItemList.new()
## Every entry: {label, hint, action}; set by `open`.
var entries: Array = []
## The entries matching the search, in list order.
var shown: Array = []


func _init() -> void:
	size = PALETTE_SIZE
	add_theme_stylebox_override("panel", EditorTheme.floating(EditorTheme.PADDING_CONTROL_X))
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	add_child(column)
	search.placeholder_text = PLACEHOLDER
	search.text_changed.connect(func(_text: String) -> void: show_matches())
	search.gui_input.connect(_on_search_key)
	search.text_submitted.connect(func(_text: String) -> void: run_selected())
	column.add_child(search)
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	list.item_activated.connect(run_at)
	column.add_child(list)


## Shows the palette over `entries` with an empty search, ready to type.
func open(palette_entries: Array) -> void:
	entries = palette_entries
	search.text = ""
	show_matches()
	popup_centered()
	search.grab_focus()


## Lists the entries matching the search, best first, and selects the first.
func show_matches() -> void:
	shown = PaletteSearch.filter(search.text, entries)
	list.clear()
	for entry: Dictionary in shown:
		list.add_item(ROW_TEXT % [entry["label"], entry.get("hint", "")])
	if not shown.is_empty():
		list.select(0)


## Up and Down in the search box move the choice in the list.
func _on_search_key(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed:
		return
	if key.keycode == KEY_DOWN or key.keycode == KEY_UP:
		move_choice(1 if key.keycode == KEY_DOWN else -1)
		search.accept_event()


## Moves the chosen row by `step`, staying in the list.
func move_choice(step: int) -> void:
	if shown.is_empty():
		return
	var at := list.get_selected_items()[0] if list.is_anything_selected() else 0
	at = clampi(at + step, 0, shown.size() - 1)
	list.select(at)
	list.ensure_current_is_visible()


## Runs the chosen row. Returns true if something ran.
func run_selected() -> bool:
	if not list.is_anything_selected():
		return false
	return run_at(list.get_selected_items()[0])


## Closes the palette and runs row `index`. Returns true if it ran.
func run_at(index: int) -> bool:
	if index < 0 or index >= shown.size():
		return false
	hide()
	var action: Callable = shown[index]["action"]
	action.call()
	return true
