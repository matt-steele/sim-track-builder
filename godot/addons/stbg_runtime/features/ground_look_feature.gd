## Applies the manifest's optional `lighting.ground` block to the ground shader: environment-wide
## tint, horizon colour and strata strength, so a preset makes sand yellower or redder with data
## and no code change. Features layer.
extends RefCounted

const TerrainMaterial := preload("res://addons/stbg_runtime/adapter/terrain_material.gd")
const AtmosphereLook := preload("res://addons/stbg_runtime/features/atmosphere_look.gd")


## The ground shader's horizon fade is on by default: far ground ends in the sky's horizon colour
## (the post block's `sky_horizon_color`, else the fog colour) at this strength, so the far edge of the
## terrain meets the sky with no hard band. Any `lighting.ground` key overrides these defaults.
const HORIZON_STRENGTH_DEFAULT := 0.92
const KEY_HORIZON_COLOUR := "horizon_colour"
const KEY_HORIZON_STRENGTH := "horizon_strength"


## The block with the horizon defaults filled in for keys it leaves out.
static func with_horizon_defaults(manifest: Dictionary) -> Dictionary:
	var lighting: Dictionary = manifest.get("lighting", {})
	var ground: Dictionary = lighting.get("ground", {}).duplicate()
	# Prefer the sky's own horizon colour so the ground and the sky end in the same tone.
	var colour: Variant = lighting.get("post", {}).get("sky_horizon_color", lighting.get("fog", {}).get("color", null))
	if colour != null and not ground.has(KEY_HORIZON_COLOUR):
		ground[KEY_HORIZON_COLOUR] = colour
	if not ground.has(KEY_HORIZON_STRENGTH):
		ground[KEY_HORIZON_STRENGTH] = HORIZON_STRENGTH_DEFAULT
	# Under the scattering sky the fog's aerial perspective hazes far ground with the sky's own
	# colour, so the shader's painted horizon fade would haze it twice.
	if AtmosphereLook.wanted(lighting.get("post", {})):
		ground[KEY_HORIZON_STRENGTH] = 0.0
	return ground


## Sets every key of the block that names a ground-shader uniform on each ground material in
## `materials` (id to material); other materials and unknown keys are left alone. Returns the
## number of materials changed.
static func add(manifest: Dictionary, materials: Dictionary) -> int:
	var ground := with_horizon_defaults(manifest)
	var changed := 0
	for id: Variant in materials:
		var material: Variant = materials[id]
		# Only materials drawn with the ground shader take the overrides.
		if not (material is ShaderMaterial and material.shader != null and material.shader.resource_path == TerrainMaterial.SHADER_PATH):
			continue
		for key: String in ground:
			# `shader_classes` selects materials, it is not a shader uniform.
			if key == "shader_classes":
				continue
			material.set_shader_parameter(key, TerrainMaterial.shader_value(ground[key]))
		changed += 1
	return changed
