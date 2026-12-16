## The 3D preview's orbit camera: it circles a target point at a distance, and
## turns, tilts, zooms and pans around it. Only maths here; the preview view
## applies `transform()` to its Camera3D.
extends RefCounted

## Tilt limits above the horizon, radians: never quite flat, never past straight down.
const MIN_PITCH := 0.05
const MAX_PITCH := PI / 2.0 - 0.01
## Absolute distance limits from the target, metres.
const MIN_DISTANCE := 20.0
const MAX_DISTANCE := 20000.0
## Once a box is framed, the limits follow its size: as close as this fraction of the
## framed distance (never ground level) and as far as this multiple of it.
const MIN_FRAME_FRACTION := 0.04
const MAX_FRAME_MULTIPLE := 6.0
## Turn and tilt per pixel of mouse drag, radians.
const ORBIT_PER_PX := 0.008
## Fraction of the distance the target moves per pixel of pan.
const PAN_PER_PX := 0.0015
## Distance kept round a framed box, as a multiple of its radius.
const FRAME_FACTOR := 1.6
## A ray flatter than this (its Y component) is taken as parallel to the ground.
const PLANE_EPSILON := 1e-4
## Starting view: from the south-east, tilted 35° down.
const START_YAW := PI / 4.0
const START_PITCH := deg_to_rad(35.0)

## The point the camera looks at and circles, world metres.
var target := Vector3.ZERO
## Turn round the target, radians; 0 looks north from the south.
var yaw := START_YAW
## Tilt above the horizon, radians.
var pitch := START_PITCH
## Distance from the target, metres.
var distance := 500.0
## The distance limits now in force, metres (widened or narrowed by `frame`).
var min_distance := MIN_DISTANCE
var max_distance := MAX_DISTANCE


## The camera's world position.
func eye() -> Vector3:
	var flat := cos(pitch)
	return target + Vector3(flat * sin(yaw), sin(pitch), flat * cos(yaw)) * distance


## The camera's transform: at `eye()`, looking at the target with Y up.
func transform() -> Transform3D:
	var from := eye()
	return Transform3D(Basis.looking_at(target - from, Vector3.UP), from)


## Turns and tilts by a mouse drag of `delta_px` pixels.
func orbit(delta_px: Vector2) -> void:
	yaw = wrapf(yaw - delta_px.x * ORBIT_PER_PX, -PI, PI)
	pitch = clampf(pitch + delta_px.y * ORBIT_PER_PX, MIN_PITCH, MAX_PITCH)


## Moves closer (factor below 1) or farther (above 1), within the limits.
func zoom(factor: float) -> void:
	distance = clampf(distance * factor, min_distance, max_distance)


## Moves closer or farther as `zoom` does, keeping the world `point` (what the cursor is over)
## where it is on screen: the target and eye both scale about it by the distance applied (T-159).
func zoom_toward(factor: float, point: Vector3) -> void:
	var before := distance
	zoom(factor)
	var applied := distance / before
	target = point + (target - point) * applied


## Where a ray from `origin` along `direction` meets the horizontal plane through the target,
## or null when it points level or away from it. This is the ground the cursor is over for zooming.
func plane_hit(origin: Vector3, direction: Vector3) -> Variant:
	if absf(direction.y) < PLANE_EPSILON:
		return null
	var along := (target.y - origin.y) / direction.y
	if along <= 0.0:
		return null
	return origin + direction * along


## Slides the target across the ground by a mouse drag of `delta_px` pixels,
## so the ground follows the mouse whatever the turn.
func pan(delta_px: Vector2) -> void:
	var right := Vector3(cos(yaw), 0.0, -sin(yaw))
	var forward := Vector3(-sin(yaw), 0.0, -cos(yaw))
	var step := distance * PAN_PER_PX
	target += (-right * delta_px.x + forward * delta_px.y) * step


## Centres on a box, backs off far enough to see all of it, and sets the zoom limits
## from its size so the wheel can neither dive to ground level nor lose the track.
func frame(box: AABB) -> void:
	target = box.get_center()
	distance = clampf(box.size.length() * 0.5 * FRAME_FACTOR, MIN_DISTANCE, MAX_DISTANCE)
	min_distance = clampf(distance * MIN_FRAME_FRACTION, MIN_DISTANCE, distance)
	max_distance = clampf(distance * MAX_FRAME_MULTIPLE, distance, MAX_DISTANCE)
