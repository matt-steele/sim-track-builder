## Unit tests for ui/shell/preferences_dialog.gd.
extends "res://tests/unit_test.gd"

const PreferencesDialog := preload("res://ui/shell/preferences_dialog.gd")
const BlenderStatus := preload("res://ui/shell/blender_status.gd")
const Preferences := preload("res://ui/preferences.gd")
const Units := preload("res://ui/units.gd")
const Helpers := preload("res://tests/helpers.gd")
const ToolViews := preload("res://ui/shell/tool_views.gd")
const MapArea := preload("res://ui/map_area.gd")


func test_builds_pages_with_general_first() -> void:
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	dialog.setup(null)
	check(dialog.page_list.item_count == PreferencesDialog.PAGES.size(), "page list")
	check(dialog.pages.size() == PreferencesDialog.PAGES.size(), "pages")
	check(dialog.pages[0].visible and not dialog.pages[1].visible, "general first")
	check(dialog.unit_buttons.size() == Units.System.size(), "unit buttons")
	check(dialog.unit_buttons[Units.System.METRIC].button_pressed, "metric by default")
	check(dialog.example.text.contains("12.0 m"), dialog.example.text)


func test_every_page_has_settings() -> void:
	# No placeholder pages (U-26): each page holds a control, not just a note.
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	check(PreferencesDialog.PAGES == ["General", "Editor", "Export"], "pages %s" % [PreferencesDialog.PAGES])
	check(dialog.unit_buttons.size() == 2 and not dialog.view_choices.is_empty(), "General and Editor have controls")
	check(dialog.pages[PreferencesDialog.EXPORT_PAGE].is_ancestor_of(dialog.blender_strip), "Export has the Blender strip")


func test_show_page_switches_the_visible_page() -> void:
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	dialog.show_page(1)
	check(dialog.pages[1].visible and not dialog.pages[0].visible, "page 1")
	check(dialog.page_list.is_selected(1), "list selection")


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


func test_editor_page_sets_each_multi_view_tools_preferred_view() -> void:
	var folder := Helpers.temp_folder("prefs-views")
	var prefs: RefCounted = Preferences.new(folder.path_join("p.cfg"))
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	dialog.setup(prefs)
	check(dialog.view_choices.keys().has("elevation") and dialog.view_choices.keys().has("terrain"), "rows")
	check(not dialog.view_choices.has("kerbs"), "a map-only tool has no choice")
	var choice: OptionButton = dialog.view_choices["elevation"]
	check(choice.get_item_id(choice.selected) == MapArea.View.ELEVATION, "default shown")
	choice.select(choice.get_item_index(MapArea.View.PREVIEW))
	choice.item_selected.emit(choice.selected)
	check(ToolViews.new(prefs).preferred("elevation") == MapArea.View.PREVIEW, "choice not saved")
	var again: AcceptDialog = add(PreferencesDialog.new())
	again.setup(prefs)
	var shown: OptionButton = again.view_choices["elevation"]
	check(shown.get_item_id(shown.selected) == MapArea.View.PREVIEW, "saved choice not shown")
	DirAccess.remove_absolute(prefs.path)
	DirAccess.remove_absolute(folder)


## Stands in for the status reader: one status, and a count of the downloads asked for.
class StubReader:
	extends RefCounted
	signal changed
	var status: RefCounted
	var installs := 0
	var cancels := 0

	func read() -> RefCounted:
		return status

	func install() -> bool:
		installs += 1
		return true

	func cancel() -> void:
		cancels += 1


func _status(state: int) -> RefCounted:
	var status: RefCounted = BlenderStatus.new()
	status.state = state
	status.pinned_version = "5.2.6"
	status.series = "5.2"
	status.downloadable = true
	return status


func test_the_export_page_shows_blender_and_downloads_on_request() -> void:
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	var reader := StubReader.new()
	reader.status = _status(BlenderStatus.State.NOT_INSTALLED)
	dialog.bind_blender(reader)
	check(dialog.blender_strip.button.visible, "download offered")
	dialog.blender_strip.button.pressed.emit()
	check(reader.installs == 1, "download asked")
	reader.status = _status(BlenderStatus.State.DOWNLOADING)
	reader.changed.emit()
	dialog.blender_strip.button.pressed.emit()
	check(reader.cancels == 1, "cancel asked")


func test_opening_the_export_page_reads_blender_again() -> void:
	var dialog: AcceptDialog = add(PreferencesDialog.new())
	var reader := StubReader.new()
	reader.status = _status(BlenderStatus.State.NOT_INSTALLED)
	dialog.bind_blender(reader)
	reader.status = _status(BlenderStatus.State.READY)
	dialog.show_page(PreferencesDialog.EXPORT_PAGE)
	check(not dialog.blender_strip.button.visible, "now ready")
	dialog.refresh_blender()
