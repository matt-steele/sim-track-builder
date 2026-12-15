## Every command the editor offers, in one list: the menu bar, the keyboard
## shortcuts and the Ctrl+K palette are all built from it, so a command's name,
## key and action are written once. A command whose `items` is set is a submenu
## (Open recent, Open preset, Export to) whose entries are listed when it opens.
extends RefCounted


## One thing the user can do.
class Command:
	extends RefCounted
	## Stable id, for tests and lookups.
	var id := ""
	## Text in menus and the palette.
	var label := ""
	## The menu it is listed in ("File", "Edit", ...); empty for palette-only commands.
	var menu := ""
	## What it does. Returns anything; the result is ignored.
	var action := Callable()
	## The key, or KEY_NONE for none; `command` means Ctrl (Cmd on macOS) is held.
	var key: Key = KEY_NONE
	var command := false
	var shift := false
	## Whether it can run now; an invalid Callable means always.
	var enabled := Callable()
	## Builds a submenu's entries: an Array of {label, action, checked?, disabled?}.
	var items := Callable()
	## A separator is drawn above it in its menu.
	var separator_before := false
	## Whether the Ctrl+K palette lists it (off for key-only twins such as Ctrl+Y).
	var in_palette := true

	## Whether the command can run now.
	func is_enabled() -> bool:
		return not enabled.is_valid() or enabled.call()

	## Whether this command opens a submenu instead of running.
	func is_submenu() -> bool:
		return items.is_valid()

	## The submenu's entries now (empty for a plain command).
	func entries() -> Array:
		return items.call() if is_submenu() else []

	## The key as an input event (Ctrl maps to Cmd on macOS), or null with no key.
	func key_event() -> InputEventKey:
		if key == KEY_NONE:
			return null
		var event := InputEventKey.new()
		event.keycode = key
		event.command_or_control_autoremap = command
		event.shift_pressed = shift
		return event

	## The key as a Shortcut for a menu item to show, or null with no key.
	func shortcut() -> Shortcut:
		var event := key_event()
		if event == null:
			return null
		var result := Shortcut.new()
		result.events = [event]
		return result

	## The key as text, such as "Ctrl+S", or "" with no key.
	func shortcut_text() -> String:
		var event := key_event()
		return "" if event == null else event.as_text()

	## Whether key press `event` is this command's key. Ctrl and Cmd both count as command.
	func matches(event: InputEventKey) -> bool:
		if key == KEY_NONE or event.keycode != key:
			return false
		var held_command := event.ctrl_pressed or event.meta_pressed
		return held_command == command and event.shift_pressed == shift and not event.alt_pressed


## The commands, in the order they were added (menus list them in this order).
var _list: Array[Command] = []


## Adds a command and returns it so callers can set more of it (key, enabled, ...).
func add(id: String, label: String, menu: String, action := Callable()) -> Command:
	var entry := Command.new()
	entry.id = id
	entry.label = label
	entry.menu = menu
	entry.action = action
	_list.append(entry)
	return entry


## Every command, in order.
func all() -> Array[Command]:
	return _list


## The command with `id`, or null.
func find(id: String) -> Command:
	for entry in _list:
		if entry.id == id:
			return entry
	return null


## The commands listed in `menu`, in order.
func in_menu(menu: String) -> Array[Command]:
	return _list.filter(func(entry: Command) -> bool: return entry.menu == menu)


## The menus, in the order their first command was added.
func menus() -> PackedStringArray:
	var names := PackedStringArray()
	for entry in _list:
		if entry.menu != "" and not names.has(entry.menu):
			names.append(entry.menu)
	return names


## The commands the palette lists: runnable (not submenus) and not hidden from it.
func for_palette() -> Array[Command]:
	return _list.filter(func(entry: Command) -> bool: return entry.in_palette and not entry.is_submenu())


## The enabled command whose key is `event`, or null.
func matching(event: InputEventKey) -> Command:
	for entry in _list:
		if entry.matches(event) and entry.is_enabled():
			return entry
	return null


## Runs command `id` if it exists and is enabled. Returns true if it ran.
func run(id: String) -> bool:
	var entry := find(id)
	if entry == null or not entry.is_enabled() or not entry.action.is_valid():
		return false
	entry.action.call()
	return true
