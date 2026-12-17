## Unit tests for ui/shell/menu_bar.gd.
extends "res://tests/unit_test.gd"

const MenuBarScript := preload("res://ui/shell/menu_bar.gd")
const Commands := preload("res://ui/shell/commands.gd")

var _ran: Array = []
var _allowed := true


func _commands() -> RefCounted:
	var commands: RefCounted = Commands.new()
	var save: RefCounted = commands.add("save", "Save", "File", func() -> void: _ran.append("save"))
	save.key = KEY_S
	save.command = true
	var undo: RefCounted = commands.add("undo", "Undo", "Edit", func() -> void: _ran.append("undo"))
	undo.enabled = func() -> bool: return _allowed
	var recent: RefCounted = commands.add("recent", "Recent", "File")
	recent.separator_before = true
	recent.items = func() -> Array:
		return [{"label": "a", "action": func() -> void: _ran.append("a")}, {"label": "b", "checked": true}, {"label": "none", "disabled": true}]
	return commands


func _bar() -> PanelContainer:
	var bar: PanelContainer = add(MenuBarScript.new())
	bar.build(_commands())
	return bar


func test_init_builds_the_menus_status_and_search() -> void:
	var bar: PanelContainer = add(MenuBarScript.new())
	# The app name lives in the window title only, not in the bar.
	for child: Node in bar.get_child(0).get_children():
		check(not (child is Label and child.text == ProjectSettings.get_setting("application/config/name", "")), "app name in bar")
	check(bar.search_button.icon != null and bar.search_button.text.contains("Ctrl+K"), "search")
	var pressed := []
	bar.search_pressed.connect(func() -> void: pressed.append(true))
	bar.search_button.pressed.emit()
	check(pressed.size() == 1, "search not reported")


func test_build_makes_one_menu_per_name_with_items_separators_and_submenus() -> void:
	var bar := _bar()
	check(bar.popups.keys() == ["File", "Edit"], "menus %s" % [bar.popups.keys()])
	var file: PopupMenu = bar.popups["File"]
	check(file.item_count == 3, "save, separator, recent: %d" % file.item_count)
	check(file.get_item_shortcut(0) != null and file.is_item_shortcut_disabled(0), "shortcut shown, not run by the menu")
	check(file.is_item_separator(1), "separator")
	var sub: PopupMenu = file.get_item_submenu_node(2)
	check(sub != null and sub.item_count == 3, "submenu")
	check(sub.is_item_checkable(1) and sub.is_item_checked(1), "checked entry")
	check(sub.is_item_disabled(2), "disabled entry")


func test_fill_updates_enabled_states() -> void:
	var bar := _bar()
	var edit: PopupMenu = bar.popups["Edit"]
	check(not edit.is_item_disabled(0), "enabled")
	_allowed = false
	bar.fill("Edit")
	check(edit.is_item_disabled(0), "not refreshed")


func test_activate_runs_commands_and_submenu_actions() -> void:
	var bar := _bar()
	var file: PopupMenu = bar.popups["File"]
	check(bar.activate(file, 0) and _ran == ["save"], "command")
	var sub: PopupMenu = file.get_item_submenu_node(2)
	check(bar.activate(sub, 0) and _ran == ["save", "a"], "submenu action")
	check(not bar.activate(sub, 2), "an entry without an action ran")
	file.index_pressed.emit(0)
	check(_ran.size() == 3, "index_pressed not wired")


func test_set_status_shows_text() -> void:
	var bar := _bar()
	bar.set_status("x.stbtrack")
	check(bar.status.text == "x.stbtrack", "status")


func test_fill_keeps_the_same_menu_nodes_so_macos_never_sees_a_freed_one() -> void:
	# Regression: refilling freed the submenu nodes while macOS had them open (crash).
	var bar := _bar()
	var file: PopupMenu = bar.popups["File"]
	var sub: PopupMenu = file.get_item_submenu_node(2)
	var count := file.get_child_count()
	bar.fill("File")
	file.about_to_popup.emit()
	check(file.get_item_submenu_node(2) == sub, "submenu replaced")
	check(file.get_child_count() == count and is_instance_valid(sub) and not sub.is_queued_for_deletion(), "node freed")
	check(file.item_count == 3, "items duplicated: %d" % file.item_count)


func test_fill_refills_a_changed_submenu_in_place_and_keeps_actions_current() -> void:
	var bar := _bar()
	var sub: PopupMenu = bar.popups["File"].get_item_submenu_node(2)
	bar.fill("File")
	check(bar.activate(sub, 0) and _ran == ["a"], "action after an unchanged refill")
	var commands: RefCounted = bar.commands
	commands.in_menu("File")[1].items = func() -> Array: return [{"label": "only"}]
	bar.fill("File")
	check(bar.popups["File"].get_item_submenu_node(2) == sub, "node replaced")
	check(sub.item_count == 1 and sub.get_item_text(0) == "only", "not refilled")
