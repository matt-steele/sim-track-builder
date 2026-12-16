## The rows of the Drivable areas list (T-151). Laguna Seca has 63 areas, so a flat list
## in stacking order buries the one you want: by corner, the list is ordered along the
## lap under a heading per corner; by layer it is the stack, top first, as the Up and
## Down buttons move it.
extends RefCounted

## How the list is ordered.
enum Order { BY_CORNER, BY_LAYER }
## Words for each order, in `Order` order.
const ORDER_LABELS := ["By corner", "By layer"]
## Headings of a group of areas beside corner %d, and of areas on a track with no corner.
const CORNER_HEADING := "Turn %d"
const NO_CORNER_HEADING := "Along the track"
## Colour of a heading row.
const HEADING_COLOUR := Color(0.62, 0.68, 0.78)


## The rows for `views` (as TrackSession.runoff_views gives them, bottom of the stack
## first) in `order`: dictionaries `{id, heading}`, where a heading row has an empty id
## and its words in `heading`, and an area row has an empty `heading`.
static func rows(views: Array, order: Order) -> Array:
	if order == Order.BY_LAYER:
		return _by_layer(views)
	return _by_corner(views)


## One row per area, top of the stack first.
static func _by_layer(views: Array) -> Array:
	var out := []
	for i in range(views.size() - 1, -1, -1):
		out.append({"id": views[i]["id"], "heading": ""})
	return out


## Areas along the lap, a heading above each corner's group; the areas keep their stack
## order within a corner, top first, so the one that wins is the one you see first.
static func _by_corner(views: Array) -> Array:
	var sorted := views.duplicate()
	sorted.reverse()
	sorted.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if a["corner"] != b["corner"]:
			return _corner_key(a) < _corner_key(b)
		return a["along_m"] < b["along_m"])
	var out := []
	var group := -1
	for view: Dictionary in sorted:
		if view["corner"] != group:
			group = view["corner"]
			out.append({"id": "", "heading": heading_text(group)})
		out.append({"id": view["id"], "heading": ""})
	return out


## Sorts areas on no corner (0) after every numbered corner.
static func _corner_key(view: Dictionary) -> int:
	return view["corner"] if view["corner"] > 0 else 1 << 30


## The heading for the areas beside corner `corner` (0 for none).
static func heading_text(corner: int) -> String:
	return CORNER_HEADING % corner if corner > 0 else NO_CORNER_HEADING
