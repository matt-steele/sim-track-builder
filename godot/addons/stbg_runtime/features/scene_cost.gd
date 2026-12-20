## Counts what a loaded track scene costs the renderer (STBG-21): drawn triangles, draw calls and
## distinct materials, for `RuntimeBudget` to check. Features layer.
##
## It is an upper bound read from the scene tree, so it works headless: every visible mesh
## surface is one draw call, every multimesh set is one draw call whatever its instance count,
## and every level of detail counts as drawn (only one shows at a time, so the real frame cost
## is lower). The viewer's `FrameMonitor` reports the renderer's own numbers.
extends RefCounted

const RenderAdapter := preload("res://addons/stbg_runtime/adapter/render_adapter.gd")
const RuntimeBudget := preload("res://addons/stbg_runtime/loader/runtime_budget.gd")


## `{"triangles": int, "draw_calls": int, "materials": int}` for the visible meshes under `root`.
static func measure(root: Node) -> Dictionary:
	var triangles := 0
	var draw_calls := 0
	var materials := {}
	# Meshes shared between nodes are counted by their instance id once per use, but read once.
	var per_mesh := {}
	for node in root.find_children("*", "GeometryInstance3D", true, false):
		var visual := node as GeometryInstance3D
		if not visual.visible:
			continue
		if visual is MeshInstance3D:
			var one := _single(visual as MeshInstance3D, per_mesh)
			triangles += one["triangles"]
			draw_calls += one["draw_calls"]
			_note_materials(one["materials"], materials)
		elif visual is MultiMeshInstance3D:
			var many := _multi(visual as MultiMeshInstance3D, per_mesh)
			triangles += many["triangles"]
			draw_calls += many["draw_calls"]
			_note_materials(many["materials"], materials)
	return {RuntimeBudget.KEY_TRIANGLES: triangles, RuntimeBudget.KEY_DRAW_CALLS: draw_calls, RuntimeBudget.KEY_MATERIALS: materials.size()}


## The cost of one mesh node: its triangles, one draw call per surface, and the materials it uses.
static func _single(node: MeshInstance3D, per_mesh: Dictionary) -> Dictionary:
	var used: Array[Material] = []
	if node.mesh == null:
		return {"triangles": 0, "draw_calls": 0, "materials": used}
	for surface in node.mesh.get_surface_count():
		var material := node.get_active_material(surface)
		if material != null:
			used.append(material)
	return {"triangles": _mesh_triangles(node.mesh, per_mesh), "draw_calls": node.mesh.get_surface_count(), "materials": used}


## The cost of one multimesh node: every instance's triangles, one draw call per surface.
static func _multi(node: MultiMeshInstance3D, per_mesh: Dictionary) -> Dictionary:
	var used: Array[Material] = []
	var multimesh := node.multimesh
	if multimesh == null or multimesh.mesh == null:
		return {"triangles": 0, "draw_calls": 0, "materials": used}
	for surface in multimesh.mesh.get_surface_count():
		var material := multimesh.mesh.surface_get_material(surface)
		if material != null:
			used.append(material)
	# A visible count of -1 means every instance.
	var drawn := multimesh.instance_count if multimesh.visible_instance_count < 0 else multimesh.visible_instance_count
	return {"triangles": _mesh_triangles(multimesh.mesh, per_mesh) * drawn, "draw_calls": multimesh.mesh.get_surface_count(), "materials": used}


## Triangles in `mesh`, read once per mesh.
static func _mesh_triangles(mesh: Mesh, per_mesh: Dictionary) -> int:
	var id := mesh.get_instance_id()
	if not per_mesh.has(id):
		per_mesh[id] = RenderAdapter.mesh_triangles(mesh)
	return per_mesh[id]


## Adds each of `used` to the set `seen`, keyed by instance id.
static func _note_materials(used: Array, seen: Dictionary) -> void:
	for material: Material in used:
		seen[material.get_instance_id()] = true
