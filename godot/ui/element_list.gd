## The element list (TRK-1): every element in driving order with a short summary.
## Clicking one selects it. Buttons add an element at the end, insert one before
## the selection (or at the start), delete, duplicate or move the selection up or
## down (U-06), and split a selected straight in two (U-06): "Split here" puts a
## marker across the road that is dragged along the straight (or typed in the box),
## and "Split" cuts there.
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")

## Rows the list always has room for.
const MIN_ROWS := 10
## Most rows the list grows to; the card scrolls beyond what fits the window (U-08).
const MAX_ROWS := 60
## Height of one row, pixels, used to size the list.
const ROW_PX := 24
## Where a split marker starts: the middle of the straight.
const SPLIT_START_FRACTION := 0.5
## Step of the split distance box, metres.
const SPLIT_STEP_M := 0.5
## The element type that can be split.
const SPLIT_KIND := "straight"
const SPLIT_HINT := "Drag the marker along the road, or type where to cut."

var list := ItemList.new()
var add_menu := MenuButton.new()
var insert_menu := MenuButton.new()
var delete_button := Button.new()
var duplicate_button := Button.new()
var up_button := Button.new()
var down_button := Button.new()
var split_button := Button.new()
var split_row := VBoxContainer.new()
var split_spin: SpinBox = UnitSpin.new()
var split_confirm := Button.new()
## How far along the selected straight the split marker is (0 to 1), while splitting.
var split_fraction := SPLIT_START_FRACTION
## The element split mode was started for; choosing another element ends it.
var _split_for := -1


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
	add_child(_build_arrange_row())
	_build_split_row()
	add_child(list)


## The row of buttons that rearrange the selection: duplicate, up, down and split.
func _build_arrange_row() -> HBoxContainer:
	var row := HBoxContainer.new()
	duplicate_button.text = "Duplicate"
	duplicate_button.pressed.connect(duplicate_selected)
	up_button.text = "Up"
	up_button.tooltip_text = "Move the element earlier in the lap"
	up_button.pressed.connect(move_selected.bind(-1))
	down_button.text = "Down"
	down_button.tooltip_text = "Move the element later in the lap"
	down_button.pressed.connect(move_selected.bind(1))
	split_button.text = "Split here"
	split_button.toggle_mode = true
	split_button.tooltip_text = "Cut the selected straight in two where the marker is"
	split_button.toggled.connect(func(on: bool) -> void: set_splitting(on))
	for button: Button in [duplicate_button, up_button, down_button, split_button]:
		row.add_child(button)
	return row


## The split controls, shown while splitting: a hint, the distance box and "Split".
func _build_split_row() -> void:
	var hint := Label.new()
	hint.text = SPLIT_HINT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	split_row.add_child(hint)
	var row := HBoxContainer.new()
	split_spin.set_metric_range(TrackSession.min_split_length(), TrackSession.min_split_length(), SPLIT_STEP_M)
	split_spin.metric_changed.connect(set_split_distance)
	split_confirm.text = "Split"
	split_confirm.pressed.connect(split_selected)
	row.add_child(split_spin)
	row.add_child(split_confirm)
	split_row.add_child(row)
	split_row.visible = false
	add_child(split_row)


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


## Duplicates the selected element, straight after itself.
func duplicate_selected() -> bool:
	return report(session.duplicate_element(session.selected()))


## Moves the selected element `step` places along the list (-1 up, 1 down); it stays selected.
func move_selected(step: int) -> bool:
	var at: int = session.selected()
	return report(session.move_element(at, at + step))


## Whether the selected element is a straight, which can be split.
func can_split() -> bool:
	var at: int = session.selected()
	return at >= 0 and session.kind_name(at) == SPLIT_KIND


## Turns split mode on or off. On, the marker starts in the middle of the selected straight.
func set_splitting(on: bool) -> void:
	on = on and can_split()
	split_button.set_pressed_no_signal(on)
	split_fraction = SPLIT_START_FRACTION
	selection_changed.emit()


## Whether the marker is showing: split mode is on for a selected straight.
func splitting() -> bool:
	return split_button.button_pressed and can_split()


## Metres from the start of the selected straight to the marker.
func split_distance() -> float:
	return split_fraction * _straight_length()


## Moves the marker to `metres` from the start of the selected straight.
func set_split_distance(metres: float) -> void:
	var length := _straight_length()
	if length > 0.0:
		split_fraction = clampf(metres / length, 0.0, 1.0)
		selection_changed.emit()


## Moves the marker to the road point nearest map position `at` (a drag on the map).
func split_to_point(at: Vector2) -> void:
	var fraction: float = session.split_fraction_at(session.selected(), at)
	if fraction >= 0.0:
		split_fraction = fraction
		selection_changed.emit()


## The marker as `{left, right}` map points, or empty when not splitting.
func split_marker() -> Dictionary:
	if not splitting():
		return {}
	return session.split_marker(session.selected(), split_fraction)


## Cuts the selected straight at the marker, and leaves split mode.
func split_selected() -> bool:
	var done := report(session.split_element(session.selected(), split_fraction))
	if done:
		set_splitting(false)
	return done


## The selected straight's length, metres; 0 when no straight is selected.
func _straight_length() -> float:
	if not can_split():
		return 0.0
	for field: Dictionary in session.fields(session.selected()):
		if field["name"] == TrackSession.length_field():
			return field["value"]
	return 0.0


## Shows or hides the split controls and keeps the distance box in step with the marker.
func _refresh_split() -> void:
	var selected: int = session.selected()
	if selected != _split_for:
		_split_for = selected
		split_button.set_pressed_no_signal(false)
		split_fraction = SPLIT_START_FRACTION
	var on := splitting()
	if split_button.button_pressed and not on:
		split_button.set_pressed_no_signal(false)
	split_row.visible = on
	split_button.disabled = not can_split()
	if on:
		var length := _straight_length()
		var minimum := TrackSession.min_split_length()
		split_spin.set_metric_range(minimum, maxf(minimum, length - minimum), SPLIT_STEP_M)
		split_spin.show_metric(split_distance())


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
	duplicate_button.disabled = selected < 0
	up_button.disabled = selected <= 0
	down_button.disabled = selected < 0 or selected >= session.element_count() - 1
	_refresh_split()
