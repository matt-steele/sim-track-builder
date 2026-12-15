## The Timing card (T-024, SURF-5): the lap's sector lines, where AC splits a lap into
## timed sectors (the AC_TIME_1 and AC_TIME_2 gates). A track starts timed
## automatically, at a third and two thirds of the lap. Turning editing on shows the
## lines' handles on the map; "Add sector line" places one where the road is next
## clicked (at most TrackSession.max_sector_lines()), a line can be dragged along the
## road or removed, and "Use automatic sectors" goes back to the thirds. Drags on the
## map come here as edits too.
extends "res://ui/panel.gd"

## Words shown in the card.
const AUTOMATIC_TEXT := "Automatic: sectors end at a third and two thirds of the lap"
const ONE_SECTOR_TEXT := "One sector: timed at the start/finish line only"
const COUNT_TEXT := "%d of %d sector lines placed"
const ADD_TEXT := "Add sector line"
const ADDING_TEXT := "Click the road to place it"
const REMOVE_TEXT := "Remove sector line"
const AUTOMATIC_BUTTON_TEXT := "Use automatic sectors"
const ROW_TEXT := "Sector line %d · %.0f m along the layout"
const HINT_TEXT := "AC times each lap from the start/finish line and up to %d sector lines. Drag a line along the road to move it; keep lines at least %.0f m from each other and from the start line."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var line_list := VBoxContainer.new()
var remove_button := Button.new()
var automatic_button := Button.new()
var hint := Label.new()
## The selected line's id, or empty.
var selected_line := ""


func _build() -> void:
	add_child(heading("Timing"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit sector lines"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	remove_button.text = REMOVE_TEXT
	remove_button.pressed.connect(remove_selected)
	add_child(remove_button)
	automatic_button.text = AUTOMATIC_BUTTON_TEXT
	automatic_button.pressed.connect(use_automatic)
	add_child(automatic_button)
	# The list comes after every button, so the buttons stay put as lines are added.
	add_child(line_list)
	hint.text = HINT_TEXT % [TrackSession.max_sector_lines(), TrackSession.min_sector_gap()]
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether sector lines can be picked and dragged on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a sector line.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_line = ""
		add_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects sector line `id`.
func select_line(id: String) -> void:
	selected_line = id
	selection_changed.emit()


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_line = ""


## Adds a sector line at map position `at`, selects it and ends adding.
func add_line(at: Vector2) -> bool:
	var result: Dictionary = session.add_sector_line_at(at)
	add_button.set_pressed_no_signal(false)
	if result["id"] == "":
		return report(result["error"])
	selected_line = result["id"]
	return report("")


## Drags sector line `id` to map position `at`.
func move_line(id: String, at: Vector2) -> bool:
	return report(session.move_sector_line(id, at))


## Removes the selected sector line.
func remove_selected() -> bool:
	var id := selected_line
	selected_line = ""
	return report(session.remove_sector_line(id))


## Drops every placed line and times the lap automatically again.
func use_automatic() -> bool:
	selected_line = ""
	return report(session.use_automatic_sectors())


## The words describing the timing: automatic, one sector, or how many lines.
static func summary(automatic: bool, count: int, most: int) -> String:
	if automatic:
		return AUTOMATIC_TEXT
	if count == 0:
		return ONE_SECTOR_TEXT
	return COUNT_TEXT % [count, most]


func refresh() -> void:
	# A line that is gone (removed or undone) cannot stay selected.
	var lines: Array = session.sector_lines()
	if not lines.any(func(l: Dictionary) -> bool: return l["id"] == selected_line):
		selected_line = ""
	var automatic: bool = session.sectors_automatic()
	var most: int = TrackSession.max_sector_lines()
	state_label.text = summary(automatic, lines.size(), most)
	add_button.disabled = not editing() or lines.size() >= most
	if add_button.disabled:
		add_button.set_pressed_no_signal(false)
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	remove_button.disabled = selected_line == ""
	automatic_button.disabled = automatic
	_show_list(lines)


## Rebuilds the line list: one button per line, the selected one pressed.
func _show_list(lines: Array) -> void:
	for child in line_list.get_children():
		line_list.remove_child(child)
		child.queue_free()
	for line: Dictionary in lines:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text = Units.convert_text(ROW_TEXT % [line["number"], line["s"]])
		button.set_pressed_no_signal(line["id"] == selected_line)
		var id: String = line["id"]
		button.pressed.connect(func() -> void: select_line(id))
		line_list.add_child(button)
