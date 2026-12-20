## Unit tests for ui/preview3d/field_overlay.gd.
extends "res://tests/unit_test.gd"

const FieldOverlay := preload("res://ui/preview3d/field_overlay.gd")
const Helpers := preload("res://tests/helpers.gd")


func test_it_starts_hidden() -> void:
	var overlay: MeshInstance3D = add(FieldOverlay.new())
	check(not overlay.visible and overlay.mesh == null, "starts empty")
	check(overlay.material_override.vertex_color_use_as_albedo, "colours come from the vertices")


func test_array_mesh_needs_triangles() -> void:
	check(FieldOverlay.array_mesh({}) == null, "no indices, no mesh")
	var data := {
		"positions": PackedVector3Array([Vector3(0, 0, 0), Vector3(1, 0, 0), Vector3(0, 0, 1)]),
		"colours": PackedColorArray([Color.RED, Color.GREEN, Color.BLUE]),
		"indices": PackedInt32Array([0, 2, 1]),
	}
	var m: ArrayMesh = FieldOverlay.array_mesh(data)
	check(m != null and m.get_surface_count() == 1, "one surface")


func test_every_kind_the_core_lists_draws_over_a_track() -> void:
	var overlay: MeshInstance3D = add(FieldOverlay.new())
	var session := Helpers.stadium()
	for kind in TrackSession.terrain_field_kinds():
		check(overlay.show_kind(session, kind) == "", "%s: %s" % [kind, overlay.error])
		check(overlay.visible and overlay.mesh != null, "%s is drawn" % kind)


func test_off_and_unknown_kinds_hide_it() -> void:
	var overlay: MeshInstance3D = add(FieldOverlay.new())
	var session := Helpers.stadium()
	overlay.show_kind(session, "wetness")
	check(overlay.show_kind(session, FieldOverlay.OFF) == "" and not overlay.visible, "off hides")
	check(overlay.show_kind(session, "rock") != "" and not overlay.visible, "unknown kind is an error")
	check(overlay.show_kind(null, "sun") == "" and not overlay.visible, "no session draws nothing")
