## The element list (TRK-1): every element in driving order with a short summary.
## Clicking one selects it. Buttons add an element at the end, insert one before
## the selection (or at the start), and delete the selection.
extends "res://ui/panel.gd"

## Rows the list always has room for.
const MIN_ROWS := 10
## Most rows the list grows to; the card scrolls beyond what fits the window (U-08).
const MAX_ROWS := 60
## Height of one row, pixels, used to size the list.
const ROW_PX := 24

var list := ItemList.new()
var add_menu := MenuButton.new()
var insert_menu := MenuButton.new()
var delete_button := Button.new()


## Type names with a capital, for menus.
static func kind_label(kind: String) -> String:
	return kind.capitalize()


func _build() -> void:
	add_child(heading("Elements"))
	list.item_selected.connect(select)
	var row := HBoxContainer.new()
	add_menu.text = "Add at end"
	insert_menu.text = "Insert before"
	delete_button.text = "Delete"
	for menu: MenuButton in [add_menu, insert_menu]:
		menu.flat = false
		for kind in TrackSession.kind_names():
			menu.get_popup().add_item(kind_label(kind))
		row.add_child(menu)
	add_menu.get_popup().index_pressed.connect(func(i: int) -> void: add_at_end(i))
	insert_menu.get_popup().index_pressed.connect(func(i: int) -> void: insert_before(i))
	delete_button.pressed.connect(delete_selected)
	row.add_child(delete_button)
	# The buttons come first and the list below them, so they stay put as the list grows.
	add_child(row)
	add_child(list)


## Height of a list of `count` rows: it grows with the track up to MAX_ROWS.
static func list_height(count: int) -> float:
	return clampi(count, MIN_ROWS, MAX_ROWS) * ROW_PX


## Selects the element in row `index`; a selection is not an edit, so it is not exported.
func select(index: int) -> void:
	session.select(index)
	selection_changed.emit()


## Adds an element of the `kind_index`-th type at the open end.
func add_at_end(kind_index: int) -> bool:
	return report(session.append(TrackSession.kind_names()[kind_index]))


## Inserts an element of the `kind_index`-th type before the selection; at the start when the first (or nothing) is selected.
func insert_before(kind_index: int) -> bool:
	var kind: String = TrackSession.kind_names()[kind_index]
	var at: int = session.selected()
	return report(session.prepend(kind) if at <= 0 else session.insert(kind, at))


## Deletes the selected element.
func delete_selected() -> bool:
	return report(session.remove(session.selected()))


func refresh() -> void:
	list.clear()
	list.custom_minimum_size.y = list_height(session.element_count())
	for i in session.element_count():
		list.add_item(Units.convert_text("%d. %s" % [i + 1, session.summary(i)]))
	var selected: int = session.selected()
	if selected >= 0:
		list.select(selected)
		list.ensure_current_is_visible()
	else:
		list.deselect_all()
	delete_button.disabled = selected < 0
