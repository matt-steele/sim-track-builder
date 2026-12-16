## The drivable areas card (ground model G 4/5): the areas as layers, top of the stack
## first; "Add area" with a surface, then a click beside the track to place it; Up and
## Down to restack the selected area; "Edit on map" to show and drag the boundaries;
## "Add point" for a click on the selected area's boundary; "Add band" with a surface and
## a width, then two clicks beside the road for a verge band (T-021). It also holds the area
## selection (an area, and optionally one of its handles), which the area inspector
## shows; drags in the view come here as edits too.
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")
## Field name of an area's surface, as TrackSession.runoff_area_fields gives it.
const SURFACE_FIELD := "surface"

const RunoffView := preload("res://ui/runoff_view.gd")
const BandTool := preload("res://ui/runoff_band_tool.gd")
const CurveTool := preload("res://ui/runoff_curve_tool.gd")
const Rows := preload("res://ui/runoff_rows.gd")

## What the next map click adds.
enum Adding { NOTHING, AREA, POINT, BAND, CURVE }
## Words shown in the card.
const NO_AREAS_TEXT := "No drivable areas yet. Add one, then click beside the track to place it."
const EDIT_HINT_TEXT := "Drag the square anchors along the road edge and the round points to shape an area. Select a point to raise or lower it."
const DEFAULTS_TEXT := "Place default areas"
const DEFAULTS_TOOLTIP := "Replace every area with a gravel trap and asphalt run-off on the outside of each corner (one undo step)"
const SURFACE_TEXT := "Surface: %s"
const CHANGE_SURFACE_TEXT := "Change surface"
const REMOVE_AREA_TEXT := "Remove area"
const ADD_AREA_TEXT := "Add area"
const PLACE_AREA_TEXT := "Click beside the track"
const ADD_POINT_TEXT := "Add point"
const ADDING_POINT_TEXT := "Click on the boundary"
const ADD_BAND_TEXT := "Add band"
const BAND_START_TEXT := "Click where it starts"
const BAND_END_TEXT := "Click where it ends"
const BAND_WIDTH_TEXT := "Band width"
const BAND_HINT_TEXT := "Click beside the road where the band starts, then where it ends. It goes on the side of the first click."
const DRAW_AREA_TEXT := "Draw area"
const DRAWING_TEXT := "Drawing: %d points"
const MAKE_TEXT := "Make"
const MAKE_TOOLTIP := "Join the curve's ends to the nearest track edge or area edge and make the area"
const UNDO_POINT_TEXT := "Undo point"
const CANCEL_TEXT := "Cancel"
const CURVE_HINT_TEXT := "Click a curve beside the track, then Make. Its ends join the nearest track edge or area edge, so draw the closest area first, then the next one outside it."
const SIMPLIFY_TEXT := "Simplify"
const SIMPLIFY_TOOLTIP := "Drop the boundary points the selected area does not need, keeping its shape (one undo step)"
const SIMPLIFIED_TEXT := "Simplified: %d points dropped"
const ALREADY_SIMPLE_TEXT := "Nothing to simplify"
const BROKEN_MARK := "  ⚠"
## Rows the layer list shows before it scrolls, and the height of one, pixels.
const VISIBLE_ROWS := 5
const ROW_PX := 24

var defaults_button := Button.new()
var layer_list := ItemList.new()
var add_menu := MenuButton.new()
var surface_menu := MenuButton.new()
var remove_button := Button.new()
var simplify_button := Button.new()
var group_menu := OptionButton.new()
var simplify_note := Label.new()
var up_button := Button.new()
var down_button := Button.new()
var edit_toggle := CheckButton.new()
var point_button := Button.new()
var hint := Label.new()
var band_menu := MenuButton.new()
var band_width: SpinBox = UnitSpin.new()
## Remembers a verge band's first click while it is being placed.
var band := BandTool.new()
## The "Draw area" menu, its Make, Undo point and Cancel buttons, and the curve being drawn.
var draw_menu := MenuButton.new()
var make_button := Button.new()
var undo_point_button := Button.new()
var cancel_button := Button.new()
var curve := CurveTool.new()
## The selection: an area id, and one of its handle ids (such as `a1/0`) or empty.
var selected_area := ""
var selected_handle := ""
## What the next map click adds, and the surface of an area being added.
var adding_kind := Adding.NOTHING
var _pending_surface := ""
## Area ids in the order the list shows them (top of the stack first).
var _listed: Array[String] = []
## How the list is ordered (`runoff_rows.gd` Order).
var list_order: Rows.Order = Rows.Order.BY_CORNER
var _surfaces: Array = []


