## Mouse and trackpad navigation for the 3D preview, matching the top-down map:
## two-finger scroll or a drag pans, pinch or the wheel zooms, and Shift+scroll,
## Option/Alt+drag or a right (two-finger click) drag turns and tilts. Only the
## orbit camera changes here; clicks on the handle and the ground stay with the view.
extends RefCounted

## Zoom per wheel notch or per unit of Ctrl/Cmd+scroll.
const ZOOM_STEP := 1.15
## Pixels of drag per unit of trackpad scroll, as on the map.
const PAN_GESTURE_PX := 8.0
## A left press that moves further than this is a drag, not a click, pixels.
const DRAG_THRESHOLD_PX := 4.0

## Finds the ground point under a screen pixel (`Callable(pixel) -> Vector3 or null`), set by the
## view, so the wheel and pinch zoom toward the cursor (T-159). Unset, they zoom about the target.
var ground_at := Callable()
## The camera being steered.
var orbit: RefCounted
## Which buttons are held: right turns (Shift+right pans), middle pans.
var _right := false
var _middle := false
var _shift_right := false
## The left press that may become a pan drag: where it began, and whether it has moved enough.
var _left_held := false
var _press_at := Vector2.ZERO
var _left_dragged := false


func _init(camera: RefCounted) -> void:
	orbit = camera


## Wheel zooms; right and middle presses start turns and pans. Returns true if used.
func button(event: InputEventMouseButton) -> bool:
	var notches := event.factor if event.factor > 0.0 else 1.0
	match event.button_index:
		MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN:
			if event.pressed:
				var sign := -1.0 if event.button_index == MOUSE_BUTTON_WHEEL_UP else 1.0
				_zoom(pow(ZOOM_STEP, sign * notches), event.position)
		MOUSE_BUTTON_RIGHT:
			_right = event.pressed and not event.shift_pressed
			_shift_right = event.pressed and event.shift_pressed
		MOUSE_BUTTON_MIDDLE:
			_middle = event.pressed
		_:
			return false
	return true


## Starts (or, with `pressed` false, ends) a left press on empty ground at `pixel`.
func left(pressed: bool, pixel: Vector2) -> void:
	_left_held = pressed
	_press_at = pixel
	_left_dragged = false


## Whether the current or last left press moved far enough to be a drag (so its release is no click).
func left_dragged() -> bool:
	return _left_dragged


## Turns, tilts or pans for a mouse move. Returns true if the camera moved.
func motion(event: InputEventMouseMotion) -> bool:
	if _left_held and not _left_dragged:
		_left_dragged = event.position.distance_to(_press_at) > DRAG_THRESHOLD_PX
	var left_drag := _left_held and _left_dragged
	if _right or (left_drag and event.alt_pressed):
		orbit.orbit(event.relative)
	elif _middle or _shift_right or left_drag:
		orbit.pan(event.relative)
	else:
		return false
	return true


## Two-finger scroll pans, Shift+scroll turns and tilts, Ctrl/Cmd+scroll zooms; pinch zooms.
## Returns true if the event was a trackpad gesture.
func gesture(event: InputEvent) -> bool:
	if event is InputEventMagnifyGesture:
		if event.factor > 0.0:
			_zoom(1.0 / event.factor, event.position)
		return true
	if not event is InputEventPanGesture:
		return false
	var delta: Vector2 = event.delta * PAN_GESTURE_PX
	if event.shift_pressed:
		orbit.orbit(delta)
	elif event.ctrl_pressed or event.meta_pressed:
		_zoom(pow(ZOOM_STEP, event.delta.y), event.position)
	else:
		orbit.pan(-delta)
	return true


## Zooms by `factor` toward the ground under `pixel` when the view can tell where that is,
## else about the target.
func _zoom(factor: float, pixel: Vector2) -> void:
	var point: Variant = ground_at.call(pixel) if ground_at.is_valid() else null
	if point == null:
		orbit.zoom(factor)
	else:
		orbit.zoom_toward(factor, point)
