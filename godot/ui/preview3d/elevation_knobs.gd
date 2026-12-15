## The elevation points drawn in the 3D preview (T-018): a knob on a short stalk
## above each road edge, which drags that edge's height, and a flat arrow on the
## road pointing along it, which slides the point. Every point is kept the same
## size on screen. This node only draws and hit-tests; TrackSession (Rust) owns
## the points and what a drag does.
extends Node3D

const MeshBuilder := preload("res://ui/preview3d/mesh_builder.gd")

## Part names, as TrackSession.grab_elevation takes them.
const PART_LEFT := "left"
const PART_RIGHT := "right"
const PART_SLIDE := "slide"
## Size on screen, as a fraction of the camera distance to the point.
const SCREEN_FRACTION := 0.03
## Shape at scale 1, metres: stalk length and radius, knob radius, arrow size,
## and how far the arrow floats above the road so it is never hidden in it.
const STALK_LENGTH := 1.6
const STALK_RADIUS := 0.05
const KNOB_RADIUS := 0.4
const ARROW_SIZE := 1.0
const ARROW_THICKNESS := 0.08
const ARROW_LIFT := 0.15
## A click counts within this many drawn radii of a knob or the arrow.
const GRAB_FACTOR := 1.5
## How far along the mouse ray parts are looked for, metres.
const MAX_RAY_M := 20000.0
## Colours of a point at rest and while selected.
const COLOUR := Color(0.95, 0.55, 0.2)
const COLOUR_SELECTED := Color(1.0, 0.85, 0.3)

## The points as TrackSession.elevation_points() gives them.
var points: Array = []
## The selected point's id, or empty.
var selected := ""
## One Node3D per point, in the order of `points`.
var _groups: Array[Node3D] = []
var _material := MeshBuilder.material(COLOUR, true)
var _material_selected := MeshBuilder.material(COLOUR_SELECTED, true)


## Draws `list` (TrackSession.elevation_points()) sized for a camera at `camera_position`.
func show_points(list: Array, camera_position: Vector3) -> void:
	points = list
	for group in _groups:
		group.queue_free()
	_groups.clear()
	for point: Dictionary in points:
		var group := _point_group(point)
		add_child(group)
		_groups.append(group)
	rescale(camera_position)


## Re-sizes every point for a camera at `camera_position` (after the camera moves).
func rescale(camera_position: Vector3) -> void:
	for i in _groups.size():
		var point: Dictionary = points[i]
		var size := size_for(point, camera_position)
		var group := _groups[i]
		group.get_child(0).position = point["left"]
		group.get_child(1).position = point["right"]
		group.get_child(2).position = point["centre"] + Vector3.UP * ARROW_LIFT * size
		for part in group.get_children():
			part.scale = Vector3.ONE * size


## The scale of `point` for a camera at `camera_position`.
static func size_for(point: Dictionary, camera_position: Vector3) -> float:
	var centre: Vector3 = point["centre"]
	return camera_position.distance_to(centre) * SCREEN_FRACTION


## The left knob, the right knob and the arrow of one point, as children 0, 1 and 2.
func _point_group(point: Dictionary) -> Node3D:
	var material := _material_selected if point["id"] == selected else _material
	var group := Node3D.new()
	group.add_child(_knob(material))
	group.add_child(_knob(material))
	var arrow := MeshInstance3D.new()
	var prism := PrismMesh.new()
	prism.size = Vector3(ARROW_SIZE, ARROW_SIZE, ARROW_THICKNESS)
	arrow.mesh = prism
	arrow.material_override = material
	# Lay the prism flat with its point along the road: X across, Y ahead, Z up.
	var heading: Vector3 = point["heading"]
	arrow.basis = Basis(heading.cross(Vector3.UP), heading, Vector3.UP)
	group.add_child(arrow)
	return group


## A knob on a stalk, rising from its node's origin (the road edge).
func _knob(material: Material) -> Node3D:
	var knob := Node3D.new()
	var stalk := MeshInstance3D.new()
	var cylinder := CylinderMesh.new()
	cylinder.top_radius = STALK_RADIUS
	cylinder.bottom_radius = STALK_RADIUS
	cylinder.height = STALK_LENGTH
	stalk.mesh = cylinder
	stalk.position.y = STALK_LENGTH / 2.0
	var ball := MeshInstance3D.new()
	var sphere := SphereMesh.new()
	sphere.radius = KNOB_RADIUS
	sphere.height = KNOB_RADIUS * 2.0
	ball.mesh = sphere
	ball.position.y = STALK_LENGTH
	for part: MeshInstance3D in [stalk, ball]:
		part.material_override = material
		part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		knob.add_child(part)
	return knob


## Where `part` of `point` is grabbed, world metres, for a camera at `camera_position`.
static func part_position(point: Dictionary, part: String, camera_position: Vector3) -> Vector3:
	var size := size_for(point, camera_position)
	match part:
		PART_LEFT:
			return point["left"] + Vector3.UP * STALK_LENGTH * size
		PART_RIGHT:
			return point["right"] + Vector3.UP * STALK_LENGTH * size
	return point["centre"] + Vector3.UP * ARROW_LIFT * size


## The radius a click must come within to grab `part`, for a point of scale `size`.
static func grab_radius(part: String, size: float) -> float:
	var drawn := ARROW_SIZE / 2.0 if part == PART_SLIDE else KNOB_RADIUS
	return drawn * size * GRAB_FACTOR


## The nearest part the mouse ray from `origin` along `direction` passes over, as
## `{id, part}`, or an empty dictionary for none.
func part_at(origin: Vector3, direction: Vector3) -> Dictionary:
	var best := {}
	var best_distance := INF
	var far := origin + direction.normalized() * MAX_RAY_M
	for point: Dictionary in points:
		var size := size_for(point, origin)
		for part in [PART_LEFT, PART_RIGHT, PART_SLIDE]:
			var at := part_position(point, part, origin)
			var hits := Geometry3D.segment_intersects_sphere(origin, far, at, grab_radius(part, size))
			if hits.is_empty():
				continue
			var distance := origin.distance_to(hits[0])
			if distance < best_distance:
				best_distance = distance
				best = {"id": point["id"], "part": part}
	return best
