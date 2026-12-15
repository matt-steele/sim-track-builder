## Unit tests for ui/shell/preferences_dialog.gd.
extends "res://tests/unit_test.gd"

const PreferencesDialog := preload("res://ui/shell/preferences_dialog.gd")
const Preferences := preload("res://ui/preferences.gd")
const Units := preload("res://ui/units.gd")
const Helpers := preload("res://tests/helpers.gd")


func test_builds_pages_with_general_first() -> void:
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	dialog.setup(null)
	check(dialog.page_list.item_count == PreferencesDialog.PAGES.size(), "page list")
	check(dialog.pages.size() == PreferencesDialog.PAGES.size(), "pages")
	check(dialog.pages[0].visible and not dialog.pages[1].visible, "general first")
	check(dialog.unit_buttons.size() == Units.System.size(), "unit buttons")
	check(dialog.unit_buttons[Units.System.METRIC].button_pressed, "metric by default")
	check(dialog.example.text.contains("12.0 m"), dialog.example.text)


func test_placeholder_names_its_page() -> void:
	var page: VBoxContainer = PreferencesDialog._placeholder("Export")
	check((page.get_child(0) as Label).text.contains("Export settings"), "placeholder text")
	page.free()


func test_show_page_switches_the_visible_page() -> void:
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	dialog.show_page(2)
	check(dialog.pages[2].visible and not dialog.pages[0].visible, "page 2")
	check(dialog.page_list.is_selected(2), "list selection")


func test_set_units_saves_reports_and_updates_the_example() -> void:
	var folder := Helpers.temp_folder("prefs-dialog")
	var prefs: RefCounted = Preferences.new(folder.path_join("p.cfg"))
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	dialog.setup(prefs)
	var seen := []
	dialog.units_changed.connect(func(system: int) -> void: seen.append(system))
	dialog.unit_buttons[Units.System.IMPERIAL].pressed.emit()
	check(seen == [Units.System.IMPERIAL], "not reported")
	check(prefs.get_text(Preferences.KEY_UNITS) == "imperial", "not saved")
	check(dialog.example.text.contains("ft"), dialog.example.text)
	var again: AcceptDialog = add(PreferencesDialog.new())
	again.setup(prefs)
	check(again.units == Units.System.IMPERIAL and again.unit_buttons[Units.System.IMPERIAL].button_pressed, "not restored")
	Helpers.remove_folder(folder)
