## Unit tests for ui/shell/command_palette.gd.
extends "res://tests/unit_test.gd"

const CommandPalette := preload("res://ui/shell/command_palette.gd")

var _ran: Array = []


func _entries() -> Array:
	return [
		{"label": "Kerbs", "hint": "Tool · K", "action": func() -> void: _ran.append("kerbs")},
		{"label": "Walls", "hint": "Tool · W", "action": func() -> void: _ran.append("walls")},
		{"label": "Kerb 1", "hint": "Kerb", "action": func() -> void: _ran.append("kerb 1")},
	]


func _palette() -> PopupPanel:
	var palette: PopupPanel = add(CommandPalette.new())
	palette.open(_entries())
	return palette


## A key press for `keycode`.
static func _press(keycode: Key) -> InputEventKey:
	var event := InputEventKey.new()
	event.keycode = keycode
	event.pressed = true
	return event


func test_open_lists_everything_and_selects_the_first() -> void:
	var palette := _palette()
	check(palette.visible and palette.list.item_count == 3, "not listed")
	check(palette.list.is_selected(0) and palette.list.get_item_text(0).contains("Tool · K"), "first row")


func test_typing_filters_the_list() -> void:
	var palette := _palette()
	palette.search.text = "kerb"
	palette.show_matches()
	check(palette.shown.size() == 2, "filtered %d" % palette.shown.size())
	palette.search.text = "zzz"
	palette.show_matches()
	check(palette.list.item_count == 0 and not palette.run_selected(), "nothing to run")
	palette.move_choice(1)


func test_arrows_move_the_choice_and_enter_runs_it() -> void:
	var palette := _palette()
	palette._on_search_key(_press(KEY_DOWN))
	check(palette.list.is_selected(1), "down")
	palette._on_search_key(_press(KEY_UP))
	palette._on_search_key(_press(KEY_UP))
	check(palette.list.is_selected(0), "stays at the top")
	palette._on_search_key(InputEventMouseButton.new())
	palette.move_choice(1)
	check(palette.run_selected() and _ran == ["walls"] and not palette.visible, "enter")


func test_run_at_refuses_rows_out_of_range() -> void:
	var palette := _palette()
	check(not palette.run_at(9) and not palette.run_at(-1), "out of range ran")
	check(palette.run_at(2) and _ran == ["kerb 1"], "click")
