## Draws an exported track's `.kn5` from fixed camera views, in its own World3D, so the
## picture can be compared with the base commit's. Materials are flat and unlit (colour per surface,
## from the extension) which keeps pictures stable across GPUs. Needs a rendering driver:
## run it under xvfb in CI, not with `--headless`.
extends RefCounted

const Config := preload("res://visual/visual_config.gd")


## An unlit material in `colour`, with no culling so winding never hides a surface.
static func flat_material(colour: Color) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = colour
	material.cull_mode = BaseMaterial3D.CULL_DISABLED
	return material


## One mesh node from a `Kn5Scene.mesh()` dictionary.
static func mesh_instance(data: Dictionary) -> MeshInstance3D:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = data["positions"]
	arrays[Mesh.ARRAY_NORMAL] = data["normals"]
	arrays[Mesh.ARRAY_INDEX] = data["indices"]
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var instance := MeshInstance3D.new()
	instance.name = data["name"]
	instance.mesh = mesh
	instance.material_override = flat_material(data["colour"])
	return instance


## A root node holding every mesh of the loaded scene.
static func build_scene(scene: RefCounted) -> Node3D:
	var root := Node3D.new()
	for i in scene.mesh_count():
		root.add_child(mesh_instance(scene.mesh(i)))
	return root


## The box around every mesh under `root` (meshes must already be children).
static func bounds(root: Node3D) -> AABB:
	var box := AABB()
	var first := true
	for child in root.get_children():
		if child is MeshInstance3D:
			var mesh_box: AABB = child.get_aabb()
			box = mesh_box if first else box.merge(mesh_box)
			first = false
	return box


## A camera for `view` (a name in `Config.VIEWS`) that frames `box`, to be added to a tree.
static func make_camera(view: String, box: AABB) -> Camera3D:
	var settings: Dictionary = Config.VIEWS[view]
	var camera := Camera3D.new()
	var centre := box.get_center()
	var reach := box.size.length() * Config.VIEW_MARGIN
	if settings["orthographic"]:
		# Straight down, north (-Z) up the picture; the size is the picture height in metres.
		camera.projection = Camera3D.PROJECTION_ORTHOGONAL
		var aspect := float(Config.RENDER_SIZE.x) / Config.RENDER_SIZE.y
		camera.size = maxf(box.size.z, box.size.x / aspect) * Config.VIEW_MARGIN
		camera.position = centre + Vector3(0.0, reach, 0.0)
		camera.rotation_degrees = Vector3(-90.0, 0.0, 0.0)
	else:
		camera.projection = Camera3D.PROJECTION_PERSPECTIVE
		camera.fov = settings["fov"]
		camera.far = reach * 4.0
		camera.position = centre + settings["direction"].normalized() * reach
		camera.look_at_from_position(camera.position, centre, Vector3.UP)
	return camera


## A viewport that draws only our scene, at the render size, redrawn once on request.
static func make_viewport(size: Vector2i) -> SubViewport:
	var viewport := SubViewport.new()
	viewport.size = size
	viewport.own_world_3d = true
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	viewport.msaa_3d = Viewport.MSAA_DISABLED
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Config.BACKGROUND
	var world_env := WorldEnvironment.new()
	world_env.environment = env
	viewport.add_child(world_env)
	return viewport


## Renders each view of `scene` (a `Kn5Scene`) and returns `{view name: Image}`.
## `tree` is the running scene tree; the temporary viewport hangs off its root.
static func render_views(tree: SceneTree, scene: RefCounted) -> Dictionary:
	var viewport := make_viewport(Config.RENDER_SIZE)
	var world := build_scene(scene)
	viewport.add_child(world)
	var host := tree.root
	host.add_child(viewport)
	var box := bounds(world)
	var pictures := {}
	for view in Config.VIEWS:
		var camera := make_camera(view, box)
		viewport.add_child(camera)
		camera.make_current()
		for i in Config.SETTLE_FRAMES:
			await tree.process_frame
		pictures[view] = viewport.get_texture().get_image()
		# Free the camera now so nothing builds up between views.
		viewport.remove_child(camera)
		camera.free()
	# Free the viewport and every mesh with it.
	host.remove_child(viewport)
	viewport.free()
	return pictures
