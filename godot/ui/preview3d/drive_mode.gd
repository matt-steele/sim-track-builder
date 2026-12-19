## The driver's-eye camera mode of the 3D preview (T-045, STBG-24): the camera's state, its
## control bar, the route it rides and the keys and mouse that steer it. The preview view
## hands it input while it is `active`, calls `tick` every frame and puts the camera where
## `camera_transform` says.
##
## Keys: Space plays or pauses, Up or Right moves forward, Down or Left back, [ and ] change
## the speed, C looks straight ahead, Home goes back to the start, P picks the next route
## (racing line, pit lane, pit stop run), B and Shift+B jump to the next and previous pit box,
## Esc exits. A left or right drag turns the head and the wheel changes the speed. There is
## no vehicle simulation.
extends RefCounted

const DriveCamera := preload("res://ui/preview3d/drive_camera.gd")
const DriveBar := preload("res://ui/preview3d/drive_bar.gd")

## The mode was left, by the wheel button, Esc or the track losing its line.
signal exited

## Speed change per wheel notch or [ ] key press, as steps of the speed box.
const SPEED_NOTCH_STEPS := 1.0
## The route the mode starts on, and its speed; the pit routes start slower.
const DEFAULT_PATH := "race"
const PIT_SPEED_KMH := 60.0
## A key press with Shift held moves this many times as far.
const SHIFT_STEP_MULTIPLE := 5.0

## The camera's state and the control bar.
var camera: RefCounted = DriveCamera.new()
var bar := DriveBar.new()
## Whether the driver's view is showing.
var active := false
## Height of the eyes above the road, metres; the core's default until set.
var eye_height_m := TrackSession.drive_eye_height()
## The route being ridden: its id (`race`, `pit` or `run`) and a snapshot of it.
var path_id := DEFAULT_PATH
var path := CameraPathView.new()
var _session: TrackSession
## The speed last used on each route, km/h, so switching routes keeps each one's own.
var _speeds := {}
## Whether a drag that turns the head is in progress.
var _looking := false


func _init() -> void:
	bar.visible = false
	bar.play_toggled.connect(toggle_play)
	bar.scrubbed.connect(scrub_to)
	bar.speed_changed.connect(set_speed)
	bar.path_selected.connect(set_path)
	bar.box_jumped.connect(jump_box)


## Starts driving the racing line of `session`. Returns false (and stays off) when the track
## has no racing line to follow.
func start(session: TrackSession) -> bool:
	_session = session
	# Always begin on the racing line, at the speed it was last driven.
	if path_id != DEFAULT_PATH:
		camera.s = 0.0
		camera.set_speed(_speeds.get(DEFAULT_PATH, camera.speed_kmh))
	path_id = DEFAULT_PATH
	if not _line_ready():
		return false
	active = true
	camera.recentre()
	bar.visible = true
	_show_path()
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


## Follows a changed track: the route's length and markers may have changed. A pit route that
## has gone falls back to the racing line; the mode ends when that is gone too.
func refresh(session: TrackSession) -> void:
	_session = session
	if not active:
		return
	if not _line_ready():
		stop()
		return
	_show_path()


## The camera transform for the eyes' place now, inside `world`'s transform; null off the line.
func camera_transform(world: Transform3D) -> Variant:
	var pose: Dictionary = path.pose(camera.s, eye_height_m)
	if not pose["ok"]:
		return null
	return camera.transform_for(pose, world)


## Rides the route `id` from its start, if the track has it; the speed is the one last used
## there (pit routes start at `PIT_SPEED_KMH`). Returns false (and stays on the current route)
## when the track has not.
func set_path(id: String) -> bool:
	if id == path_id:
		return true
	# Step 1: the new route must load before the old one is let go.
	var candidate := CameraPathView.new()
	if not candidate.load(_session, id):
		return false
	# Step 2: keep this route's speed, and take the new one's.
	_speeds[path_id] = camera.speed_kmh
	path = candidate
	path_id = id
	camera.set_line(path.length(), path.closed())
	camera.set_speed(_speeds.get(id, PIT_SPEED_KMH))
	camera.s = 0.0
	camera.recentre()
	_show_path()
	return true


## Rides the next route the track offers, wrapping round; returns the one now ridden.
func next_path() -> String:
	var kinds: Array = _session.camera_path_kinds()
	for i in kinds.size():
		if kinds[i]["id"] == path_id:
			set_path(kinds[(i + 1) % kinds.size()]["id"])
			break
	return path_id


## Jumps to the next pit box along the route (`forward`) or the one before; false with none there.
func jump_box(forward: bool) -> bool:
	var at: float = path.next_marker(camera.s, forward, DriveBar.BOX_KIND)
	if at < 0.0:
		return false
	camera.s = at
	camera.recentre()
	bar.show_state(camera)
	return true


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
		KEY_P:
			next_path()
		KEY_B:
			jump_box(not event.shift_pressed)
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


## Whether the session has the route `path_id` to ride; loads it and sets the camera's length,
## wrapping. Falls back to the racing line when a pit
## route has gone.
func _line_ready() -> bool:
	if not path.load(_session, path_id):
		if path_id == DEFAULT_PATH or not path.load(_session, DEFAULT_PATH):
			return false
		path_id = DEFAULT_PATH
	camera.set_line(path.length(), path.closed())
	return true


## Shows the loaded route on the bar: its menu, markers and the camera's place and speed.
func _show_path() -> void:
	bar.show_paths(_session.camera_path_kinds(), path_id)
	bar.show_markers(path.markers(), path.length())
	bar.show_state(camera)
