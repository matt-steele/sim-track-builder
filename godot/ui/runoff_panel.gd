## The drivable areas card (ground model G 4/5): the areas as layers, top of the stack
## first; "Add area" with a surface, then a click beside the track to place it; Up and
## Down to restack the selected area; "Edit on map" to show and drag the boundaries;
## "Add point" for a click on the selected area's boundary. It also holds the area
## selection (an area, and optionally one of its handles), which the area inspector
## shows; drags in the view come here as edits too.
extends "res://ui/panel.gd"

const RunoffView := preload("res://ui/runoff_view.gd")

## What the next map click adds.
enum Adding { NOTHING, AREA, POINT }
## Words shown in the card.
const NO_AREAS_TEXT := "No drivable areas yet. Add one, then click beside the track to place it."
const EDIT_HINT_TEXT := "Drag the square anchors along the road edge and the round points to shape an area. Select a point to raise or lower it."
const ADD_AREA_TEXT := "Add area"
const PLACE_AREA_TEXT := "Click beside the track"
const ADD_POINT_TEXT := "Add point"
const ADDING_POINT_TEXT := "Click on the boundary"
const BROKEN_MARK := "  ⚠"
## Rows the layer list shows before it scrolls, and the height of one, pixels.
const VISIBLE_ROWS := 5
const ROW_PX := 24

var layer_list := ItemList.new()
var add_menu := MenuButton.new()
var up_button := Button.new()
var down_button := Button.new()
var edit_toggle := CheckButton.new()
var point_button := Button.new()
var hint := Label.new()
## The selection: an area id, and one of its handle ids (such as `a1/0`) or empty.
var selected_area := ""
var selected_handle := ""
## What the next map click adds, and the surface of an area being added.
var adding_kind := Adding.NOTHING
var _pending_surface := ""
## Area ids in the order the list shows them (top of the stack first).
var _listed: Array[String] = []
var _surfaces: Array = []


func _build() -> void:
	add_child(heading("Drivable areas"))
	layer_list.custom_minimum_size.y = VISIBLE_ROWS * ROW_PX
	layer_list.item_selected.connect(func(i: int) -> void: select_area(_listed[i]))
	add_child(layer_list)
	var row := HBoxContainer.new()
	add_menu.flat = false
	_surfaces = TrackSession.runoff_surfaces()
	for surface: Dictionary in _surfaces:
		add_menu.get_popup().add_item(surface["label"])
	add_menu.get_popup().index_pressed.connect(func(i: int) -> void: start_adding_area(_surfaces[i]["value"]))
	up_button.text = "Up"
	up_button.pressed.connect(shift.bind(true))
	down_button.text = "Down"
	down_button.pressed.connect(shift.bind(false))
	for control in [add_menu, up_button, down_button]:
		row.add_child(control)
	add_child(row)
	edit_toggle.text = "Edit on map"
	edit_toggle.toggled.connect(set_editing)
	add_child(edit_toggle)
	point_button.toggle_mode = true
	point_button.toggled.connect(_on_point_toggled)
	add_child(point_button)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether the boundaries and handles are shown and draggable.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds an area or a point.
func adding() -> bool:
	return editing() and adding_kind != Adding.NOTHING


## Whether an area (or one of its handles) is selected.
func has_selection() -> bool:
	return selected_area != ""


## Turns map editing on or off; off drops a selected handle and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_handle = ""
		_stop_adding()
	selection_changed.emit()


## Waits for a map click to place a new area of `surface` (turning editing on).
func start_adding_area(surface: String) -> void:
	_pending_surface = surface
	adding_kind = Adding.AREA
	edit_toggle.set_pressed_no_signal(true)
	selection_changed.emit()


func _on_point_toggled(on: bool) -> void:
	adding_kind = Adding.POINT if on else Adding.NOTHING
	selection_changed.emit()


## Forgets a pending add.
func _stop_adding() -> void:
	adding_kind = Adding.NOTHING
	_pending_surface = ""
	point_button.set_pressed_no_signal(false)


