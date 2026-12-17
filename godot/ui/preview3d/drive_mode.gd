## The driver's-eye camera mode of the 3D preview (T-045): the camera's state, its control
## bar, and the keys and mouse that steer it. The preview view hands it input while it is
## `active`, calls `tick` every frame and puts the camera where `camera_transform` says.
##
## Keys: Space plays or pauses, Up or Right moves forward, Down or Left back, [ and ] change
## the speed, C looks straight ahead, Home goes back to the start, Esc exits. A left or right
## drag turns the head and the wheel changes the speed. There is no vehicle simulation.
extends RefCounted

const DriveCamera := preload("res://ui/preview3d/drive_camera.gd")
const DriveBar := preload("res://ui/preview3d/drive_bar.gd")

## The mode was left, by the wheel button, Esc or the track losing its line.
signal exited

## Speed change per wheel notch or [ ] key press, as steps of the speed box.
const SPEED_NOTCH_STEPS := 1.0
## A key press with Shift held moves this many times as far.
const SHIFT_STEP_MULTIPLE := 5.0

## The camera's state and the control bar.
var camera: RefCounted = DriveCamera.new()
var bar := DriveBar.new()
## Whether the driver's view is showing.
var active := false
## Height of the eyes above the road, metres; the core's default until set.
var eye_height_m := TrackSession.drive_eye_height()
var _session: TrackSession
## Whether a drag that turns the head is in progress.
var _looking := false


func _init() -> void:
	bar.visible = false
	bar.play_toggled.connect(toggle_play)
	bar.scrubbed.connect(scrub_to)
	bar.speed_changed.connect(set_speed)


## Starts driving the racing line of `session`. Returns false (and stays off) when the track
## has no racing line to follow.
func start(session: TrackSession) -> bool:
	_session = session
	if not _line_ready():
		return false
	active = true
	camera.recentre()
	bar.visible = true
	bar.show_state(camera)
	return true


## Leaves the driver's view.
func stop() -> void:
	if not active:
		return
	active = false
	camera.playing = false
	_looking = false
	bar.visible = false
	exited.emit()


## Follows a changed track: the line's length and wrapping may have changed. Leaves the mode
## when the line is gone.
func refresh(session: TrackSession) -> void:
	_session = session
	if active and not _line_ready():
		stop()
	elif active:
		bar.show_state(camera)


## The camera transform for the eyes' place now, inside `world`'s transform; null off the line.
func camera_transform(world: Transform3D) -> Variant:
	var pose: Dictionary = _session.drive_pose(camera.s, eye_height_m)
	if not pose["ok"]:
		return null
	return camera.transform_for(pose, world)


## Plays or pauses.
func toggle_play() -> void:
	camera.toggle()
	bar.show_state(camera)


## Moves the eyes to `fraction` of the line.
func scrub_to(fraction: float) -> void:
	camera.set_fraction(fraction)
	bar.show_state(camera)


## Sets the speed, km/h.
func set_speed(kmh: float) -> void:
	camera.set_speed(kmh)
	bar.show_state(camera)


## Moves on by `seconds` while playing. Returns true when the eyes moved.
func tick(seconds: float) -> bool:
	if not active or not camera.playing:
		return false
	camera.advance(seconds)
	bar.show_state(camera)
	return true


## Routes one input event; returns true if the mode used it. The view's own handling
## (placing the handle, dragging knobs, orbiting) is skipped while the mode is active.
func handle_input(event: InputEvent) -> bool:
	if not active:
		return false
	if event is InputEventKey and event.pressed:
		return _key(event)
	if event is InputEventMouseButton:
		return _button(event)
	if event is InputEventMouseMotion and _looking:
		camera.look(event.relative)
		return true
	return event is InputEventMouseMotion or event is InputEventPanGesture or event is InputEventMagnifyGesture


## A key press: returns true if it is one of the mode's.
func _key(event: InputEventKey) -> bool:
	var reach := DriveCamera.KEY_STEP_M * (SHIFT_STEP_MULTIPLE if event.shift_pressed else 1.0)
	match event.keycode:
		KEY_SPACE:
			if not event.echo:
				toggle_play()
		KEY_UP, KEY_RIGHT:
			camera.step(reach)
		KEY_DOWN, KEY_LEFT:
			camera.step(-reach)
		KEY_BRACKETRIGHT:
			set_speed(camera.speed_kmh + DriveCamera.SPEED_STEP_KMH)
		KEY_BRACKETLEFT:
			set_speed(camera.speed_kmh - DriveCamera.SPEED_STEP_KMH)
		KEY_C:
			camera.recentre()
		KEY_HOME:
			camera.set_fraction(0.0)
		KEY_ESCAPE:
			stop()
		_:
			return false
	bar.show_state(camera)
	return true


## A mouse button: a left or right press starts turning the head, the wheel changes speed.
func _button(event: InputEventMouseButton) -> bool:
	match event.button_index:
		MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT:
			_looking = event.pressed
		MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN:
			if event.pressed:
				var sign := 1.0 if event.button_index == MOUSE_BUTTON_WHEEL_UP else -1.0
				set_speed(camera.speed_kmh + sign * SPEED_NOTCH_STEPS * DriveCamera.SPEED_STEP_KMH)
		_:
			return false
	return true


## Whether the session has a line to drive; sets the camera's line length and wrapping.
func _line_ready() -> bool:
	var length: float = _session.drive_length()
	if length <= 0.0:
		return false
	camera.set_line(length, _session.loop_state()["closed"])
	return true
