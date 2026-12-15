## Unit tests for visual/track_renderer.gd.
extends "res://tests/unit_test.gd"

const TrackRenderer := preload("res://visual/track_renderer.gd")
const Config := preload("res://visual/visual_config.gd")


## Stands in for the extension's Kn5Scene: one triangle.
class FakeScene:
	extends RefCounted

	func mesh_count() -> int:
		return 1

	func mesh(_at: int) -> Dictionary:
		return {
			"name": "01ROAD1",
			"positions": PackedVector3Array([Vector3(0, 0, 0), Vector3(10, 0, 0), Vector3(0, 0, 20)]),
			"normals": PackedVector3Array([Vector3.UP, Vector3.UP, Vector3.UP]),
			"indices": PackedInt32Array([0, 1, 2]),
			"colour": Color.RED,
		}


func test_flat_material_is_unlit_and_coloured() -> void:
	var material := TrackRenderer.flat_material(Color.GREEN)
	check(material.shading_mode == BaseMaterial3D.SHADING_MODE_UNSHADED, "unlit")
	check(material.albedo_color == Color.GREEN, "colour")
	check(material.cull_mode == BaseMaterial3D.CULL_DISABLED, "no culling")


func test_mesh_instance_builds_a_surface_from_the_arrays() -> void:
	var instance := TrackRenderer.mesh_instance(FakeScene.new().mesh(0))
	check(instance.name == "01ROAD1", "named after the node")
	check(instance.mesh.get_surface_count() == 1, "one surface")
	check(instance.mesh.surface_get_array_len(0) == 3, "three vertices")
	instance.free()


func test_build_scene_and_bounds_cover_the_meshes() -> void:
	var root := TrackRenderer.build_scene(FakeScene.new())
	check(root.get_child_count() == 1, "one mesh node")
	var box := TrackRenderer.bounds(root)
	check_near(box.size.x, 10.0, "width")
	check_near(box.size.z, 20.0, "depth")
	root.free()


func test_bounds_of_an_empty_scene_is_empty() -> void:
	var root := Node3D.new()
	check(TrackRenderer.bounds(root).size == Vector3.ZERO, "nothing to bound")
	root.free()


func test_top_camera_looks_down_and_frames_the_box() -> void:
	var box := AABB(Vector3(-50, 0, -100), Vector3(100, 0, 200))
	var camera := TrackRenderer.make_camera("top", box)
	check(camera.projection == Camera3D.PROJECTION_ORTHOGONAL, "orthographic")
	check(camera.size >= 200.0, "the long side fits")
	check_near(camera.rotation_degrees.x, -90.0, "looks straight down")
	camera.free()


func test_iso_camera_is_perspective_and_above_the_track() -> void:
	var box := AABB(Vector3(-50, 0, -100), Vector3(100, 0, 200))
	var camera := TrackRenderer.make_camera("iso", box)
	check(camera.projection == Camera3D.PROJECTION_PERSPECTIVE, "perspective")
	check(camera.position.y > box.get_center().y, "above the track")
	camera.free()


func test_make_viewport_has_its_own_world_and_size() -> void:
	var viewport := TrackRenderer.make_viewport(Vector2i(64, 48))
	check(viewport.own_world_3d and viewport.size == Vector2i(64, 48), "isolated viewport")
	check(viewport.get_child_count() == 1, "holds the background environment")
	viewport.free()


func test_render_views_returns_every_view_and_leaves_no_nodes() -> void:
	var before := tree.root.get_child_count()
	var pictures: Dictionary = await TrackRenderer.render_views(tree, FakeScene.new())
	check(pictures.size() == Config.VIEWS.size(), "one picture per view")
	check(tree.root.get_child_count() == before, "viewport freed")
