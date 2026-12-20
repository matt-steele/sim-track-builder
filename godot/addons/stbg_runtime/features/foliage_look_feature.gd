## Applies the manifest's optional `lighting.foliage` block to the leaf-card shader: environment-wide
## uniforms such as `albedo_tint`, so a preset lifts or recolours every tree with data and no code
## change. Features layer.
extends RefCounted

## The path of the foliage card shader, which marks a material as a leaf card.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/foliage_card.gdshader"
const KEY_LIGHTING := "lighting"
const KEY_FOLIAGE := "foliage"
## Key of the per-material overrides inside the block (material id to settings).
const KEY_MATERIALS := "materials"


## Converts a JSON value to a shader value: a 3 or 4 number array becomes a colour.
static func shader_value(value: Variant) -> Variant:
	# Arrays of 3 or 4 numbers are colours; anything else passes through.
	if value is Array and (value.size() == 3 or value.size() == 4):
		return Color(value[0], value[1], value[2], value[3] if value.size() == 4 else 1.0)
	return value


## Sets every key of the block on each leaf-card material in `materials` (id to material); other
## materials and unknown keys are left alone. `materials` in the block gives per-id overrides. Returns the number of materials changed.
static func add(manifest: Dictionary, materials: Dictionary) -> int:
	var block: Dictionary = manifest.get(KEY_LIGHTING, {}).get(KEY_FOLIAGE, {})
	var changed := 0
	for id: Variant in materials:
		var material: Variant = materials[id]
		# Only materials drawn with the foliage shader take the overrides.
		if not (material is ShaderMaterial and material.shader != null and material.shader.resource_path == SHADER_PATH):
			continue
		# Step 1: the environment-wide values, step 2: this material's own, which win.
		for key: String in block:
			if key != KEY_MATERIALS:
				material.set_shader_parameter(key, shader_value(block[key]))
		var own: Dictionary = block.get(KEY_MATERIALS, {}).get(id, {})
		for key: String in own:
			material.set_shader_parameter(key, shader_value(own[key]))
		changed += 1
	return changed
