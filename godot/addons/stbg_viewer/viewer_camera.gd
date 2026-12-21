## Free-fly camera for the .stbg viewer (STBG-23): mouse look while the right button is held,
## WASD to move, Q and E for down and up, Shift for fast and Ctrl for slow, wheel for speed.
extends Camera3D

## Mouse look: radians of turn per pixel of mouse travel.
const LOOK_SENSITIVITY := 0.003
## Pitch stays below straight up or down so the view never flips.
const PITCH_LIMIT := deg_to_rad(89.0)
## Metres per second to start with, and the range the wheel moves it within.
const START_SPEED := 40.0
const MIN_SPEED := 1.0
const MAX_SPEED := 2000.0
## Each wheel notch multiplies the speed by this (or divides by it).
const SPEED_STEP := 1.25
## Held-key speed multipliers.
const FAST_FACTOR := 4.0
const SLOW_FACTOR := 0.25
## Clip planes: a whole circuit is kilometres across, kerbs are centimetres thick.
const NEAR_PLANE := 0.1
const FAR_PLANE := 20000.0
## When framing a package the camera backs off this many times the package's size.
const FRAME_DISTANCE_FACTOR := 0.8
## Height of the framing view above the package's centre, as a fraction of its size.
const FRAME_HEIGHT_FACTOR := 0.5

## Driver eye height above the road, in metres, for the start view.
const DRIVER_EYE_HEIGHT_M := 1.2

## Warm-up turn on opening a package: the camera turns once round in this many steps, holding each
## for the given frames, so every direction's instances, shadows and shaders are built before
## anyone measures or looks (the start spot hitched on the first look round).
const WARM_UP_STEPS := 8
const WARM_UP_FRAMES_PER_STEP := 3
## Overview part of the warm-up: views from this many points round the package, each held for
## WARM_UP_FRAMES_PER_STEP frames, so every instance, shadow caster and material is drawn once
## before the drive starts (first draws of distant trees hitched mid-lap).
const OVERVIEW_STEPS := 8
## Current fly speed in metres per second.
var speed := START_SPEED
## Heading and tilt in radians, kept apart so look never accumulates roll.
var yaw := 0.0
var pitch := 0.0
## True while the look button is held (mouse is captured).
var looking := false
## False while a ride (the driver's-eye camera) places the camera, so keys and mouse leave it alone.
var free_look := true


func _init() -> void:
	# Wide clip range, set once here so every viewer camera has it.
	near = NEAR_PLANE
	far = FAR_PLANE


## `value` limited to what the pitch may be.
static func clamp_pitch(value: float) -> float:
	return clampf(value, -PITCH_LIMIT, PITCH_LIMIT)


## `current` speed after `notches` of wheel (positive is faster), kept in range.
static func scaled_speed(current: float, notches: int) -> float:
	return clampf(current * pow(SPEED_STEP, notches), MIN_SPEED, MAX_SPEED)


## The speed multiplier for the held modifier keys (fast wins over slow).
static func speed_factor(fast: bool, slow: bool) -> float:
	if fast:
		return FAST_FACTOR
	return SLOW_FACTOR if slow else 1.0


## World-space move vector for `input` (x right, y up, z back as keys give them) seen from
## `basis`. Up and down stay world-vertical; the rest follows where the camera looks.
static func move_vector(basis: Basis, input: Vector3) -> Vector3:
	# Horizontal and forward parts follow the camera; vertical is the world's up.
	var along := basis.x * input.x + basis.z * input.z
	return along + Vector3.UP * input.y


## Turns the view by a mouse movement `relative` (pixels).
func look(relative: Vector2) -> void:
	# Right turns the view right (negative yaw); down tilts it down.
	yaw -= relative.x * LOOK_SENSITIVITY
	pitch = clamp_pitch(pitch - relative.y * LOOK_SENSITIVITY)
	basis = Basis.from_euler(Vector3(pitch, yaw, 0.0))


## Moves by `input` for `delta` seconds at the current speed and held modifiers.
func fly(delta: float, input: Vector3, fast: bool, slow: bool) -> void:
	position += move_vector(basis, input) * speed * speed_factor(fast, slow) * delta


## Places the camera to see all of `bounds` from the south-east, looking at its centre.
func frame(bounds: AABB) -> void:
	# Size is the longest side; an empty box leaves the camera where it is.
	var size := bounds.size.length()
	if size <= 0.0:
		return
	var centre := bounds.get_center()
	var offset := Vector3(1.0, FRAME_HEIGHT_FACTOR, 1.0).normalized() * size * FRAME_DISTANCE_FACTOR
	position = centre + offset
	# Aim at the centre and read the angles back so mouse look carries on from here.
	look_at(centre, Vector3.UP)
	yaw = rotation.y
	pitch = clamp_pitch(rotation.x)
	basis = Basis.from_euler(Vector3(pitch, yaw, 0.0))


