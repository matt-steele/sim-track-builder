## Preferences (File > Preferences..., Ctrl+,): a list of pages on the left and the
## chosen page on the right. General holds the display units (metric or imperial);
## Editor holds the view each tool prefers (U-35). A page is added here only when it has
## settings (U-26): there are no empty placeholder pages.
## Changes apply at once and are saved in preferences.cfg.
extends AcceptDialog

## The display units changed; `system` is a Units.System.
signal units_changed(system: int)

const EditorTheme := preload("res://ui/editor_theme.gd")
const Preferences := preload("res://ui/preferences.gd")
const Units := preload("res://ui/units.gd")
const Tools := preload("res://ui/shell/tools.gd")
const ToolViews := preload("res://ui/shell/tool_views.gd")
const MapArea := preload("res://ui/map_area.gd")
const BlenderStrip := preload("res://ui/shell/blender_strip.gd")

## Page names, in list order.
const PAGES := ["General", "Editor", "Export"]
## Index of the page with the units, and of the page with the tool views.
const GENERAL_PAGE := 0
const EDITOR_PAGE := 1
const EXPORT_PAGE := 2
## Heading and help of the Export page (TP-141 phase 2).
const EXPORT_HEADING := "Blender"
const EXPORT_HELP := "Polished exports run Blender in the background. This is the same status the Export dialog shows."
## Heading, help and row label of the tool views choice (U-35).
const VIEWS_HEADING := "Preferred views"
const VIEWS_HELP := "A tool changes the view only when it cannot work in the one showing, and then takes the view chosen here. Choosing a view while the tool is open sets it too."
const VIEWS_ROW_TEXT := "%s opens in"
## Help under the units choice.
const UNITS_HELP := "Lengths and speeds are shown in these units. Track files always store metres."
## The example under the units choice: a road width in the chosen units.
const EXAMPLE_TEXT := "Example: a %s wide road"
const EXAMPLE_WIDTH_M := 12.0
## Size of the dialog and width of the page list, pixels.
const DIALOG_SIZE := Vector2i(640, 420)
const PAGE_LIST_WIDTH := 170

## Remembered choices (ui/preferences.gd); null keeps choices for this run only.
var prefs: RefCounted
## The units shown now.
var units: Units.System = Units.System.METRIC
var page_list := ItemList.new()
## One page container per page, in PAGES order; one shows at a time.
var pages: Array[Control] = []
## The Metric and Imperial buttons, in Units.System order.
var unit_buttons: Array[Button] = []
## The view choice of each tool that works in more than one view: tool id to its drop-down.
var view_choices := {}
var example := Label.new()
## The Blender status on the Export page.
var blender_strip: PanelContainer = BlenderStrip.new()
## Reads Blender's state and runs its download (null until `bind_blender`).
var blender_reader: RefCounted


func _init() -> void:
	title = "Preferences"
	ok_button_text = "Done"
	size = DIALOG_SIZE
	var split := HBoxContainer.new()
	split.add_theme_constant_override("separation", EditorTheme.SPACING_SECTION)
	add_child(split)
	page_list.custom_minimum_size.x = PAGE_LIST_WIDTH
	for name: String in PAGES:
		page_list.add_item(name)
	page_list.item_selected.connect(show_page)
	split.add_child(page_list)
	var stack := Control.new()
	stack.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(stack)
	for name: String in PAGES:
		var page: VBoxContainer = _page_at(pages.size())
		page.set_anchors_preset(Control.PRESET_FULL_RECT)
		stack.add_child(page)
		pages.append(page)
	show_page(0)


## Reads the saved units from `preferences` (or keeps metric with none) and shows them.
func setup(preferences: RefCounted) -> void:
	prefs = preferences
	if prefs != null:
		units = Units.system_from_name(prefs.get_text(Preferences.KEY_UNITS))
	_show_units()
	_show_views()


## The page built for index `index` of PAGES.
func _page_at(index: int) -> VBoxContainer:
	match index:
		GENERAL_PAGE:
			return _general_page()
		EDITOR_PAGE:
			return _editor_page()
	return _export_page()


