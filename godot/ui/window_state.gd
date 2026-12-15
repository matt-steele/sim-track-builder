## Saves and restores the editor window's size, position and maximised state.
## A saved position that is no longer on any screen (a monitor was unplugged) is
## ignored, so the window can never open out of reach.
extends RefCounted

## Window modes remembered as a flag.
const KEY_MAXIMIZED := "maximized"
const KEY_SIZE := "size"
const KEY_POSITION := "position"


## The window's state as plain values, for saving.
static func capture(window: Window) -> Dictionary:
	return {
		KEY_MAXIMIZED: window.mode == Window.MODE_MAXIMIZED,
		KEY_SIZE: window.size,
		KEY_POSITION: window.position,
	}


## Applies a state saved by `capture`. Returns false (changing nothing) if `data` is not valid.
static func apply(window: Window, data: Variant) -> bool:
	if not (data is Dictionary and data.get(KEY_SIZE) is Vector2i and data.get(KEY_POSITION) is Vector2i):
		return false
	var size: Vector2i = data[KEY_SIZE].max(window.min_size)
	window.size = size
	if is_on_screen(data[KEY_POSITION], size):
		window.position = data[KEY_POSITION]
	if data.get(KEY_MAXIMIZED, false):
		window.mode = Window.MODE_MAXIMIZED
	return true


## Whether a window at `position` with `size` overlaps any screen's usable area.
static func is_on_screen(position: Vector2i, size: Vector2i) -> bool:
	var window_rect := Rect2i(position, size)
	for screen in DisplayServer.get_screen_count():
		if DisplayServer.screen_get_usable_rect(screen).intersects(window_rect):
			return true
	return false