func _build() -> void:
	add_child(heading("Drivable areas"))
	defaults_button.text = DEFAULTS_TEXT
	defaults_button.tooltip_text = DEFAULTS_TOOLTIP
	defaults_button.pressed.connect(place_defaults)
	add_child(defaults_button)
	for label: String in Rows.ORDER_LABELS:
		group_menu.add_item(label)
	group_menu.item_selected.connect(func(i: int) -> void: set_list_order(i as Rows.Order))
	add_child(group_menu)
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
	add_child(_selected_row())
	add_child(simplify_note)
	add_child(_band_row())
	add_child(_curve_row())
	edit_toggle.text = "Edit on map"
	edit_toggle.toggled.connect(set_editing)
	add_child(edit_toggle)
	point_button.toggle_mode = true
	point_button.toggled.connect(_on_point_toggled)
	add_child(point_button)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## What can be done to the selected area from the card: change its surface, or remove it
## (T-134). Both wait for an area to be selected; the area inspector has them too.
func _selected_row() -> HBoxContainer:
	var row := HBoxContainer.new()
	surface_menu.flat = false
	for surface: Dictionary in _surfaces:
		surface_menu.get_popup().add_item(surface["label"])
	surface_menu.get_popup().index_pressed.connect(func(i: int) -> void: change_surface(_surfaces[i]["value"]))
	remove_button.text = REMOVE_AREA_TEXT
	remove_button.pressed.connect(remove_selected_area)
	simplify_button.text = SIMPLIFY_TEXT
	simplify_button.tooltip_text = SIMPLIFY_TOOLTIP
	simplify_button.pressed.connect(simplify_selected)
	simplify_note.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	for control in [surface_menu, remove_button, simplify_button]:
		row.add_child(control)
	return row


## The "Draw area" menu (one item per surface) with Make, Undo point and Cancel (T-223); the
## three buttons show only while a curve is being drawn.
func _curve_row() -> HBoxContainer:
	var row := HBoxContainer.new()
	draw_menu.flat = false
	for surface: Dictionary in _surfaces:
		draw_menu.get_popup().add_item(surface["label"])
	draw_menu.get_popup().index_pressed.connect(func(i: int) -> void: start_drawing(_surfaces[i]["value"]))
	make_button.text = MAKE_TEXT
	make_button.tooltip_text = MAKE_TOOLTIP
	make_button.pressed.connect(make_curve)
	undo_point_button.text = UNDO_POINT_TEXT
	undo_point_button.pressed.connect(undo_curve_point)
	cancel_button.text = CANCEL_TEXT
	cancel_button.pressed.connect(cancel_drawing)
	for control in [draw_menu, make_button, undo_point_button, cancel_button]:
		row.add_child(control)
	return row


## The "Add band" menu (one item per surface) and the band width box, limits from the session.
func _band_row() -> HBoxContainer:
	var row := HBoxContainer.new()
	band_menu.flat = false
	for surface: Dictionary in _surfaces:
		band_menu.get_popup().add_item(surface["label"])
	band_menu.get_popup().index_pressed.connect(func(i: int) -> void: start_adding_band(_surfaces[i]["value"]))
	var limits: Dictionary = TrackSession.runoff_band_defaults()
	band_width.set_metric_range(limits["min_m"], limits["max_m"], limits["step_m"])
	band_width.show_metric(limits["width_m"])
	band_width.tooltip_text = BAND_WIDTH_TEXT
	row.add_child(band_menu)
	row.add_child(band_width)
	return row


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
	_stop_adding()
	_pending_surface = surface
	adding_kind = Adding.AREA
	edit_toggle.set_pressed_no_signal(true)
	selection_changed.emit()