## Drops the selection without reporting it (the editor calls this when something else is picked).
func clear_selection() -> void:
	selected_area = ""
	selected_handle = ""


## Selects area `id` (no handle); an area selection replaces the track element selection.
func select_area(id: String) -> void:
	_select(id, "")
	selection_changed.emit()


## Selects handle `id` and its area.
func select_handle(id: String) -> void:
	_select(RunoffView.area_of(id), id)
	selection_changed.emit()


## Sets the selection without reporting it, and clears the element selection.
func _select(area: String, handle: String) -> void:
	selected_area = area
	selected_handle = handle
	session.select(-1)


## Drags handle `id` to map position `at`.
func move_handle(id: String, at: Vector2) -> bool:
	return report(session.move_runoff_handle(id, at))


## A map click while adding: places the pending area there, or adds a point to the
## selected area's boundary; either is selected afterwards.
func tapped(at: Vector2) -> bool:
	var kind := adding_kind
	var surface := _pending_surface
	_stop_adding()
	var result: Dictionary
	if kind == Adding.AREA:
		result = session.add_runoff_area_at(surface, at)
		if result["error"] == "":
			_select(result["id"], "")
	else:
		result = session.add_runoff_point_at(selected_area, at)
		if result["error"] == "":
			_select(selected_area, result["id"])
	return report(result["error"])


## Moves the selected area up or down the stack.
func shift(up: bool) -> bool:
	return report(session.shift_runoff_layer(selected_area, up))


## Whether Delete has something here to remove: a boundary point or a whole area.
func can_remove_selected() -> bool:
	return selected_area != "" and (selected_handle == "" or is_point(selected_handle))


## Whether handle `id` is a boundary point (anchors cannot be removed).
static func is_point(id: String) -> bool:
	return id.get_slice("/", 1).is_valid_int()


## Removes the selected point, or the selected area when no handle is selected.
func remove_selected() -> bool:
	if not can_remove_selected():
		return false
	if selected_handle != "":
		var id := selected_handle
		selected_handle = ""
		return report(session.remove_runoff_handle(id))
	var area := selected_area
	clear_selection()
	return report(session.remove_runoff_area(area))


## The list's text for one area view: its name and surface, marked when it does not build.
func row_text(view: Dictionary) -> String:
	var label := ""
	for surface: Dictionary in _surfaces:
		if surface["value"] == view["surface"]:
			label = surface["label"]
	var mark := BROKEN_MARK if view["error"] != "" else ""
	return "%s · %s%s" % [view["name"], label, mark]


func refresh() -> void:
	var views: Array = session.runoff_views()
	_drop_missing_selection(views)
	layer_list.clear()
	_listed.clear()
	for i in range(views.size() - 1, -1, -1):
		var view: Dictionary = views[i]
		layer_list.add_item(row_text(view))
		_listed.append(view["id"])
		if view["id"] == selected_area:
			layer_list.select(layer_list.item_count - 1)
	layer_list.visible = not views.is_empty()
	add_menu.text = PLACE_AREA_TEXT if adding_kind == Adding.AREA else ADD_AREA_TEXT
	up_button.disabled = selected_area == ""
	down_button.disabled = selected_area == ""
	point_button.disabled = not editing() or selected_area == ""
	point_button.text = ADDING_POINT_TEXT if adding_kind == Adding.POINT else ADD_POINT_TEXT
	hint.text = NO_AREAS_TEXT if views.is_empty() else EDIT_HINT_TEXT


## Drops a selected area or handle that no longer exists (removed or undone).
func _drop_missing_selection(views: Array) -> void:
	if not views.any(func(v: Dictionary) -> bool: return v["id"] == selected_area):
		clear_selection()
		return
	if selected_handle == "":
		return
	var handles: Array = session.runoff_handles()
	if not handles.any(func(h: Dictionary) -> bool: return h["id"] == selected_handle):
		selected_handle = ""
