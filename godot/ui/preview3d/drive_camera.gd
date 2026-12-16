## The driver's-eye camera's state and maths (T-045): how far along the racing line the
## eyes are, whether they are moving, how fast, and where the user has turned their head.
## No vehicle is simulated; the pose of the eyes for a distance comes from the Rust core
## (`TrackSession.drive_pose`), and this turns it into a camera transform. Only maths
## here; `drive_mode.gd` owns the bar and the keys and the preview view applies `transform_for`.
extends RefCounted

## Kilometres per hour in metres per second.
const KMH_TO_MS := 1.0 / 3.6
## Speed limits, step and default, km/h.
const MIN_SPEED_KMH := 10.0
const MAX_SPEED_KMH := 400.0
const SPEED_STEP_KMH := 10.0
const DEFAULT_SPEED_KMH := 120.0
## Distance one forward or back key press moves the eyes, metres.
const KEY_STEP_M := 10.0
## Most the head turns either side of straight ahead, and up or down, radians.
const MAX_LOOK_YAW := deg_to_rad(150.0)
const MAX_LOOK_PITCH := deg_to_rad(70.0)
## Head turn per pixel of mouse drag, radians.
const LOOK_PER_PX := 0.004
## Field of view of the driver's view, degrees.
const FIELD_OF_VIEW_DEG := 80.0

## Distance along the racing line, metres.
var s := 0.0
## The racing line's length, metres; zero until a track is set.
var length := 0.0
## Whether a circuit's line wraps past its end (otherwise the eyes stop there).
var looping := true
## Whether the eyes are moving.
var playing := false
## Speed along the line, km/h.
var speed_kmh := DEFAULT_SPEED_KMH
## Head turn away from the line's direction: left (positive) and up (positive), radians.
var look_yaw := 0.0
var look_pitch := 0.0


## Sets the line's length and whether it wraps, keeping the eyes where they are (held in range).
func set_line(line_length: float, wraps: bool) -> void:
	length = maxf(line_length, 0.0)
	looping = wraps
	_hold()


## The eyes' place as a fraction of the line, 0 to 1.
func fraction() -> float:
	return s / length if length > 0.0 else 0.0


## Puts the eyes at `fraction` of the line.
func set_fraction(value: float) -> void:
	s = clampf(value, 0.0, 1.0) * length


## Moves the eyes by `metres` (negative goes back).
func step(metres: float) -> void:
	s += metres
	_hold()


## Plays or pauses; playing from the end of an open line starts again from the start.
func toggle() -> void:
	playing = not playing
	if playing and not looping and s >= length:
		s = 0.0


## Moves the eyes on by `seconds` at the set speed while playing. An open line stops at its end.
func advance(seconds: float) -> void:
	if not playing or length <= 0.0:
		return
	s += speed_kmh * KMH_TO_MS * seconds
	_hold()
	if not looping and s >= length:
		playing = false


## Sets the speed, held within the limits.
func set_speed(kmh: float) -> void:
	speed_kmh = clampf(kmh, MIN_SPEED_KMH, MAX_SPEED_KMH)


## Turns the head by a mouse drag of `delta_px` pixels (dragging right looks right).
func look(delta_px: Vector2) -> void:
	look_yaw = clampf(look_yaw - delta_px.x * LOOK_PER_PX, -MAX_LOOK_YAW, MAX_LOOK_YAW)
	look_pitch = clampf(look_pitch - delta_px.y * LOOK_PER_PX, -MAX_LOOK_PITCH, MAX_LOOK_PITCH)


## Looks straight ahead again.
func recentre() -> void:
	look_yaw = 0.0
	look_pitch = 0.0


## The camera transform for a `pose` from the core (`eye`, `forward`, `up` in track space),
## drawn inside `world`'s transform (the height exaggeration), with the head turn applied.
func transform_for(pose: Dictionary, world: Transform3D) -> Transform3D:
	# Step 1: the pose in the stretched world; up uses the inverse transpose so it stays square.
	var eye: Vector3 = world * pose["eye"]
	var forward: Vector3 = (world.basis * pose["forward"]).normalized()
	var up: Vector3 = (world.basis.inverse().transposed() * pose["up"]).normalized()
	# Step 2: look along the line with the road's up, then turn the head about its own axes.
	var basis := Basis.looking_at(forward, up)
	basis = basis * Basis(Vector3.UP, look_yaw) * Basis(Vector3.RIGHT, look_pitch)
	return Transform3D(basis, eye)


## Keeps the eyes on the line: a circuit wraps, an open line holds its ends.
func _hold() -> void:
	if length <= 0.0:
		s = 0.0
	elif looping:
		s = fposmod(s, length)
	else:
		s = clampf(s, 0.0, length)
