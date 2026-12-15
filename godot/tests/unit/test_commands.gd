## Unit tests for ui/shell/commands.gd.
extends "res://tests/unit_test.gd"

const Commands := preload("res://ui/shell/commands.gd")

var _runs := 0


func _count() -> void:
	_runs += 1


## A key press for `keycode` with the given modifiers.
static func _press(keycode: Key, ctrl := false, shift := false, meta := false, alt := false) -> InputEventKey:
	var event := InputEventKey.new()
	event.keycode = keycode
	event.pressed = true
	event.ctrl_pressed = ctrl
	event.shift_pressed = shift
	event.meta_pressed = meta
	event.alt_pressed = alt
	return event


func test_add_find_and_menus_keep_order() -> void:
	var commands := Commands.new()
	commands.add("a", "A", "File")
	commands.add("b", "B", "Edit")
	commands.add("c", "C", "File")
	commands.add("d", "D", "")
	check(commands.all().size() == 4, "all")
	check(commands.find("c").label == "C" and commands.find("x") == null, "find")
	check(commands.menus() == PackedStringArray(["File", "Edit"]), "menus %s" % commands.menus())
	check(commands.in_menu("File").map(func(c: RefCounted) -> String: return c.id) == ["a", "c"], "in menu")


func test_keys_match_with_ctrl_or_cmd_and_exact_shift() -> void:
	var save := Commands.Command.new()
	save.key = KEY_S
	save.command = true
	check(save.matches(_press(KEY_S, true)), "ctrl")
	check(save.matches(_press(KEY_S, false, false, true)), "cmd")
	check(not save.matches(_press(KEY_S)), "no ctrl")
	check(not save.matches(_press(KEY_S, true, true)), "shift is not save")
	check(not save.matches(_press(KEY_S, true, false, false, true)), "alt")
	check(not save.matches(_press(KEY_O, true)), "other key")
	var none := Commands.Command.new()
	check(not none.matches(_press(KEY_NONE)), "keyless never matches")


func test_shortcut_text_and_event() -> void:
	var entry := Commands.Command.new()
	check(entry.shortcut() == null and entry.key_event() == null and entry.shortcut_text() == "", "no key")
	entry.key = KEY_K
	check(entry.shortcut_text() == "K", entry.shortcut_text())
	entry.command = true
	entry.shift = true
	check(entry.shortcut_text().contains("Shift") and entry.shortcut_text().ends_with("K"), entry.shortcut_text())
	check(entry.shortcut().events.size() == 1, "shortcut events")


func test_enabled_and_submenu_entries() -> void:
	var entry := Commands.Command.new()
	check(entry.is_enabled() and not entry.is_submenu() and entry.entries().is_empty(), "defaults")
	entry.enabled = func() -> bool: return false
	check(not entry.is_enabled(), "disabled")
	entry.items = func() -> Array: return [{"label": "x"}]
	check(entry.is_submenu() and entry.entries().size() == 1, "submenu")


func test_matching_and_run_skip_disabled_commands() -> void:
	var commands := Commands.new()
	var off := commands.add("off", "Off", "File", _count)
	off.key = KEY_K
	off.enabled = func() -> bool: return false
	var on := commands.add("on", "On", "File", _count)
	on.key = KEY_K
	check(commands.matching(_press(KEY_K)) == on, "skips disabled")
	check(commands.matching(_press(KEY_J)) == null, "no match")
	check(not commands.run("off") and _runs == 0, "ran disabled")
	check(commands.run("on") and _runs == 1, "did not run")
	check(not commands.run("missing"), "missing")
	commands.add("empty", "Empty", "File")
	check(not commands.run("empty"), "no action")


func test_for_palette_skips_submenus_and_hidden_commands() -> void:
	var commands := Commands.new()
	commands.add("a", "A", "File")
	commands.add("sub", "Sub", "File").items = func() -> Array: return []
	commands.add("hidden", "Hidden", "").in_palette = false
	check(commands.for_palette().map(func(c: RefCounted) -> String: return c.id) == ["a"], "palette list")