## Waits for two map clicks to place a verge band of `surface` at the width in the box.
func start_adding_band(surface: String) -> void:
	_stop_adding()
	band.begin(surface, band_width.metric_value())
	adding_kind = Adding.BAND
	edit_toggle.set_pressed_no_signal(true)
	selection_changed.emit()


## Waits for map clicks that draw an open curve of `surface`; Make then adds the area.
func start_drawing(surface: String) -> void:
	_stop_adding()
	curve.begin(surface)
	adding_kind = Adding.CURVE
	edit_toggle.set_pressed_no_signal(true)
	selection_changed.emit()


## Makes the area from the curve drawn so far, selects it and reports any refusal.
func make_curve() -> bool:
	if adding_kind != Adding.CURVE:
		return false
	var result: Dictionary = curve.make(session)
	_stop_adding()
	if result["error"] == "":
		_select(result["id"], "")
	return report(result["error"])


## Drops the last click of the curve being drawn.
func undo_curve_point() -> void:
	curve.undo_point()
	selection_changed.emit()


## Gives up the curve being drawn.
func cancel_drawing() -> void:
	_stop_adding()
	selection_changed.emit()


func _on_point_toggled(on: bool) -> void:
	adding_kind = Adding.POINT if on else Adding.NOTHING
	selection_changed.emit()


## Forgets a pending add.
func _stop_adding() -> void:
	adding_kind = Adding.NOTHING
	_pending_surface = ""
	band.cancel()
	curve.cancel()
	point_button.set_pressed_no_signal(false)


## Drops the selection without reporting it (the editor calls this when something else is picked).
func clear_selection() -> void:
	simplify_note.text = ""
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
	if area != selected_area:
		simplify_note.text = ""
	selected_area = area
	selected_handle = handle
	session.select(-1)


## Drags handle `id` to map position `at`.
func move_handle(id: String, at: Vector2) -> bool:
	return report(session.move_runoff_handle(id, at))


## A map click while adding: places the pending area there, marks one end of a band
## (the band is added on the second), or adds a point to the selected area's
## boundary; a new area or point is selected afterwards.
func tapped(at: Vector2) -> bool:
	if adding_kind == Adding.BAND:
		return _band_tapped(at)
	if adding_kind == Adding.CURVE:
		curve.add_point(at)
		selection_changed.emit()
		return true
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


## A click while placing a band: the first marks its start (and keeps waiting), the
## second adds it and selects it.
func _band_tapped(at: Vector2) -> bool:
	var first := not band.has_start
	var result: Dictionary = band.click(session, at)
	if first:
		selection_changed.emit()
		return true
	_stop_adding()
	if result["error"] == "":
		_select(result["id"], "")
	return report(result["error"])


## The band menu's text: what the next click does while placing a band.
func band_menu_text() -> String:
	if adding_kind != Adding.BAND:
		return ADD_BAND_TEXT
	return BAND_END_TEXT if band.has_start else BAND_START_TEXT


## Replaces every area with the defaults at the corners (one undo step), dropping the
## selection and any pending add.
func place_defaults() -> bool:
	_stop_adding()
	clear_selection()
	return report(session.place_default_areas())


## Changes the selected area to `surface` (a save name such as "gravel").
func change_surface(surface: String) -> bool:
	return selected_area != "" and report(session.set_runoff_area_field(selected_area, SURFACE_FIELD, surface))


## Removes the whole selected area, whichever of its handles is selected (one undo step).
func remove_selected_area() -> bool:
	if selected_area == "":
		return false
	var area := selected_area
	clear_selection()
	return report(session.remove_runoff_area(area))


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


