## Unit tests for ui/shell/tool_views.gd (U-35).
extends "res://tests/unit_test.gd"

const ToolViews := preload("res://ui/shell/tool_views.gd")
const Tools := preload("res://ui/shell/tools.gd")
const Preferences := preload("res://ui/preferences.gd")
const MapArea := preload("res://ui/map_area.gd")
const Helpers := preload("res://tests/helpers.gd")

const MAP := MapArea.View.MAP
const ELEVATION := MapArea.View.ELEVATION
const PREVIEW := MapArea.View.PREVIEW


func test_every_tool_has_a_supported_view_and_most_are_map_only() -> void:
	for tool: Dictionary in Tools.TOOLS:
		check(not ToolViews.supported(tool["id"]).is_empty(), "no view for " + tool["id"])
	check(ToolViews.supported("kerbs") == [MAP], "kerbs are map only")
	check(ToolViews.supported("elevation")[0] == ELEVATION, "elevation prefers its own view")
	check(ToolViews.works_in("terrain", PREVIEW) and not ToolViews.works_in("terrain", ELEVATION), "terrain views")
	for id: String in ToolViews.SUPPORTED:
		check(not Tools.find(id).is_empty(), "unknown tool in the table: " + id)


func test_drivable_areas_are_map_only_and_leave_3d_on_open() -> void:
	check(ToolViews.supported("areas") == [MAP], "areas are 2D only")
	var views := ToolViews.new()
	check(views.on_open("areas", PREVIEW) == MAP, "areas from 3D go to the map")
	check(views.on_close(MAP) == PREVIEW, "3D comes back on close")
	check(views.on_open("areas", ELEVATION) == MAP, "areas from Elevation go to the map")


func test_opening_keeps_a_view_the_tool_works_in() -> void:
	var views := ToolViews.new()
	check(views.on_open("kerbs", MAP) == MAP, "map tool on map")
	check(views.on_open("terrain", PREVIEW) == PREVIEW, "terrain on 3D")
	check(views.on_open("elevation", PREVIEW) == PREVIEW, "elevation on 3D")
	check(views.on_close(PREVIEW) == PREVIEW, "nothing to undo")


func test_opening_switches_only_when_needed_and_close_returns() -> void:
	var views := ToolViews.new()
	check(views.on_open("elevation", MAP) == ELEVATION, "elevation from map")
	check(views.on_close(ELEVATION) == MAP, "returns to the map")
	check(views.on_close(MAP) == MAP, "returns only once")
	check(views.on_open("kerbs", PREVIEW) == MAP, "map tool from 3D")
	check(views.on_close(MAP) == PREVIEW, "returns to 3D")


func test_replacing_a_tool_undoes_its_switch_first() -> void:
	var views := ToolViews.new()
	views.on_open("elevation", MAP)
	check(views.on_open("terrain", ELEVATION) == MAP, "terrain after elevation lands on the map")
	check(views.on_close(MAP) == MAP, "terrain switched nothing")
	views.on_open("elevation", MAP)
	check(views.on_open("kerbs", ELEVATION) == MAP, "kerbs after elevation")


func test_a_users_view_choice_cancels_the_return() -> void:
	var views := ToolViews.new()
	views.on_open("elevation", MAP)
	views.on_user_view("elevation", PREVIEW)
	check(views.on_close(PREVIEW) == PREVIEW, "return not cancelled")
	views.on_open("elevation", MAP)
	views.on_user_view("", MAP)
	check(views.on_close(ELEVATION) == ELEVATION, "choice with no tool cancels too")


func test_return_is_skipped_when_the_view_changed_anyway() -> void:
	var views := ToolViews.new()
	views.on_open("elevation", MAP)
	check(views.on_close(PREVIEW) == PREVIEW, "another view was showing")


func test_preference_is_used_remembered_and_validated() -> void:
	var views := ToolViews.new()
	check(views.preferred("elevation") == ELEVATION, "default")
	views.set_preferred("elevation", PREVIEW)
	check(views.preferred("elevation") == PREVIEW, "set")
	views.set_preferred("elevation", MAP)
	check(views.preferred("elevation") == PREVIEW, "an unsupported view is ignored")
	check(views.on_open("elevation", MAP) == PREVIEW, "open uses the preference")
	views.on_user_view("terrain", PREVIEW)
	check(views.preferred("terrain") == PREVIEW, "a user's choice becomes the preference")
	views.on_user_view("kerbs", PREVIEW)
	check(views.preferred("kerbs") == MAP, "a map-only tool keeps the map")


func test_preferences_persist_and_bad_values_are_ignored() -> void:
	var folder := Helpers.temp_folder("tool-views")
	var path := folder.path_join("p.cfg")
	var prefs: RefCounted = Preferences.new(path)
	ToolViews.new(prefs).set_preferred("elevation", PREVIEW)
	var reloaded: RefCounted = Preferences.new(path)
	reloaded.load_file()
	check(ToolViews.new(reloaded).preferred("elevation") == PREVIEW, "not persisted")
	reloaded.put_value(Preferences.KEY_TOOL_VIEWS, {"elevation": 7, "terrain": "x"})
	check(ToolViews.new(reloaded).preferred("elevation") == ELEVATION, "out of range value used")
	check(ToolViews.new(reloaded).preferred("terrain") == MAP, "wrong type used")
	reloaded.put_value(Preferences.KEY_TOOL_VIEWS, "junk")
	check(ToolViews.new(reloaded).preferred("elevation") == ELEVATION, "non-dictionary used")
	DirAccess.remove_absolute(path)
	DirAccess.remove_absolute(folder)
