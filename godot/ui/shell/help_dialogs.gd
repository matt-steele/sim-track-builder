## The Help menu's dialogs: the keyboard shortcuts (listed from the command list, so
## they can never go stale) and About.
extends RefCounted

## Title and size of the shortcuts dialog.
const SHORTCUTS_TITLE := "Keyboard shortcuts"
const SHORTCUTS_SIZE := Vector2i(460, 520)
## Title and size of the message history dialog.
const HISTORY_TITLE := "Message history"
const HISTORY_SIZE := Vector2i(520, 360)
## Map keys that are not commands (the map handles them itself).
const MAP_KEYS := [["Q / E", "Turn the map"], ["Drag, wheel, pinch", "Pan and zoom the map"]]
## About text; %s is the core library's version.
const ABOUT_TEXT := "Sim Track Builder\nA track authoring tool for Formula Libre and Assetto Corsa.\nCore %s"


## [key text, label] for every command with a key, in list order, then the map keys.
static func shortcut_rows(commands: RefCounted) -> Array:
	var rows := []
	for entry: RefCounted in commands.all():
		if entry.shortcut_text() != "" and entry.menu != "":
			rows.append([entry.shortcut_text(), entry.label])
	rows.append_array(MAP_KEYS)
	return rows


## A dialog listing the shortcuts in two columns.
static func shortcuts_dialog(commands: RefCounted) -> AcceptDialog:
	var dialog := AcceptDialog.new()
	dialog.title = SHORTCUTS_TITLE
	dialog.size = SHORTCUTS_SIZE
	var scroll := ScrollContainer.new()
	var grid := GridContainer.new()
	grid.columns = 2
	for row: Array in shortcut_rows(commands):
		for text: String in [row[1], row[0]]:
			var label := Label.new()
			label.text = text
			label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			grid.add_child(label)
	scroll.add_child(grid)
	grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	dialog.add_child(scroll)
	return dialog


## The About dialog.
static func about_dialog() -> AcceptDialog:
	var dialog := AcceptDialog.new()
	dialog.title = "About"
	dialog.dialog_text = ABOUT_TEXT % TrackSession.core_version()
	return dialog


## The message history dialog: every status message so far, newest first (B-05).
static func history_dialog(log: RefCounted) -> AcceptDialog:
	var dialog := AcceptDialog.new()
	dialog.title = HISTORY_TITLE
	dialog.size = HISTORY_SIZE
	var scroll := ScrollContainer.new()
	var label := Label.new()
	label.text = log.text()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(label)
	dialog.add_child(scroll)
	return dialog
