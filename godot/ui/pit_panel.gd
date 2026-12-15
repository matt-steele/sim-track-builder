## The pit lane card (T-039): add or remove the pit lane, see how many boxes fit and any
## warnings, turn map editing on (the entry and exit merges, the body's start and the
## blend points become draggable), add blend points, list and add the lane's body
## elements, and set the whole lane's settings. It also holds the pit selection (a
## handle or a body element), which the pit inspector shows; drags in the view come
## here as edits too.
extends "res://ui/panel.gd"

const FieldGroup := preload("res://ui/field_group.gd")

## Handle kinds as TrackSession.pit_handles() names them.
const KIND_BLEND := "blend"
## Separates a blend's end from the point's id in a blend point's handle id.
const BLEND_SEPARATOR := "/"
## TrackSession's index for "no element".
const NO_ELEMENT := -1
## The settings group of the whole lane, for TrackSession.pit_settings().
const LANE_GROUP := "lane"
## Rows the body element list shows before it scrolls, and the height of one, pixels.
const VISIBLE_ROWS := 5
const ROW_PX := 24
## Words shown in the card.
const NO_LANE_TEXT := "No pit lane yet. One is added beside the selected element (or the first)."
const EDIT_HINT_TEXT := "Drag the entry and exit along either side of the track, the pink dots to move where each road meets the pit area, the lane's start to slide it, and blend points to shape the curves."
const ADD_BLEND_TEXT := "Add blend point"
const ADDING_BLEND_TEXT := "Click near a blend curve"
const BOXES_TEXT := "%d of %d boxes fit"
const NO_BUILD_TEXT := "The pit lane does not build: %s"

var add_lane_button := Button.new()
var summary := Label.new()
var warnings := Label.new()
var edit_toggle := CheckButton.new()
var blend_button := Button.new()
var list := ItemList.new()
var add_menu := MenuButton.new()
var lane_fields: VBoxContainer = FieldGroup.new()
var remove_lane_button := Button.new()
var hint := Label.new()
## The pit selection: a handle id (such as `entry` or `exit/n1`) or a body element, or neither.
var selected_handle := ""
var selected_element := NO_ELEMENT
## The controls shown only while the track has a pit lane.
var _lane_controls: Array[Control] = []


func _build() -> void:
	add_child(heading("Pit lane"))
	add_lane_button.text = "Add pit lane"
	add_lane_button.pressed.connect(add_lane)
	add_child(add_lane_button)
	add_child(summary)
	warnings.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	warnings.add_theme_color_override("font_color", EditorTheme.COLOUR_WARNING)
	add_child(warnings)
	edit_toggle.text = "Edit on map"
	edit_toggle.toggled.connect(set_editing)
	blend_button.toggle_mode = true
	blend_button.text = ADD_BLEND_TEXT
	blend_button.toggled.connect(_on_blend_toggled)
	list.custom_minimum_size.y = VISIBLE_ROWS * ROW_PX
	list.item_selected.connect(select_element)
	add_menu.text = "Add body element"
	add_menu.flat = false
	for kind in TrackSession.kind_names():
		add_menu.get_popup().add_item(kind.capitalize())
	add_menu.get_popup().index_pressed.connect(add_element)
	lane_fields.changed.connect(set_setting)
	remove_lane_button.text = "Remove pit lane"
	remove_lane_button.pressed.connect(remove_lane)
	_lane_controls = [edit_toggle, blend_button, heading("Body"), list, add_menu, lane_fields, remove_lane_button]
	for control in _lane_controls:
		add_child(control)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether the handles are shown and draggable.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a blend point.
func adding() -> bool:
	return editing() and blend_button.button_pressed


## Whether a pit handle or body element is selected.
func has_selection() -> bool:
	return selected_handle != "" or selected_element != NO_ELEMENT


## The pit end (`entry` or `exit`) of blend point handle `id`, or empty for any other handle.
static func blend_end(id: String) -> String:
	return id.get_slice(BLEND_SEPARATOR, 0) if id.contains(BLEND_SEPARATOR) else ""


## The card's box count line for a pit view from TrackSession.pit_view().
static func summary_text(view: Dictionary) -> String:
	if view.is_empty():
		return ""
	if view["error"] != "":
		return NO_BUILD_TEXT % view["error"]
	return BOXES_TEXT % [view["boxes"].size(), view["boxes_wanted"]]


