## Unit tests for ui/shell/palette_items.gd, against the real editor window.
extends "res://tests/unit_test.gd"

const PaletteItems := preload("res://ui/shell/palette_items.gd")
const Tools := preload("res://ui/shell/tools.gd")
const KerbPanel := preload("res://ui/kerb_panel.gd")
const WallPanel := preload("res://ui/wall_panel.gd")
const MainScene := preload("res://main.tscn")


func _main() -> Control:
	return add(MainScene.instantiate())


## The entry labelled `label`, or an empty dictionary.
static func _entry(entries: Array, label: String) -> Dictionary:
	for entry: Dictionary in entries:
		if entry["label"] == label:
			return entry
	return {}


func test_build_lists_tools_commands_and_objects_once() -> void:
	var main := _main()
	var entries := PaletteItems.build(main)
	check(entries[0]["label"] == Tools.TOOLS[0]["title"] and entries[0]["hint"] == "Tool · 1", "tools first")
	var kerbs := entries.filter(func(e: Dictionary) -> bool: return e["label"] == "Kerbs")
	check(kerbs.size() == 1, "a tool listed twice")
	check(_entry(entries, "Save")["hint"].begins_with("File · "), "command hint %s" % _entry(entries, "Save"))
	check(not _entry(entries, "Place default kerbs").is_empty(), "palette-only command")
	check(_entry(entries, "Element 1 · %s" % main.session.summary(0))["hint"] == PaletteItems.OBJECT_HINT, "elements")


func test_running_entries_opens_tools_runs_commands_and_selects_objects() -> void:
	var main := _main()
	var entries := PaletteItems.build(main)
	_entry(entries, "Walls")["action"].call()
	check(main.tool_card.open_id == "walls", "tool not opened")
	_entry(entries, "Place default kerbs")["action"].call()
	check(main.session.kerbs().size() > 0, "command not run")
	var objects := PaletteItems.objects(main)
	_entry(objects, KerbPanel.row_text(main.session.kerbs()[0]))["action"].call()
	check(main.tool_card.open_id == "kerbs" and main.kerb_panel.selected_kerb != "", "kerb not selected")
	main.session.add_wall_between("concrete", main.session.edge(0)[2], main.session.edge(0)[20], true)
	_entry(PaletteItems.objects(main), WallPanel.row_text(main.session.walls()[0]))["action"].call()
	check(main.tool_card.open_id == "walls" and main.wall_panel.selected_wall != "", "wall not selected")
	_entry(objects, "Element 2 · %s" % main.session.summary(1))["action"].call()
	check(main.session.selected() == 1 and main.tool_card.open_id == "track", "element not selected")
