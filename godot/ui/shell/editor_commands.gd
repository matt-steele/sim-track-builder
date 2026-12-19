## The editor's commands (C+ menu bar): what File, Edit, View and Help hold, with
## their keys. Built once from the editor window, whose methods do the work, so
## this file is only the list: names, menus, keys and when each is enabled.
extends RefCounted

const Commands := preload("res://ui/shell/commands.gd")
const MapArea := preload("res://ui/map_area.gd")
const MapLayers := preload("res://ui/map_layers.gd")
const Tools := preload("res://ui/shell/tools.gd")
const ExportPresets := preload("res://ui/shell/export_presets.gd")

## Menu titles, in menu bar order.
const FILE := "File"
const EDIT := "Edit"
const VIEW := "View"
const TOOLS := "Tools"
const HELP := "Help"
## Ids of the view commands, in MapArea.View order.
const VIEW_IDS := ["view_map", "view_elevation", "view_preview"]
## Label of File > Export again; %s is the name of the preset it repeats.
const EXPORT_AGAIN_TEXT := "Export again (%s)"
## Label of File > Quick AC export: the direct export that needs no Blender (TP-146).
const QUICK_EXPORT_TEXT := "Quick AC export (no Blender)"
## Shown in Open recent while there are no recent files.
const NO_RECENT_TEXT := "No recent files"


## The full command list for `editor` (main.gd).
static func build(editor: Control) -> RefCounted:
	var commands: RefCounted = Commands.new()
	_add_file(commands, editor)
	_add_edit(commands, editor)
	_add_view(commands, editor)
	_add_tools(commands, editor)
	_add_help(commands, editor)
	return commands


## Sets a command's key; `command` means Ctrl (Cmd on macOS).
static func _key(entry: RefCounted, key: Key, command := false, shift := false) -> RefCounted:
	entry.key = key
	entry.command = command
	entry.shift = shift
	return entry


## The label of Export again while `preset_id` is the one it repeats.
static func again_label(preset_id: String) -> String:
	return EXPORT_AGAIN_TEXT % ExportPresets.label_of(preset_id)


static func _add_file(commands: RefCounted, editor: Control) -> void:
	var files: Node = editor.file_actions
	_key(commands.add("new", "New track", FILE, files.new_track), KEY_N, true)
	_key(commands.add("open", "Open...", FILE, files.show_open), KEY_O, true)
	commands.add("open_recent", "Open recent", FILE).items = recent_entries.bind(files)
	commands.add("open_preset", "Open preset", FILE).items = preset_entries.bind(files)
	_key(commands.add("save", "Save", FILE, files.save), KEY_S, true).separator_before = true
	_key(commands.add("save_as", "Save as...", FILE, files.show_save_as), KEY_S, true, true)
	_key(commands.add("export", "Export...", FILE, editor.show_export), KEY_E, true).separator_before = true
	var again: RefCounted = _key(commands.add("export_again", "", FILE, editor.export_again), KEY_E, true, true)
	again.label = again_label(editor.last_preset)
	commands.add("quick_export", QUICK_EXPORT_TEXT, FILE, editor.quick_export)
	commands.add("export_console", "Export console", FILE, editor.show_export_console)
	var cancel_export: RefCounted = commands.add("cancel_polished_export", "Cancel export", FILE, editor.cancel_polished_export)
	cancel_export.enabled = editor.polish_runner.is_running
	commands.add("track_details", "Track details...", FILE, editor.show_track_details)
	_key(commands.add("preferences", "Preferences...", FILE, editor.show_preferences), KEY_COMMA, true).separator_before = true
	_key(commands.add("quit", "Quit", FILE, editor.quit), KEY_Q, true).separator_before = true


