## Opens and closes the editing tools (C+ design): one tool at a time, shown in the
## tool card and pressed in the dock. Opening a tool is its edit mode (it turns the
## panel's map editing on), so the old per-card "Edit on map" switches are hidden.
## Changing tool clears the selection (U-36), and a map click never switches tool
## (B-04), so what is selected always belongs to the open tool.
extends RefCounted

const Tools := preload("res://ui/shell/tools.gd")
const ToolViews := preload("res://ui/shell/tool_views.gd")

## The editor window (main.gd), whose members hold the panels named in Tools.
var editor: Control
## True while a tool is opening or closing, so the refreshes that causes do not
## switch tools again.
var busy := false
## Which view each tool needs, and the return to the user's view (U-35).
var views: ToolViews




func _init(editor_window: Control) -> void:
	editor = editor_window
	views = ToolViews.new(editor_window.prefs)


## The panel of tool `id`.
func panel_of(id: String) -> Control:
	return editor.get(Tools.find(id)["panel"])


## Adds every tool's panel to the tool card as a page and hides its edit switch.
func add_pages() -> void:
	for tool: Dictionary in Tools.TOOLS:
		var panel := panel_of(tool["id"])
		editor.tool_card.add_page(tool["id"], panel)
		panel.shows_edit_switch = false
		if "edit_toggle" in panel:
			panel.edit_toggle.visible = false


## Opens tool `id` (closing any other), turning its map editing on.
func open(id: String) -> void:
	if editor.tool_card.open_id == id:
		return
	busy = true
	editor.deselect()
	_set_editing(editor.tool_card.open_id, false)
	_show_view(views.on_open(id, editor.map_area.current))
	editor.tool_card.show_tool(Tools.find(id))
	editor.tool_dock.show_open(id)
	_set_editing(id, true)
	busy = false
	editor.refresh()


## Closes the open tool, turning its map editing off.
func close() -> void:
	if editor.tool_card.open_id == "":
		return
	busy = true
	editor.deselect()
	_set_editing(editor.tool_card.open_id, false)
	_show_view(views.on_close(editor.map_area.current))
	editor.tool_card.close()
	editor.tool_dock.show_open("")
	busy = false
	editor.refresh()


## Opens tool `id`, or closes it when it is already open (dock icon pressed again).
func toggle(id: String) -> void:
	if editor.tool_card.open_id == id:
		close()
	else:
		open(id)


## Shows view `which` unless it is showing already.
func _show_view(which: int) -> void:
	if editor.map_area.current != which:
		editor.map_area.show_view(which)


## The user picked a view: remember it for the open tool and cancel any return to the
## view before the tool opened. Views a tool switches to itself are not the user's.
func on_view_changed(which: int) -> void:
	if not busy:
		views.on_user_view(editor.tool_card.open_id, which)


## Turns tool `id`'s map editing on or off, if it has any.
func _set_editing(id: String, on: bool) -> void:
	if id == "":
		return
	var panel := panel_of(id)
	if panel.has_method("set_editing"):
		panel.set_editing(on)


## The tool owning the current selection, or "" with nothing selected.
func selection_tool() -> String:
	var e := editor
	var owners := [
		["line", e.line_panel.selected_point != ""],
		["pit", e.pit_panel.selected_handle != ""],
		["profile", e.profile_panel.selected_slice != ""],
		["areas", e.runoff_panel.selected_area != "" or e.runoff_panel.selected_handle != ""],
		["elevation", e.elevation_panel.selected_point != ""],
		["terrain", e.terrain_panel.has_selection()],
		["kerbs", e.kerb_panel.selected_kerb != ""],
		["walls", e.wall_panel.selected_wall != ""],
		["trees", e.tree_panel.selected_band != ""],
		["structures", e.structure_panel.selected_structure != ""],
		["timing", e.sector_panel.selected_line != ""],
		["grid", e.grid_panel.selected_kind != ""],
		["track", e.session.selected() >= 0],
	]
	for owner: Array in owners:
		if owner[1]:
			return owner[0]
	return ""

