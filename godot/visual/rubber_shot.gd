## A frame of a road with rubber on it (STBG-27): a curved road strip is given track-space UV2
## by the runtime add-on's own code, the extension's feedback session lays rubber along two
## wheel paths, and the road is drawn with the road shader. A second frame of the same road
## with no driving lets the visual check prove the rubber shows. Needs a rendering driver.
extends RefCounted

const Config := preload("res://visual/visual_config.gd")
const Feedback := preload("res://addons/stbg_runtime/features/feedback_feature.gd")
const RoadUv2 := preload("res://addons/stbg_runtime/features/road_uv2.gd")
const ImageDiff := preload("res://visual/image_diff.gd")
const Detail := preload("res://addons/stbg_runtime/adapter/detail.gdshader")

## The road: an arc of this radius and length, this wide, sampled every SAMPLE_M, metres.
const ARC_RADIUS_M := 150.0
const LENGTH_M := 120.0
const WIDTH_M := 8.0
const SAMPLE_M := 2.0
## The road grid the layers use: one cell per metre along and across, from the left edge.
const CELL_M := 1.0
## Rubber goes down along two wheel paths this far either side of the racing line, metres, over
## this stretch of the lap, as many times as it takes to show.
const WHEEL_OFFSET_M := 1.6
const RUBBER_FROM_M := 15.0
const RUBBER_TO_M := 105.0
const RUBBER_PASSES := 8
const SLIP_M := 3.0
const SURFACE_CLASS := "asphalt"
## The picture names: the road before and after driving.
const CLEAN_NAME := "road_clean"
const RUBBER_NAME := "road_rubber"
## Least share of the picture that must change for the rubber to count as showing.
const MIN_CHANGED_FRACTION := 0.01
## The camera: height above the road's middle, and how far back along -Z it stands, metres.
const CAMERA_HEIGHT_M := 22.0
const CAMERA_BACK_M := 22.0
const CAMERA_LOOK_AT := Vector3(3.0, 0.0, -40.0)
## Sun direction (degrees pitch, yaw) and the ambient light that fills the shade.
const SUN_ROTATION_DEG := Vector3(-60.0, 30.0, 0.0)
const AMBIENT_ENERGY := 0.8


## The racing line manifest data for the arc: a lap `LENGTH_M` long starting at the origin and
## heading -Z, curving right, as a manifest dictionary (`track`, `racing_line`, `road_surface`).
static func manifest() -> Dictionary:
	var samples := []
	for i in range(int(LENGTH_M / SAMPLE_M)):
		var distance := i * SAMPLE_M
		var angle := distance / ARC_RADIUS_M
		# The arc turns right: x grows as the heading swings from -Z towards +X.
		var position := [ARC_RADIUS_M * (1.0 - cos(angle)), 0.0, -ARC_RADIUS_M * sin(angle)]
		var forward := [sin(angle), 0.0, -cos(angle)]
		samples.append({"distance_m": distance, "position": position, "forward": forward, "up": [0.0, 1.0, 0.0]})
	return {
		"track": {"closed": false, "length_m": LENGTH_M},
		"racing_line": {"spacing_m": SAMPLE_M, "samples": samples},
		"road_surface": grid(),
	}


## The road grid (manifest `road_surface` keys) the layers use.
static func grid() -> Dictionary:
	return {"columns": int(LENGTH_M / CELL_M) + 1, "rows": int(WIDTH_M / CELL_M), "along_spacing_m": CELL_M, "across_min_m": -WIDTH_M / 2.0, "across_spacing_m": CELL_M}


## A mesh instance of the road strip, one quad per sample pair, left edge to right edge, wound
## clockwise from above as Godot's front faces are.
static func road_mesh(prepared_manifest: Dictionary) -> MeshInstance3D:
	var positions := PackedVector3Array()
	var indices := PackedInt32Array()
	var samples: Array = prepared_manifest["racing_line"]["samples"]
	for i in range(samples.size()):
		var at := Vector3(samples[i]["position"][0], samples[i]["position"][1], samples[i]["position"][2])
		var forward := Vector3(samples[i]["forward"][0], 0.0, samples[i]["forward"][2])
		var right := forward.cross(Vector3.UP)
		positions.append(at - right * WIDTH_M / 2.0)
		positions.append(at + right * WIDTH_M / 2.0)
		if i > 0:
			var base := 2 * (i - 1)
			indices.append_array(PackedInt32Array([base, base + 2, base + 1, base + 1, base + 2, base + 3]))
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = positions
	arrays[Mesh.ARRAY_INDEX] = indices
	arrays[Mesh.ARRAY_NORMAL] = _up_normals(positions.size())
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	return instance


