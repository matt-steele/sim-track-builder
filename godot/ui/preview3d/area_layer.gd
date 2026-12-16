## The drivable areas in the 3D preview (ground model G 5/5): the solved ground under
## every area, one mesh per surface chunk drawn with its surface's track shader
## material (T-057), and, while area editing is on, a knob on a short stalk above
## each boundary point, which drags that point's height. Knobs keep the same size on screen. This node only draws and
## hit-tests; TrackSession (Rust) owns the areas and what a drag does.
extends Node3D

const MeshBuilder := preload("res://ui/preview3d/mesh_builder.gd")
const TrackMaterials := preload("res://ui/preview3d/track_materials.gd")

## Size on screen, as a fraction of the camera distance to the knob.
const SCREEN_FRACTION := 0.03
## Shape at scale 1, metres: stalk length and radius, knob radius.
const STALK_LENGTH := 1.6
const STALK_RADIUS := 0.05
const KNOB_RADIUS := 0.4
## A click counts within this many drawn radii of a knob.
const GRAB_FACTOR := 1.5
## How far along the mouse ray knobs are looked for, metres.
const MAX_RAY_M := 20000.0
## The ground stamp before any ground is drawn; the session's stamps start at 0.
const NO_STAMP := -1
## Colours of a knob at rest and while selected.
const KNOB_COLOUR := Color(0.87, 0.9, 0.93)
const KNOB_SELECTED := Color(0.3, 0.55, 1.0)

## The knobs as TrackSession.runoff_knobs() gives them; empty while editing is off.
var knobs: Array = []
## The selected point's handle id, or empty.
var selected := ""
## One MeshInstance3D per ground mesh, and one Node3D per knob (in the order of `knobs`).
var _meshes: Array[MeshInstance3D] = []
var _knob_nodes: Array[Node3D] = []
## The session whose ground is drawn and its ground stamp then, to skip redrawing the same ground.
var _drawn_session: TrackSession
var _drawn_stamp := NO_STAMP
## Where surface materials come from; the 3D preview passes its shared one.
var track_materials: RefCounted = TrackMaterials.new()
var _knob_material := MeshBuilder.material(KNOB_COLOUR, true)
var _selected_material := MeshBuilder.material(KNOB_SELECTED, true)


## The material for surface `surface` (a save name), made once by the track materials.
func material_for(surface: String) -> Material:
	return track_materials.for_part(surface)


## Redraws the areas' ground from `session`, reusing mesh instances where it can. When
## the session says the ground is the one already drawn (its stamp is unchanged), nothing
## is rebuilt or sent to the GPU again (T-162).
func show_ground(session: TrackSession) -> void:
	var stamp: int = session.runoff_ground_stamp()
	if session == _drawn_session and stamp == _drawn_stamp:
		return
	_drawn_session = session
	_drawn_stamp = stamp
	var list: Array = session.runoff_meshes()
	while _meshes.size() > list.size():
		_meshes.pop_back().queue_free()
	while _meshes.size() < list.size():
		var instance := MeshInstance3D.new()
		add_child(instance)
		_meshes.append(instance)
	for i in list.size():
		_meshes[i].mesh = MeshBuilder.array_mesh(list[i]["mesh"])
		_meshes[i].material_override = material_for(list[i]["surface"])


## Draws `list` (TrackSession.runoff_knobs()) sized for a camera at `camera_position`.
func show_knobs(list: Array, camera_position: Vector3) -> void:
	knobs = list
	for node in _knob_nodes:
		node.queue_free()
	_knob_nodes.clear()
	for knob: Dictionary in knobs:
		var node := _knob(_selected_material if knob["id"] == selected else _knob_material)
		node.position = knob["at"]
		add_child(node)
		_knob_nodes.append(node)
	rescale(camera_position)


## Re-sizes every knob for a camera at `camera_position` (after the camera moves).
func rescale(camera_position: Vector3) -> void:
	for i in _knob_nodes.size():
		_knob_nodes[i].scale = Vector3.ONE * size_for(knobs[i]["at"], camera_position)


## The scale of a knob at `at` for a camera at `camera_position`.
static func size_for(at: Vector3, camera_position: Vector3) -> float:
	return camera_position.distance_to(at) * SCREEN_FRACTION


## A knob on a stalk rising from its node's origin (the boundary point).
func _knob(knob_material: Material) -> Node3D:
	var node := Node3D.new()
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
		part.material_override = knob_material
		part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		node.add_child(part)
	return node


## The id of the knob the mouse ray from `origin` along `direction` passes over
## nearest the camera, or empty for none.
func knob_at(origin: Vector3, direction: Vector3) -> String:
	var best := ""
	var best_distance := INF
	var far := origin + direction.normalized() * MAX_RAY_M
	for knob: Dictionary in knobs:
		var size := size_for(knob["at"], origin)
		var top: Vector3 = knob["at"] + Vector3.UP * STALK_LENGTH * size
		var hits := Geometry3D.segment_intersects_sphere(origin, far, top, KNOB_RADIUS * size * GRAB_FACTOR)
		if hits.is_empty():
			continue
		var distance := origin.distance_to(hits[0])
		if distance < best_distance:
			best_distance = distance
			best = knob["id"]
	return best
