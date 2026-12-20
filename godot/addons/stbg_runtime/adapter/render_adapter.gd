## Engine calls the budget check makes (STBG-21): how many triangles a mesh holds and what the
## renderer drew last frame. Kept apart from `engine_adapter.gd` so a Godot upgrade that changes
## a rendering-info call changes only this file. Adapter layer: depends on no other layer.
extends RefCounted


## Triangles in `mesh`, counting only its triangle surfaces (lines and points draw none).
static func mesh_triangles(mesh: Mesh) -> int:
	if mesh == null:
		return 0
	# Built-in shapes (box, plane) have no per-surface lengths; read their faces instead.
	if not mesh is ArrayMesh:
		return mesh.get_faces().size() / 3
	var array_mesh := mesh as ArrayMesh
	var triangles := 0
	for surface in array_mesh.get_surface_count():
		if array_mesh.surface_get_primitive_type(surface) != Mesh.PRIMITIVE_TRIANGLES:
			continue
		# Indexed surfaces draw their indices; the rest draw their vertices.
		var indices: int = array_mesh.surface_get_array_index_len(surface)
		var count: int = indices if indices > 0 else array_mesh.surface_get_array_len(surface)
		triangles += count / 3
	return triangles


## What the renderer drew last frame in `viewport`: `{"draw_calls": int, "triangles": int}`.
## Zero under the headless renderer, which draws nothing.
static func frame_render_info(viewport: Viewport) -> Dictionary:
	var rid := viewport.get_viewport_rid()
	var visible := RenderingServer.VIEWPORT_RENDER_INFO_TYPE_VISIBLE
	return {
		"draw_calls": RenderingServer.viewport_get_render_info(rid, visible, RenderingServer.VIEWPORT_RENDER_INFO_DRAW_CALLS_IN_FRAME),
		"triangles": RenderingServer.viewport_get_render_info(rid, visible, RenderingServer.VIEWPORT_RENDER_INFO_PRIMITIVES_IN_FRAME),
	}
