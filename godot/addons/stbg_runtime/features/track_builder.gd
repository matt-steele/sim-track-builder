## Builds the scene for a loaded manifest: one `Node3D` per chunk, positioned from the f64
## world position relative to the world origin, holding its meshes, collision and instances
## (STBG-FR-15). Features layer.
extends RefCounted

const LightingFeature := preload("res://addons/stbg_runtime/features/lighting_feature.gd")
const InstanceFeature := preload("res://addons/stbg_runtime/features/instance_feature.gd")
const MaterialLibrary := preload("res://addons/stbg_runtime/features/material_library.gd")
const FoliageLookFeature := preload("res://addons/stbg_runtime/features/foliage_look_feature.gd")
const GroundLookFeature := preload("res://addons/stbg_runtime/features/ground_look_feature.gd")
const WaterFeature := preload("res://addons/stbg_runtime/features/water_feature.gd")
const GrassFeature := preload("res://addons/stbg_runtime/features/grass_feature.gd")
const TerrainFeature := preload("res://addons/stbg_runtime/features/terrain_feature.gd")
const RoadUv2 := preload("res://addons/stbg_runtime/features/road_uv2.gd")
const MeshFeature := preload("res://addons/stbg_runtime/features/mesh_feature.gd")


## Builds the track in `folder` described by `manifest`, with chunk positions taken
## relative to `world_origin`. Returns `{"root": Node3D, "errors": Array[String], "stats": Dictionary}`;
## the caller owns (and must free) the root.
static func build(manifest: Dictionary, folder: String, world_origin: RefCounted) -> Dictionary:
	var errors: Array[String] = []
	var root := Node3D.new()
	root.name = manifest["track"]["id"]
	var chunks := _make_chunks(manifest, root, world_origin)
	# Materials first, since meshes refer to them by id.
	var materials := MaterialLibrary.build(manifest, folder, errors)
	var counts := MeshFeature.add_all(manifest, folder, chunks, materials, errors, RoadUv2.prepare(manifest, world_origin))
	var ground := TerrainFeature.add(manifest, folder, root, world_origin, errors)
	# Instances after the terrain, so a Terrain3D instancer can take them.
	var terrain: Node3D = ground["node"] if ground["mode"] == TerrainFeature.MODE_TERRAIN3D else null
	var drawn := InstanceFeature.add_all(manifest, folder, chunks, errors, terrain, materials)
	var grass := GrassFeature.add(manifest, folder, root, world_origin, errors)
	LightingFeature.add(manifest, folder, root, errors)
	WaterFeature.add(manifest, root, materials)
	GroundLookFeature.add(manifest, materials)
	FoliageLookFeature.add(manifest, materials)
	var stats := {"chunks": chunks.size(), "meshes": counts["meshes"], "bodies": counts["bodies"], "instances": drawn, "terrain": ground["samples"], "holes": ground["holes"], "grass": grass["instances"], "grass_tiers": grass["tiers"].size()}
	return {"root": root, "errors": errors, "stats": stats}


## Adds a node per chunk under `root`; returns chunk id to node.
static func _make_chunks(manifest: Dictionary, root: Node3D, world_origin: RefCounted) -> Dictionary:
	var chunks := {}
	for chunk: Dictionary in manifest["chunks"]:
		var node := Node3D.new()
		node.name = chunk["id"]
		# The f64 subtraction happens in the world origin, before narrowing to float32.
		node.position = world_origin.to_local(chunk["origin"])
		root.add_child(node)
		chunks[chunk["id"]] = node
	return chunks