## `count` normals pointing straight up.
static func _up_normals(count: int) -> PackedVector3Array:
	var normals := PackedVector3Array()
	normals.resize(count)
	normals.fill(Vector3.UP)
	return normals


## Lays rubber down the wheel paths of `session` (an `StbgFeedback` for `grid()`).
static func drive(session: Object) -> void:
	for pass_number in range(RUBBER_PASSES):
		var s := RUBBER_FROM_M
		while s <= RUBBER_TO_M:
			for side in [-1.0, 1.0]:
				session.contact(s, side * WHEEL_OFFSET_M, SLIP_M, SURFACE_CLASS)
			s += CELL_M


## A scene of the road drawn with `session`'s layers: `{"root": Node3D, "feature": Feedback}`.
## The caller frees the root.
static func build(session: Object) -> Dictionary:
	var data := manifest()
	var road := road_mesh(data)
	# Step 1: the loader's own UV2 code puts the road in track space.
	RoadUv2.apply([road] as Array[MeshInstance3D], RoadUv2.prepare(data, _origin()), Vector3.ZERO)
	# Step 2: the road shader reads the session's rubber and wear at that UV2.
	var material := ShaderMaterial.new()
	material.shader = Detail
	road.material_override = material
	var feature := Feedback.new(session)
	feature.bind_road(material)
	var root := Node3D.new()
	root.add_child(road)
	root.add_child(_sun())
	root.add_child(_camera())
	root.add_child(_environment())
	return {"root": root, "feature": feature}


## The world origin the scene stands at (the world's own).
static func _origin() -> RefCounted:
	return preload("res://addons/stbg_runtime/loader/world_origin.gd").at([0.0, 0.0, 0.0])


## The sun.
static func _sun() -> DirectionalLight3D:
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = SUN_ROTATION_DEG
	return sun


## The camera looking down the road from above and behind its start.
static func _camera() -> Camera3D:
	var camera := Camera3D.new()
	camera.current = true
	camera.position = Vector3(0.0, CAMERA_HEIGHT_M, CAMERA_BACK_M)
	camera.look_at_from_position(camera.position, CAMERA_LOOK_AT, Vector3.UP)
	return camera


## A plain background and even ambient light, so the picture does not depend on the sky.
static func _environment() -> WorldEnvironment:
	var environment := Environment.new()
	environment.background_mode = Environment.BG_COLOR
	environment.background_color = Config.BACKGROUND
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = Color.WHITE
	environment.ambient_light_energy = AMBIENT_ENERGY
	var node := WorldEnvironment.new()
	node.environment = environment
	return node


## A fresh `StbgFeedback` for the road, or null when the extension is not loaded.
static func new_session() -> Object:
	if not ClassDB.class_exists("StbgFeedback"):
		return null
	return ClassDB.class_call_static("StbgFeedback", "create", grid(), false, LENGTH_M, {})


## True when the rubber frame differs from the clean one by more than the visual check's own
## tolerance: the proof that rubber shows on the road.
static func shows_rubber(pictures: Dictionary) -> bool:
	var result := ImageDiff.compare(pictures[RUBBER_NAME], pictures[CLEAN_NAME], Config.CHANNEL_TOLERANCE, MIN_CHANGED_FRACTION)
	return not result["ok"]


## Draws the road clean and then after driving; returns `{CLEAN_NAME: Image, RUBBER_NAME: Image}`,
## or an empty dictionary when the extension is not loaded.
static func take(tree: SceneTree) -> Dictionary:
	var pictures := {}
	for name in [CLEAN_NAME, RUBBER_NAME]:
		var session := new_session()
		if session == null:
			return {}
		if name == RUBBER_NAME:
			drive(session)
		var scene := build(session)
		# The feature binds before the first frame; the rubber is in the texture it sent.
		tree.root.size = Config.RENDER_SIZE
		tree.root.add_child(scene["root"])
		for i in Config.SETTLE_FRAMES:
			await tree.process_frame
		pictures[name] = tree.root.get_texture().get_image()
		tree.root.remove_child(scene["root"])
		scene["root"].free()
	return pictures