## The words for surface `value` (a save name), or empty for an unknown one.
func surface_label(value: String) -> String:
	for surface: Dictionary in _surfaces:
		if surface["value"] == value:
			return surface["label"]
	return ""


## The list's text for one area view: its name and surface, marked when it does not build.
func row_text(view: Dictionary) -> String:
	var label := surface_label(view["surface"])
	var mark := BROKEN_MARK if view["error"] != "" else ""
	return "%s · %s%s" % [view["name"], label, mark]


func refresh() -> void:
	var views: Array = session.runoff_views()
	_drop_missing_selection(views)
	_fill_list(views)
	layer_list.visible = not views.is_empty()
	add_menu.text = PLACE_AREA_TEXT if adding_kind == Adding.AREA else ADD_AREA_TEXT
	band_menu.text = band_menu_text()
	_refresh_curve_row()
	up_button.disabled = selected_area == ""
	down_button.disabled = selected_area == ""
	remove_button.disabled = selected_area == ""
	simplify_button.disabled = selected_area == ""
	group_menu.visible = not views.is_empty()
	surface_menu.disabled = selected_area == ""
	surface_menu.text = _surface_menu_text(views)
	point_button.disabled = not editing() or selected_area == ""
	point_button.text = ADDING_POINT_TEXT if adding_kind == Adding.POINT else ADD_POINT_TEXT
	hint.text = _hint_text(views.is_empty())


## Shows the draw menu's progress and the Make, Undo point and Cancel buttons while drawing.
func _refresh_curve_row() -> void:
	var drawing := adding_kind == Adding.CURVE
	draw_menu.text = DRAWING_TEXT % curve.points.size() if drawing else DRAW_AREA_TEXT
	for button: Button in [make_button, undo_point_button, cancel_button]:
		button.visible = drawing
	make_button.disabled = not curve.can_make()
	undo_point_button.disabled = curve.points.is_empty()


## Fills the list from `views` in the chosen order: a muted heading row above each
## corner's areas when grouped by corner, then the selected area highlighted and in view.
func _fill_list(views: Array) -> void:
	layer_list.clear()
	_listed.clear()
	var by_id := {}
	for view: Dictionary in views:
		by_id[view["id"]] = view
	for row: Dictionary in Rows.rows(views, list_order):
		var index := layer_list.add_item(row["heading"] if row["id"] == "" else row_text(by_id[row["id"]]), null, row["id"] != "")
		_listed.append(row["id"])
		if row["id"] == "":
			layer_list.set_item_custom_fg_color(index, Rows.HEADING_COLOUR)
		elif row["id"] == selected_area:
			layer_list.select(index)
			layer_list.ensure_current_is_visible()


## Orders the list by corner or by layer.
func set_list_order(order: Rows.Order) -> void:
	list_order = order
	group_menu.select(order)
	refresh()


## Drops the selected area's unneeded boundary points (T-130) and says how many went.
func simplify_selected() -> bool:
	if selected_area == "":
		return false
	var result: Dictionary = session.simplify_runoff_area(selected_area)
	simplify_note.text = ""
	if result["error"] == "":
		simplify_note.text = SIMPLIFIED_TEXT % result["removed"] if result["removed"] > 0 else ALREADY_SIMPLE_TEXT
	return report(result["error"])


## The surface menu's text: the selected area's surface, or a prompt with none selected.
func _surface_menu_text(views: Array) -> String:
	for view: Dictionary in views:
		if view["id"] == selected_area:
			return SURFACE_TEXT % surface_label(view["surface"])
	return CHANGE_SURFACE_TEXT


## The hint under the card: how to place a band while placing one, otherwise how to start or edit.
func _hint_text(empty: bool) -> String:
	if adding_kind == Adding.BAND:
		return BAND_HINT_TEXT
	if adding_kind == Adding.CURVE:
		return CURVE_HINT_TEXT
	return NO_AREAS_TEXT if empty else EDIT_HINT_TEXT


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
