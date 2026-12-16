## The Timing card (T-024, SURF-5): everything about timing a lap. It places the
## start/finish line (T-139) and, optionally, a separate timing and scoring line for
## tracks that start the race on one line and time laps on another (T-140). It also
## holds the lap's sector lines, where AC splits a lap into timed sectors (the AC_TIME_1
## and AC_TIME_2 gates), counted from the timing line (T-138). A track starts timed
## automatically, at a third and two thirds of the lap; "Add automatic sectors" (T-137)
## turns those into two lines to move. Turning editing on shows the lines' handles on
## the map; "Add sector line" places one where the road is next clicked (at most
## TrackSession.max_sector_lines()), a line can be dragged along the road or removed,
## and "Use automatic sectors" goes back to the thirds. Drags on the map come here as
## edits too.
extends "res://ui/panel.gd"

## Words shown in the card.
const AUTOMATIC_TEXT := "Automatic: sectors end at a third and two thirds of the lap"
const ONE_SECTOR_TEXT := "One sector: timed at the start/finish line only"
const COUNT_TEXT := "%d of %d sector lines placed"
const ADD_TEXT := "Add sector line"
const ADDING_TEXT := "Click the road to place it"
const REMOVE_TEXT := "Remove sector line"
const AUTOMATIC_BUTTON_TEXT := "Use automatic sectors"
const ADD_AUTOMATIC_TEXT := "Add automatic sectors"
const ROW_TEXT := "Sector line %d · %.0f m from the start/finish"
const ROW_TIMING_TEXT := "Sector line %d · %.0f m from the timing line"
const HINT_TEXT := "AC times each lap from the timing line and up to %d sector lines. Drag a line along the road to move it; keep lines at least %.0f m from each other and from the timing line."
## The start/finish section.
const START_HEADING := "Start/finish line"
const START_AUTOMATIC_TEXT := "Automatic: on the longest straight of the lap"
const START_CHOSEN_TEXT := "On straight %d. Drag the checkered line to slide it."
const PLACE_START_TEXT := "Place start/finish"
const PLACING_START_TEXT := "Click a straight to place it"
const AUTOMATIC_START_TEXT := "Automatic start/finish"
## The separate timing line section.
const TIMING_HEADING := "Timing and scoring line"
const TIMING_SAME_TEXT := "One line: laps are timed on the start/finish line"
const TIMING_SEPARATE_TEXT := "Separate: laps are timed %.0f m past the start line"
const PLACE_TIMING_TEXT := "Add separate timing line"
const MOVE_TIMING_TEXT := "Move timing line"
const PLACING_TIMING_TEXT := "Click the road to place it"
const SAME_LINE_TEXT := "Use the start/finish line"
const TIMING_HINT_TEXT := "Some tracks start the race on one line and time laps on another, as at Circuit of the Americas. Sectors count from the timing line."

var start_label := Label.new()
var place_start_button := Button.new()
var automatic_start_button := Button.new()
var timing_label := Label.new()
var place_timing_button := Button.new()
var same_line_button := Button.new()
var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_automatic_button := Button.new()
var add_button := Button.new()
var line_list := VBoxContainer.new()
var remove_button := Button.new()
var automatic_button := Button.new()
var hint := Label.new()
## The selected line's id, or empty.
var selected_line := ""


