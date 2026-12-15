## Unit tests for ui/shell/tools.gd.
extends "res://tests/unit_test.gd"

const Tools := preload("res://ui/shell/tools.gd")
const Icons := preload("res://ui/shell/icons.gd")

## Keys the map keeps for itself.
const MAP_KEYS := [KEY_Q, KEY_E, KEY_F, KEY_R]


func test_every_tool_is_complete_and_unique() -> void:
	var keys := []
	for tool: Dictionary in Tools.TOOLS:
		check(Tools.GROUPS.has(tool["group"]), "group of " + tool["id"])
		check(Icons.has(tool["icon"]), "icon of " + tool["id"])
		check(not MAP_KEYS.has(tool["key"]), "map key used by " + tool["id"])
		check(not keys.has(tool["key"]), "key used twice: " + tool["id"])
		keys.append(tool["key"])
	check(Tools.ids().size() == Tools.TOOLS.size() and Tools.ids()[0] == "track", "ids")


func test_find_and_tip() -> void:
	check(Tools.find("kerbs")["panel"] == "kerb_panel", "find")
	check(Tools.find("export").is_empty(), "export is not a tool")
	check(Tools.tip(Tools.find("kerbs")) == "Kerbs (K)", Tools.tip(Tools.find("kerbs")))


func test_track_and_elements_are_one_tool() -> void:
	check(Tools.find("elements").is_empty(), "elements is no longer its own tool")
	check(Tools.find(Tools.PIT_ID)["panel"] == "pit_panel", "the pit id names the pit lane tool")
	check(Tools.ELEMENTS_ID == "track" and Tools.find(Tools.ELEMENTS_ID)["panel"] == "track_card", "track holds the elements")


func test_dock_order_and_keys_match() -> void:
	var ids := Tools.ids()
	check(ids.find("pit") < ids.find("grid"), "pit lane before grid and pits")
	check(Tools.find("track")["key"] == KEY_1 and Tools.find("photo")["key"] == KEY_B, "track keeps key 1")
