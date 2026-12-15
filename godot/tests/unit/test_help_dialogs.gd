## Unit tests for ui/shell/help_dialogs.gd.
extends "res://tests/unit_test.gd"

const HelpDialogs := preload("res://ui/shell/help_dialogs.gd")
const Commands := preload("res://ui/shell/commands.gd")
const StatusLog := preload("res://ui/shell/status_log.gd")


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


func test_history_dialog_lists_the_messages_newest_first() -> void:
	var log := StatusLog.new()
	var empty: AcceptDialog = add(HelpDialogs.history_dialog(log))
	check(empty.title == HelpDialogs.HISTORY_TITLE, "title")
	check(_history_text(empty) == StatusLog.EMPTY_TEXT, "empty text")
	log.add("old", false, "09:00:00")
	log.add("new", true, "09:00:01")
	var dialog: AcceptDialog = add(HelpDialogs.history_dialog(log))
	var text := _history_text(dialog)
	check(text.begins_with("09:00:01  Error: new") and text.ends_with("old"), text)


## The text of the history dialog's own label (not the dialog's built-in one).
func _history_text(dialog: AcceptDialog) -> String:
	var scroll: ScrollContainer = dialog.find_children("*", "ScrollContainer", true, false)[0]
	return (scroll.get_child(0) as Label).text


func test_getting_started_lists_the_numbered_steps() -> void:
	var dialog: AcceptDialog = add(HelpDialogs.getting_started_dialog())
	check(dialog.title == HelpDialogs.START_TITLE, "title")
	# Only the step labels, not the dialog's own (empty) message label.
	var scroll := dialog.find_children("*", "ScrollContainer", true, false)[0]
	var labels := scroll.find_children("*", "Label", true, false)
	check(labels.size() == HelpDialogs.START_STEPS.size(), "step count %d" % labels.size())
	check((labels[0] as Label).text.begins_with("1.  "), "first number")
	check((labels[labels.size() - 1] as Label).text.begins_with("%d.  " % labels.size()), "last number")