## The Export page: Blender's status with its one-click fix.
func _export_page() -> VBoxContainer:
	var page := VBoxContainer.new()
	page.add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	var heading := Label.new()
	heading.text = EXPORT_HEADING
	heading.theme_type_variation = EditorTheme.TITLE_VARIATION
	page.add_child(heading)
	var help := Label.new()
	help.text = EXPORT_HELP
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	help.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	page.add_child(help)
	blender_strip.action_pressed.connect(_on_blender_action)
	page.add_child(blender_strip)
	return page


## Shows Blender's state from `reader` (blender_status_reader.gd) and keeps it current.
func bind_blender(reader: RefCounted) -> void:
	blender_reader = reader
	reader.changed.connect(refresh_blender)
	refresh_blender()


## Redraws the Blender strip from a fresh read.
func refresh_blender() -> void:
	if blender_reader != null:
		blender_strip.show_status(blender_reader.read())


## The strip's button: starts the download, or cancels the one running.
func _on_blender_action(downloading: bool) -> void:
	if downloading:
		blender_reader.cancel()
	else:
		blender_reader.install()
	refresh_blender()


## The General page: the units choice, its help and a live example.
func _general_page() -> VBoxContainer:
	var page := VBoxContainer.new()
	page.add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	var heading := Label.new()
	heading.text = "Units"
	heading.theme_type_variation = EditorTheme.TITLE_VARIATION
	page.add_child(heading)
	var row := HBoxContainer.new()
	var group := ButtonGroup.new()
	for system: int in Units.System.values():
		var button := Button.new()
		button.text = Units.SYSTEM_LABELS[system]
		button.toggle_mode = true
		button.button_group = group
		button.pressed.connect(set_units.bind(system))
		row.add_child(button)
		unit_buttons.append(button)
	page.add_child(row)
	var help := Label.new()
	help.text = UNITS_HELP
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	help.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	page.add_child(help)
	page.add_child(example)
	return page


## The Editor page: the preferred view of each tool that can work in more than one.
func _editor_page() -> VBoxContainer:
	var page := VBoxContainer.new()
	page.add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	var heading := Label.new()
	heading.text = VIEWS_HEADING
	heading.theme_type_variation = EditorTheme.TITLE_VARIATION
	page.add_child(heading)
	var help := Label.new()
	help.text = VIEWS_HELP
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	help.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	page.add_child(help)
	for tool: Dictionary in Tools.TOOLS:
		var views := ToolViews.supported(tool["id"])
		if views.size() < 2:
			continue
		var row := HBoxContainer.new()
		var label := Label.new()
		label.text = VIEWS_ROW_TEXT % tool["title"]
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(label)
		var choice := OptionButton.new()
		for view: int in views:
			choice.add_item(MapArea.LABELS[view], view)
		choice.item_selected.connect(_on_view_chosen.bind(tool["id"], choice))
		row.add_child(choice)
		page.add_child(row)
		view_choices[tool["id"]] = choice
	return page


## Shows page `index` and selects it in the list.
func show_page(index: int) -> void:
	page_list.select(index)
	if index == EXPORT_PAGE:
		refresh_blender()
	for k in pages.size():
		pages[k].visible = k == index


## Switches the display units, saves the choice and reports it.
func set_units(system: Units.System) -> void:
	units = system
	if prefs != null:
		prefs.set_text(Preferences.KEY_UNITS, Units.system_name(system))
	_show_units()
	units_changed.emit(system)


## Presses the button of the current units and updates the example.
func _show_units() -> void:
	for k in unit_buttons.size():
		unit_buttons[k].set_pressed_no_signal(k == units)
	example.text = EXAMPLE_TEXT % Units.text(EXAMPLE_WIDTH_M, "m", units)


## The drop-down of tool `id` picked an item: remember that view for the tool.
func _on_view_chosen(index: int, id: String, choice: OptionButton) -> void:
	ToolViews.new(prefs).set_preferred(id, choice.get_item_id(index))


## Shows each tool's remembered preferred view in its drop-down.
func _show_views() -> void:
	var views := ToolViews.new(prefs)
	for id: String in view_choices:
		var choice: OptionButton = view_choices[id]
		choice.select(choice.get_item_index(views.preferred(id)))
