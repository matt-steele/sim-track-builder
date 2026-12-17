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


## Builds one menu per menu name in `command_list`, in order. Each menu's items and
## submenu nodes are made here once and only updated in place afterwards.
func build(command_list: RefCounted) -> void:
	commands = command_list
	for title: String in commands.menus():
		var popup := PopupMenu.new()
		popup.name = title
		menus.add_child(popup)
		popups[title] = popup
		popup.index_pressed.connect(_on_index_pressed.bind(popup))
		_build_items(popup, title)
		popup.about_to_popup.connect(fill.bind(title))


## Adds menu `title`'s items to `popup` once: commands, separators and one
## persistent submenu node for each submenu command.
func _build_items(popup: PopupMenu, title: String) -> void:
	for entry: RefCounted in commands.in_menu(title):
		if entry.separator_before and popup.item_count > 0:
			popup.add_separator()
		if entry.is_submenu():
			var sub := PopupMenu.new()
			sub.index_pressed.connect(_on_index_pressed.bind(sub))
			popup.add_submenu_node_item(entry.label, sub)
			popup.set_item_metadata(popup.item_count - 1, entry.id)
		else:
			_add_item(popup, entry)
	fill(title)


## Brings menu `title` up to date: each command's enabled state and each submenu's
## entries change as the track does, so this runs each time the menu opens. It
## never frees or replaces a node and only touches an item whose state changed:
## macOS keeps native menu items pointing at these nodes while a menu is open, and
## freeing one under it crashed the editor.
func fill(title: String) -> void:
	var popup: PopupMenu = popups[title]
	for entry: RefCounted in commands.in_menu(title):
		var at := _item_of(popup, entry.id)
		if at < 0:
			continue
		if entry.is_submenu():
			_refresh_submenu(popup.get_item_submenu_node(at), entry.entries())
		elif popup.is_item_disabled(at) == entry.is_enabled():
			popup.set_item_disabled(at, not entry.is_enabled())


## The index of the item that stands for command `id` in `popup`, or -1.
func _item_of(popup: PopupMenu, id: String) -> int:
	for at in popup.item_count:
		if popup.get_item_metadata(at) == id:
			return at
	return -1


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


## Makes submenu `sub` show `items` (label, optional checked, disabled and action),
## leaving it alone when it already does. Each item's action is its metadata.
func _refresh_submenu(sub: PopupMenu, items: Array) -> void:
	# Step 1: nothing to do when the labels and states already match.
	if _submenu_matches(sub, items):
		return
	# Step 2: otherwise refill the same node (never replace it).
	sub.clear()
	for item: Dictionary in items:
		if item.has("checked"):
			sub.add_check_item(item["label"])
			sub.set_item_checked(sub.item_count - 1, item["checked"])
		else:
			sub.add_item(item["label"])
		var at := sub.item_count - 1
		sub.set_item_disabled(at, item.get("disabled", false))
		sub.set_item_metadata(at, item.get("action", Callable()))


## Whether `sub` already shows `items` (labels, checks and disabled flags). Actions
## are lambdas made afresh on each call, so they are not compared: a match just
## stores the current ones as the items' metadata (no native menu change).
func _submenu_matches(sub: PopupMenu, items: Array) -> bool:
	# Step 1: compare what the menu shows.
	if sub.item_count != items.size():
		return false
	for at in items.size():
		var item: Dictionary = items[at]
		if sub.get_item_text(at) != item["label"] or sub.is_item_disabled(at) != item.get("disabled", false):
			return false
		if sub.is_item_checkable(at) != item.has("checked") or (item.has("checked") and sub.is_item_checked(at) != item["checked"]):
			return false
	# Step 2: the same items, so only keep the current actions.
	for at in items.size():
		sub.set_item_metadata(at, items[at].get("action", Callable()))
	return true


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