## Turns map editing on or off; turning it off drops a selected handle and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_handle = ""
		blend_button.set_pressed_no_signal(false)
	selection_changed.emit()


func _on_blend_toggled(_on: bool) -> void:
	selection_changed.emit()


## Drops the pit selection without reporting it (the editor calls this when an element is picked).
func clear_selection() -> void:
	selected_handle = ""
	selected_element = NO_ELEMENT


## Selects handle `id`; a pit selection replaces the track element selection.
func select_handle(id: String) -> void:
	_select(id, NO_ELEMENT)
	selection_changed.emit()


## Selects body element `index`.
func select_element(index: int) -> void:
	_select("", index)
	selection_changed.emit()


## Sets the pit selection to handle `id` or body element `index` without reporting it,
## and clears the track element selection so only one thing is selected.
func _select(id: String, index: int) -> void:
	selected_handle = id
	selected_element = index
	session.select(NO_ELEMENT)


## Adds a pit lane beside the selected element, or the first when none is selected.
func add_lane() -> bool:
	return report(session.add_pit_lane(maxi(session.selected(), 0)))


## Removes the pit lane.
func remove_lane() -> bool:
	clear_selection()
	return report(session.remove_pit_lane())


## Drags handle `id` to map position `at`.
func move_handle(id: String, at: Vector2) -> bool:
	return report(session.move_pit_handle(id, at))


## Adds a blend point where the map was clicked, and selects it.
func add_blend_point(at: Vector2) -> bool:
	var result: Dictionary = session.add_blend_point_at(at)
	blend_button.set_pressed_no_signal(false)
	if result["error"] == "":
		_select(result["id"], NO_ELEMENT)
	return report(result["error"])


## Adds a body element of the `kind_index`-th type after the selected one (else at the end), and selects it.
func add_element(kind_index: int) -> bool:
	var at: int = selected_element + 1 if selected_element != NO_ELEMENT else session.pit_element_kinds().size()
	var ok := report(session.insert_pit_element(TrackSession.kind_names()[kind_index], at))
	if ok:
		select_element(at)
	return ok


## Sets the whole-lane setting at `path`.
func set_setting(path: String, value: Variant) -> bool:
	return report(session.set_pit_setting(path, value))


## Removes the selection: a blend point or a body element. Other handles cannot be removed.
func remove_selected() -> bool:
	if blend_end(selected_handle) != "":
		var id := selected_handle
		selected_handle = ""
		return report(session.remove_pit_handle(id))
	if selected_element != NO_ELEMENT:
		var index := selected_element
		selected_element = NO_ELEMENT
		return report(session.remove_pit_element(index))
	return false


## Whether the selection is something `remove_selected` can remove.
func can_remove_selected() -> bool:
	return blend_end(selected_handle) != "" or selected_element != NO_ELEMENT


func refresh() -> void:
	var has_lane: bool = session.has_pit_lane()
	var kinds: PackedStringArray = session.pit_element_kinds()
	_drop_missing_selection(kinds.size())
	add_lane_button.visible = not has_lane
	for control in _lane_controls:
		control.visible = has_lane
	edit_toggle.visible = has_lane and shows_edit_switch
	var view: Dictionary = session.pit_view()
	summary.text = summary_text(view)
	summary.visible = has_lane
	var warning_list: PackedStringArray = view.get("warnings", PackedStringArray())
	warnings.text = "\n".join(warning_list)
	warnings.visible = not warning_list.is_empty()
	blend_button.disabled = not editing()
	blend_button.text = ADDING_BLEND_TEXT if adding() else ADD_BLEND_TEXT
	list.clear()
	for i in kinds.size():
		list.add_item("%d. %s" % [i + 1, kinds[i].capitalize()])
	if selected_element != NO_ELEMENT:
		list.select(selected_element)
	lane_fields.show_fields(session.pit_settings(LANE_GROUP) if has_lane else [])
	hint.text = EDIT_HINT_TEXT if has_lane else NO_LANE_TEXT


## Drops a selected handle or body element that no longer exists (removed or undone).
func _drop_missing_selection(element_count: int) -> void:
	if selected_element >= element_count:
		selected_element = NO_ELEMENT
	if selected_handle == "":
		return
	var handles: Array = session.pit_handles()
	if not handles.any(func(h: Dictionary) -> bool: return h["id"] == selected_handle):
		selected_handle = ""