func _build() -> void:
	add_child(heading("Timing"))
	_build_start_section()
	_build_timing_section()
	add_child(heading("Sector lines"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit sector lines"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_automatic_button.text = ADD_AUTOMATIC_TEXT
	add_automatic_button.tooltip_text = "Place two sector lines at a third and two thirds of the lap, ready to move."
	add_automatic_button.pressed.connect(add_automatic)
	add_child(add_automatic_button)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(on: bool) -> void: _mode_pressed(add_button, on))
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


## The start/finish controls: where it is, placing it by a click, and automatic placement.
func _build_start_section() -> void:
	add_child(heading(START_HEADING))
	reserve_lines(start_label)
	add_child(start_label)
	place_start_button.toggle_mode = true
	place_start_button.text = PLACE_START_TEXT
	place_start_button.toggled.connect(func(on: bool) -> void: _mode_pressed(place_start_button, on))
	add_child(place_start_button)
	automatic_start_button.text = AUTOMATIC_START_TEXT
	automatic_start_button.pressed.connect(use_automatic_start)
	add_child(automatic_start_button)


## The separate timing line controls: where it is, placing it by a click, and going back
## to one line.
func _build_timing_section() -> void:
	add_child(heading(TIMING_HEADING))
	reserve_lines(timing_label)
	add_child(timing_label)
	place_timing_button.toggle_mode = true
	place_timing_button.text = PLACE_TIMING_TEXT
	place_timing_button.toggled.connect(func(on: bool) -> void: _mode_pressed(place_timing_button, on))
	add_child(place_timing_button)
	same_line_button.text = SAME_LINE_TEXT
	same_line_button.pressed.connect(use_start_line_for_timing)
	add_child(same_line_button)
	var timing_hint := Label.new()
	timing_hint.text = TIMING_HINT_TEXT
	timing_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	timing_hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(timing_hint)


## One click-to-place button was switched: only one placing mode is on at a time.
func _mode_pressed(button: Button, on: bool) -> void:
	if on:
		for other: Button in [add_button, place_start_button, place_timing_button]:
			if other != button:
				other.set_pressed_no_signal(false)
	selection_changed.emit()


## Whether sector lines can be picked and dragged on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a sector line.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Whether the next map click places the start/finish.
func placing_start() -> bool:
	return editing() and place_start_button.button_pressed


## Whether the next map click places the separate timing line.
func placing_timing() -> bool:
	return editing() and place_timing_button.button_pressed


## Turns editing on or off; turning it off drops the selection and any pending click.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_line = ""
		for button: Button in [add_button, place_start_button, place_timing_button]:
			button.set_pressed_no_signal(false)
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


## Places the start/finish on the straight at map position `at` and ends placing.
func place_start(at: Vector2) -> bool:
	place_start_button.set_pressed_no_signal(false)
	return report(session.place_start_at(at))


## Goes back to automatic start/finish placement.
func use_automatic_start() -> bool:
	return report(session.set_start_element(-1))


## Puts the separate timing line at map position `at` and ends placing.
func place_timing_line(at: Vector2) -> bool:
	place_timing_button.set_pressed_no_signal(false)
	return report(session.set_timing_line_at(at))


## Drags the separate timing line to map position `at`.
func move_timing_line(at: Vector2) -> bool:
	return report(session.set_timing_line_at(at))


## Makes the start/finish line the timing line again.
func use_start_line_for_timing() -> bool:
	return report(session.clear_timing_line())


## Places the automatic sectors as two lines to move (T-137).
func add_automatic() -> bool:
	selected_line = ""
	return report(session.add_automatic_sectors())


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
	_refresh_start()
	_refresh_timing_line()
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
	add_automatic_button.disabled = not editing()
	_show_list(lines)


## Shows where the start/finish is and what its buttons can do.
func _refresh_start() -> void:
	var at: int = session.start_element()
	start_label.text = START_AUTOMATIC_TEXT if at < 0 else START_CHOSEN_TEXT % (at + 1)
	automatic_start_button.disabled = at < 0
	place_start_button.disabled = not editing()
	place_start_button.text = PLACING_START_TEXT if placing_start() else PLACE_START_TEXT


## Shows whether the track has a separate timing line and what its buttons can do.
func _refresh_timing_line() -> void:
	var view: Dictionary = session.timing_line_view()
	var separate := not view.is_empty()
	timing_label.text = Units.convert_text(TIMING_SEPARATE_TEXT % view["past_start"]) if separate else TIMING_SAME_TEXT
	same_line_button.disabled = not separate
	place_timing_button.disabled = not editing()
	var idle := MOVE_TIMING_TEXT if separate else PLACE_TIMING_TEXT
	place_timing_button.text = PLACING_TIMING_TEXT if placing_timing() else idle


## Rebuilds the line list: one button per line, the selected one pressed.
func _show_list(lines: Array) -> void:
	for child in line_list.get_children():
		line_list.remove_child(child)
		child.queue_free()
	var separate_timing: bool = not session.timing_line_view().is_empty()
	for line: Dictionary in lines:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		var row_text := ROW_TIMING_TEXT if separate_timing else ROW_TEXT
		button.text = Units.convert_text(row_text % [line["number"], line["from_timing"]])
		# A long row is cut to the card's width rather than widening the card, which
		# would re-wrap every label above and move the buttons (L-14).
		button.clip_text = true
		button.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		button.tooltip_text = button.text
		button.set_pressed_no_signal(line["id"] == selected_line)
		var id: String = line["id"]
		button.pressed.connect(func() -> void: select_line(id))
		line_list.add_child(button)
