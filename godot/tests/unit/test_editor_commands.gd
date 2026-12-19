## Unit tests for ui/shell/editor_commands.gd, run against the real editor window.
extends "res://tests/unit_test.gd"

const EditorCommands := preload("res://ui/shell/editor_commands.gd")
const MapLayers := preload("res://ui/map_layers.gd")
const MainScene := preload("res://main.tscn")


func _main() -> Control:
	return add(MainScene.instantiate())


func test_build_lists_the_menus_in_order() -> void:
	var main := _main()
	var menus: PackedStringArray = main.commands.menus()
	check(menus[0] == EditorCommands.FILE and menus[1] == EditorCommands.EDIT and menus[menus.size() - 1] == EditorCommands.HELP, "menus %s" % menus)
	for id in ["new", "open", "save", "save_as", "export", "export_again", "export_console", "track_details", "preferences", "quit", "undo", "redo", "delete", "fit", "about", "getting_started"]:
		check(main.commands.find(id) != null, "missing " + id)
	check(main.commands.find("export").label == "Export..." and main.commands.find("export").key == KEY_E, "export entry")
	var again: RefCounted = main.commands.find("export_again")
	check(again.key == KEY_E and again.shift and again.command, "export again key")
	check(again.menu == "", "export again has no menu entry")
	var press := InputEventKey.new()
	press.keycode = KEY_E
	press.ctrl_pressed = true
	press.shift_pressed = true
	check(main.commands.matching(press) == again, "Ctrl+Shift+E still finds export again")
	for gone in ["quick_export", "cancel_polished_export"]:
		check(main.commands.find(gone) == null, "removed " + gone)
	var file_labels: Array = []
	for entry in main.commands.in_menu(EditorCommands.FILE):
		file_labels.append(entry.label)
	var tail := file_labels.slice(file_labels.find(EditorCommands.TRACK_INFO_TEXT))
	check(tail.slice(0, 3) == [EditorCommands.TRACK_INFO_TEXT, "Export...", "Export Console"], "order %s" % [tail])
	check(main.commands.find("export_to") == null and main.commands.find("polished_export") == null, "old entries")


func test_key_sets_the_key_and_modifiers() -> void:
	var entry: RefCounted = EditorCommands.Commands.Command.new()
	EditorCommands._key(entry, KEY_S, true, true)
	check(entry.key == KEY_S and entry.command and entry.shift, "key")


func test_undo_and_redo_follow_the_session() -> void:
	var main := _main()
	check(not main.commands.find("undo").is_enabled(), "undo enabled with nothing to undo")
	main.session.append("straight")
	check(main.commands.find("undo").is_enabled(), "undo disabled")


func test_recent_entries_list_files_or_a_note() -> void:
	var main := _main()
	var entries := EditorCommands.recent_entries(main.file_actions)
	check(entries.size() == 1 and entries[0]["disabled"], "empty note")


func test_preset_entries_list_every_preset() -> void:
	var main := _main()
	var entries := EditorCommands.preset_entries(main.file_actions)
	check(entries.size() == TrackSession.preset_names().size(), "presets")
	entries[0]["action"].call()
	check(main.session.track_name() == TrackSession.preset_names()[0], "preset not opened")


func test_view_commands_switch_views() -> void:
	var main := _main()
	check(main.commands.run("view_preview") and main.map_area.current == main.MapArea.View.PREVIEW, "3D")
	check(main.commands.run("view_map") and main.map_area.current == main.MapArea.View.MAP, "map")


func test_tool_commands_toggle_tools_and_split_groups() -> void:
	var main := _main()
	var entries: Array = main.commands.in_menu(EditorCommands.TOOLS)
	check(entries.size() == EditorCommands.Tools.TOOLS.size(), "one per tool")
	check(main.commands.find("tool_kerbs").key == KEY_K and not main.commands.find("tool_kerbs").command, "single key")
	check(main.commands.find("tool_photo").separator_before == false and main.commands.find("tool_elevation").separator_before, "group separators")
	check(main.commands.run("tool_kerbs") and main.tool_card.open_id == "kerbs", "not opened")
	check(main.commands.run("tool_kerbs") and main.tool_card.open_id == "", "not closed")


func test_every_shortcut_shown_in_a_menu_reaches_its_own_command() -> void:
	var main := _main()
	for entry: RefCounted in main.commands.all():
		if entry.menu == "" or entry.key == KEY_NONE:
			continue
		# The key as the user presses it: Ctrl for command keys (Cmd also matches).
		var press := InputEventKey.new()
		press.keycode = entry.key
		press.pressed = true
		press.ctrl_pressed = entry.command
		press.shift_pressed = entry.shift
		var found: RefCounted = main.commands.matching(press)
		var reached: bool = found == entry or not entry.is_enabled()
		check(reached, "%s (%s) runs %s" % [entry.label, entry.shortcut_text(), found.id if found != null else "nothing"])


func test_layer_entries_check_each_layer_and_toggle_it() -> void:
	var layers := MapLayers.new()
	layers.set_on(MapLayers.WALLS, false)
	var entries: Array = EditorCommands.layer_entries(layers)
	check(entries.size() == MapLayers.IDS.size(), "entries")
	check(entries[0]["checked"] and not entries[1]["checked"], "checks")
	entries[1]["action"].call()
	check(layers.is_on(MapLayers.WALLS), "toggled on")
	entries[0]["action"].call()
	check(not layers.is_on(MapLayers.KERBS), "toggled off")
