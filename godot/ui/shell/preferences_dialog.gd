## Preferences (File > Preferences..., Ctrl+,): a list of pages on the left and the
## chosen page on the right. General holds the display units (metric or imperial);
## Editor, Export and Appearance are placeholders for settings still to come.
## Changes apply at once and are saved in preferences.cfg.
extends AcceptDialog

## The display units changed; `system` is a Units.System.
signal units_changed(system: int)

const EditorTheme := preload("res://ui/editor_theme.gd")
const Preferences := preload("res://ui/preferences.gd")
const Units := preload("res://ui/units.gd")

## Page names, in list order; General is first and the only one with settings yet.
const PAGES := ["General", "Editor", "Export", "Appearance"]
## Text on the pages that have no settings yet; %s is the page name.
const PLACEHOLDER_TEXT := "%s settings will appear here as they are added."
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
var example := Label.new()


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
		var page := _general_page() if pages.is_empty() else _placeholder(name)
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


## A page with no settings yet.
static func _placeholder(name: String) -> VBoxContainer:
	var page := VBoxContainer.new()
	var text := Label.new()
	text.text = PLACEHOLDER_TEXT % name
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	text.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	page.add_child(text)
	return page


## Shows page `index` and selects it in the list.
func show_page(index: int) -> void:
	page_list.select(index)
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
