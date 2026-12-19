## The editing tools (C+ design), in build order and grouped as the dock shows them:
## Layout, Shape, Surfaces, Race. Each names the editor panel it opens, its icon
## and its one-key shortcut (none clash with the map's Q, E, F and R). The dock,
## the Tools menu and the palette are all built from this list.
extends RefCounted

## Group names, in dock order.
const GROUPS := ["Layout", "Shape", "Surfaces", "Race"]
## The tool that selects road elements (the Track tool, which holds the elements
## list); the only one a road click may select in.
const ELEMENTS_ID := "track"
## The pit lane tool, which the Grid card links to.
const PIT_ID := "pit"
## Every tool: id, title, group, key, icon (ui/shell/icons.gd) and the editor's
## member holding its panel.
const TOOLS := [
	{"id": "track", "title": "Track", "group": "Layout", "key": KEY_1, "icon": "track", "panel": "track_card"},
	{"id": "photo", "title": "Background photo", "group": "Layout", "key": KEY_B, "icon": "photo", "panel": "photo_panel"},
	{"id": "elevation", "title": "Elevation", "group": "Shape", "key": KEY_H, "icon": "elevation_tool", "panel": "elevation_panel"},
	{"id": "profile", "title": "Road profile", "group": "Shape", "key": KEY_C, "icon": "profile", "panel": "profile_panel"},
	{"id": "edges", "title": "Road edges", "group": "Shape", "key": KEY_N, "icon": "edges", "panel": "edge_panel"},
	{"id": "kerbs", "title": "Kerbs", "group": "Surfaces", "key": KEY_K, "icon": "kerbs", "panel": "kerb_panel"},
	{"id": "areas", "title": "Drivable areas", "group": "Surfaces", "key": KEY_A, "icon": "areas", "panel": "runoff_panel"},
	{"id": "terrain", "title": "Land terrain", "group": "Surfaces", "key": KEY_T, "icon": "terrain", "panel": "terrain_panel"},
	{"id": "walls", "title": "Walls", "group": "Surfaces", "key": KEY_W, "icon": "walls", "panel": "wall_panel"},
	{"id": "trees", "title": "Trees", "group": "Surfaces", "key": KEY_V, "icon": "trees", "panel": "tree_panel"},
	{"id": "structures", "title": "Decor", "group": "Surfaces", "key": KEY_D, "icon": "structures", "panel": "structure_panel"},
	{"id": "line", "title": "Racing line", "group": "Race", "key": KEY_L, "icon": "line", "panel": "line_panel"},
	{"id": "pit", "title": "Pit lane", "group": "Race", "key": KEY_P, "icon": "pit", "panel": "pit_panel"},
	{"id": "grid", "title": "Grid and pits", "group": "Race", "key": KEY_G, "icon": "grid", "panel": "grid_panel"},
	{"id": "timing", "title": "Timing", "group": "Race", "key": KEY_S, "icon": "timing", "panel": "sector_panel"},
]


## The tool with `id`, or an empty dictionary.
static func find(id: String) -> Dictionary:
	for tool: Dictionary in TOOLS:
		if tool["id"] == id:
			return tool
	return {}


## The ids of the tools, in dock order.
static func ids() -> PackedStringArray:
	var result := PackedStringArray()
	for tool: Dictionary in TOOLS:
		result.append(tool["id"])
	return result


## The tooltip for a tool: its title and key, such as "Kerbs (K)".
static func tip(tool: Dictionary) -> String:
	return "%s (%s)" % [tool["title"], OS.get_keycode_string(tool["key"])]