## Puts the camera at driver height over `road_point`, looking along `forward` (both world
## space). A zero `forward` leaves the heading unchanged.
func place_at_driver(road_point: Vector3, forward: Vector3) -> void:
	position = road_point + Vector3.UP * DRIVER_EYE_HEIGHT_M
	# Look horizontally along the line; mouse look carries on from this heading.
	var flat := Vector3(forward.x, 0.0, forward.z)
	if flat.length_squared() > 0.0:
		yaw = atan2(-flat.x, -flat.z)
	pitch = 0.0
	basis = Basis.from_euler(Vector3(pitch, yaw, 0.0))


## Puts the camera at `eye` looking at `target` (world space), keeping mouse look in step.
func aim(eye: Vector3, target: Vector3) -> void:
	position = eye
	# A target on top of the eye has no direction: keep the current heading.
	if eye.is_equal_approx(target):
		return
	look_at(target, Vector3.UP)
	yaw = rotation.y
	pitch = clamp_pitch(rotation.x)
	basis = Basis.from_euler(Vector3(pitch, yaw, 0.0))


## The headings (radians) of a warm-up turn: `steps` evenly spaced round from `start_yaw`.
static func warm_up_headings(start_yaw: float, steps: int) -> PackedFloat32Array:
	var headings := PackedFloat32Array()
	for i in steps:
		headings.append(start_yaw + TAU * float(i) / float(steps))
	return headings


## The camera positions of the overview warm-up: `steps` points round `bounds` from the
## framing direction's height and distance. Empty for an empty box.
static func overview_points(bounds: AABB, steps: int) -> PackedVector3Array:
	var points := PackedVector3Array()
	var size := bounds.size.length()
	if size <= 0.0:
		return points
	for i in steps:
		var angle := TAU * float(i) / float(steps)
		var offset := Vector3(cos(angle), FRAME_HEIGHT_FACTOR, sin(angle)).normalized() * size * FRAME_DISTANCE_FACTOR
		points.append(bounds.get_center() + offset)
	return points


## Looks at `bounds` from round about, then turns once round on the spot, holding each view for
## a few frames, then restores the view. Call it with `await` once a package is placed. Does
## nothing outside the scene tree.
func warm_up(bounds: AABB = AABB()) -> void:
	if not is_inside_tree():
		return
	var start_yaw := yaw
	var start_basis := basis
	var start_position := position
	# Overview first: every part of the package in view once.
	for point in overview_points(bounds, OVERVIEW_STEPS):
		position = point
		look_at(bounds.get_center(), Vector3.UP)
		for _frame in WARM_UP_FRAMES_PER_STEP:
			await get_tree().process_frame
	position = start_position
	# One heading per step; the frames in between let the renderer build what that view needs.
	for heading in warm_up_headings(start_yaw, WARM_UP_STEPS):
		basis = Basis.from_euler(Vector3(pitch, heading, 0.0))
		for _frame in WARM_UP_FRAMES_PER_STEP:
			await get_tree().process_frame
	yaw = start_yaw
	basis = start_basis


## Held keys as a move vector: x right, y up, z back.
static func read_keys() -> Vector3:
	return Vector3(
		Input.get_axis(&"viewer_left", &"viewer_right"),
		Input.get_axis(&"viewer_down", &"viewer_up"),
		Input.get_axis(&"viewer_forward", &"viewer_back"))


func _process(delta: float) -> void:
	# Fly only while the look button is held, so typing in a dialog never moves the camera.
	if looking and free_look:
		fly(delta, read_keys(), Input.is_action_pressed(&"viewer_fast"), Input.is_action_pressed(&"viewer_slow"))


func _unhandled_input(event: InputEvent) -> void:
	# Right button toggles mouse capture; motion turns the view; wheel changes speed.
	if not free_look:
		return
	if event is InputEventMouseButton:
		var button := event as InputEventMouseButton
		if button.button_index == MOUSE_BUTTON_RIGHT:
			looking = button.pressed
			Input.mouse_mode = Input.MOUSE_MODE_CAPTURED if looking else Input.MOUSE_MODE_VISIBLE
		elif button.pressed and button.button_index == MOUSE_BUTTON_WHEEL_UP:
			speed = scaled_speed(speed, 1)
		elif button.pressed and button.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			speed = scaled_speed(speed, -1)
	elif event is InputEventMouseMotion and looking:
		look((event as InputEventMouseMotion).relative)