static func _add_edit(commands: RefCounted, editor: Control) -> void:
	var files: Node = editor.file_actions
	var undo: RefCounted = _key(commands.add("undo", "Undo", EDIT, files.undo), KEY_Z, true)
	undo.enabled = editor.session.can_undo
	var redo: RefCounted = _key(commands.add("redo", "Redo", EDIT, files.redo), KEY_Z, true, true)
	redo.enabled = editor.session.can_redo
	# Ctrl+Y also redoes; listed for the key only, so the menu shows one Redo.
	var redo_alt: RefCounted = _key(commands.add("redo_alt", "Redo", "", files.redo), KEY_Y, true)
	redo_alt.enabled = editor.session.can_redo
	redo_alt.in_palette = false
	_key(commands.add("delete", "Delete selected", EDIT, editor.delete_selected), KEY_DELETE).separator_before = true
	# Esc backs out one level: the selection, then the open tool (the palette closes itself).
	_key(commands.add("deselect", "Deselect", EDIT, editor.back_out), KEY_ESCAPE)
	# Palette-only commands: common one-click actions from the tools.
	commands.add("auto_close", "Auto-close the track", "", editor.layout_panel.auto_close)
	commands.add("reverse", "Reverse direction", "", editor.layout_panel.reverse_direction)
	commands.add("default_kerbs", "Place default kerbs", "", editor.kerb_panel.place_defaults)
	commands.add("reset_line", "Reset racing line", "", editor.line_panel.reset_line)


static func _add_view(commands: RefCounted, editor: Control) -> void:
	var area: VBoxContainer = editor.map_area
	var keys := [KEY_1, KEY_2, KEY_3]
	for which: int in MapArea.View.values():
		_key(commands.add(VIEW_IDS[which], MapArea.LABELS[which], VIEW, area.show_view.bind(which)), keys[which], true)
	commands.add("layers", "Layers", VIEW).items = layer_entries.bind(editor.layers)
	commands.add("show_all_layers", "Show all layers", "", editor.layers.show_all)
	_key(commands.add("fit", "Fit view", VIEW, editor.fit_view), KEY_F).separator_before = true
	_key(commands.add("north_up", "North up", VIEW, editor.view.reset_rotation), KEY_R)
	_key(commands.add("search", "Search tools and commands", VIEW, editor.show_palette), KEY_K, true).separator_before = true


## One command per tool, with its single key; each opens or closes its tool.
static func _add_tools(commands: RefCounted, editor: Control) -> void:
	var group := ""
	for tool: Dictionary in Tools.TOOLS:
		var entry: RefCounted = _key(commands.add("tool_" + tool["id"], tool["title"], TOOLS, editor.tools.toggle.bind(tool["id"])), tool["key"])
		entry.separator_before = group != "" and tool["group"] != group
		group = tool["group"]


static func _add_help(commands: RefCounted, editor: Control) -> void:
	commands.add("getting_started", "Getting started", HELP, editor.show_getting_started)
	commands.add("shortcuts", "Keyboard shortcuts", HELP, editor.show_shortcuts)
	commands.add("history", "Message history", HELP, editor.show_history)
	commands.add("about", "About Sim Track Builder", HELP, editor.show_about)


## Open recent's entries: the recent files, newest first, or a disabled note.
static func recent_entries(files: Node) -> Array:
	var entries := []
	for path: String in files.recent_files():
		entries.append({"label": path.get_file(), "action": files.open_file.bind(path)})
	if entries.is_empty():
		entries.append({"label": NO_RECENT_TEXT, "disabled": true})
	return entries


## Open preset's entries: the built-in presets.
static func preset_entries(files: Node) -> Array:
	var entries := []
	var names := TrackSession.preset_names()
	for i in names.size():
		entries.append({"label": names[i], "action": files.load_preset.bind(i)})
	return entries


## Layers' entries: a check item per map layer, switching it on or off.
static func layer_entries(layers: RefCounted) -> Array:
	var entries := []
	for i in MapLayers.IDS.size():
		var id: String = MapLayers.IDS[i]
		entries.append({"label": MapLayers.LABELS[i], "checked": layers.is_on(id), "action": func() -> void: layers.set_on(id, not layers.is_on(id))})
	return entries
