## Unit tests for ui/shell/help_dialogs.gd.
extends "res://tests/unit_test.gd"

const HelpDialogs := preload("res://ui/shell/help_dialogs.gd")
const Commands := preload("res://ui/shell/commands.gd")


func _commands() -> RefCounted:
	var commands: RefCounted = Commands.new()
	var save: RefCounted = commands.add("save", "Save", "File")
	save.key = KEY_S
	save.command = true
	commands.add("about", "About", "Help")
	var hidden: RefCounted = commands.add("redo_alt", "Redo", "")
	hidden.key = KEY_Y
	return commands


func test_shortcut_rows_list_keyed_menu_commands_then_map_keys() -> void:
	var rows := HelpDialogs.shortcut_rows(_commands())
	check(rows.size() == 1 + HelpDialogs.MAP_KEYS.size(), "rows %s" % [rows])
	check(rows[0][1] == "Save" and rows[0][0].ends_with("S"), "save row")


func test_dialogs_are_built() -> void:
	var shortcuts: AcceptDialog = add(HelpDialogs.shortcuts_dialog(_commands()))
	var grid: GridContainer = shortcuts.find_children("*", "GridContainer", true, false)[0]
	check(grid.get_child_count() == 2 * (1 + HelpDialogs.MAP_KEYS.size()), "grid cells")
	var about: AcceptDialog = add(HelpDialogs.about_dialog())
	check(about.dialog_text.contains(TrackSession.core_version()), "version")
