## The menu bar across the top of the window (C+ design): the app name, the menus
## (File, Edit, View, Tools, Help) built from the shared command list, then on the
## right the file and export status and a Search (Ctrl+K) button. On macOS Godot
## moves the menus into the system menu bar (MenuBar.prefer_global_menu).
##
## The menus show each command's shortcut but never run it themselves: the
## editor's key handler runs every shortcut from the same list, so a key does one
## thing however the menus are shown.
extends PanelContainer

## The Search button was pressed (opens the command palette).
signal search_pressed

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")

## The bar's height, pixels.
const HEIGHT := 34
## Gap between the bar's parts, pixels.
const GAP := 6
## Text before the shortcut on the Search button.
const SEARCH_TEXT := "Search"
## Shortcut shown on the Search button.
const SEARCH_KEY_TEXT := "Ctrl+K"

var app_name := Label.new()
var menus := MenuBar.new()
## The file name and last export, on the right.
var status := Label.new()
var search_button := Button.new()
## The command list the menus show (ui/shell/commands.gd).
var commands: RefCounted
## Each menu's PopupMenu, by title.
var popups := {}


func _init() -> void:
	custom_minimum_size.y = HEIGHT
	add_theme_stylebox_override("panel", EditorTheme.box(EditorTheme.COLOUR_CONTROL, 0, Color.TRANSPARENT, GAP, 0))
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", GAP)
	add_child(row)
	app_name.text = ProjectSettings.get_setting("application/config/name", "")
	app_name.theme_type_variation = EditorTheme.TITLE_VARIATION
	row.add_child(app_name)
	menus.flat = true
	row.add_child(menus)
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(spacer)
	status.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	row.add_child(status)
	search_button.text = "%s  %s" % [SEARCH_TEXT, SEARCH_KEY_TEXT]
	search_button.icon = Icons.texture("search")
	search_button.flat = true
	search_button.tooltip_text = "Search tools and commands"
	search_button.pressed.connect(search_pressed.emit)
	row.add_child(search_button)


## Builds one menu per menu name in `command_list`, in order.
func build(command_list: RefCounted) -> void:
	commands = command_list
	for title: String in commands.menus():
		var popup := PopupMenu.new()
		popup.name = title
		menus.add_child(popup)
		popups[title] = popup
		popup.about_to_popup.connect(fill.bind(title))
		fill(title)


## Refills menu `title` from the commands: their enabled state and submenu entries
## change as the track does, so this runs each time the menu opens.
func fill(title: String) -> void:
	var popup: PopupMenu = popups[title]
	for child in popup.get_children():
		child.queue_free()
	popup.clear(true)
	for entry: RefCounted in commands.in_menu(title):
		if entry.separator_before and popup.item_count > 0:
			popup.add_separator()
		if entry.is_submenu():
			popup.add_submenu_node_item(entry.label, _submenu(entry))
		else:
			_add_item(popup, entry)
	if not popup.index_pressed.is_connected(_on_index_pressed):
		popup.index_pressed.connect(_on_index_pressed.bind(popup))


## Adds a plain command: its label, its shortcut shown (never run by the menu), and
## its enabled state. The command's id is kept as the item's metadata.
func _add_item(popup: PopupMenu, entry: RefCounted) -> void:
	popup.add_item(entry.label)
	var at := popup.item_count - 1
	popup.set_item_metadata(at, entry.id)
	popup.set_item_disabled(at, not entry.is_enabled())
	var shortcut: Shortcut = entry.shortcut()
	if shortcut != null:
		popup.set_item_shortcut(at, shortcut)
		popup.set_item_shortcut_disabled(at, true)


## A submenu filled with `entry`'s entries now; each entry's action is its metadata.
func _submenu(entry: RefCounted) -> PopupMenu:
	var sub := PopupMenu.new()
	for item: Dictionary in entry.entries():
		if item.has("checked"):
			sub.add_check_item(item["label"])
			sub.set_item_checked(sub.item_count - 1, item["checked"])
		else:
			sub.add_item(item["label"])
		var at := sub.item_count - 1
		sub.set_item_disabled(at, item.get("disabled", false))
		sub.set_item_metadata(at, item.get("action", Callable()))
	sub.index_pressed.connect(_on_index_pressed.bind(sub))
	return sub


## Runs the chosen item: a command by id, or a submenu entry's own action.
func _on_index_pressed(index: int, popup: PopupMenu) -> void:
	activate(popup, index)


## Runs item `index` of `popup`. Returns true if something ran.
func activate(popup: PopupMenu, index: int) -> bool:
	var meta: Variant = popup.get_item_metadata(index)
	if meta is Callable:
		if not (meta as Callable).is_valid():
			return false
		(meta as Callable).call()
		return true
	return meta is String and commands.run(meta)


## Shows `text` (file name and export state) on the right.
func set_status(text: String) -> void:
	status.text = text
