## Applies the manifest's optional `lighting.ground` block to the ground shader: environment-wide
## tint, horizon colour and strata strength, so a preset makes sand yellower or redder with data
## and no code change. Features layer.
extends RefCounted

const TerrainMaterial := preload("res://addons/stbg_runtime/adapter/terrain_material.gd")


## Sets every key of the block that names a ground-shader uniform on each ground material in
## `materials` (id to material); other materials and unknown keys are left alone. Returns the
## number of materials changed.
static func add(manifest: Dictionary, materials: Dictionary) -> int:
	var ground: Dictionary = manifest.get("lighting", {}).get("ground", {})
	var changed := 0
	for id: Variant in materials:
		var material: Variant = materials[id]
		# Only materials drawn with the ground shader take the overrides.
		if not (material is ShaderMaterial and material.shader != null and material.shader.resource_path == TerrainMaterial.SHADER_PATH):
			continue
		for key: String in ground:
			material.set_shader_parameter(key, TerrainMaterial.shader_value(ground[key]))
		changed += 1 if not ground.is_empty() else 0
	return changed
