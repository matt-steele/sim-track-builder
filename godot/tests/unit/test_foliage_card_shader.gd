## Unit tests for addons/stbg_runtime/adapter/foliage_card.gdshader: the cut-out alpha must not
## be boosted with distance, which drew stray far texels as specks in the sky above tree lines.
extends "res://tests/unit_test.gd"

const SHADER_PATH := "res://addons/stbg_runtime/adapter/foliage_card.gdshader"


func _code() -> String:
	var shader := load(SHADER_PATH) as Shader
	return shader.code if shader != null else ""


func test_the_shader_loads() -> void:
	check(_code() != "", "foliage card shader loads")


func test_alpha_is_not_boosted_by_the_mip_level() -> void:
	var code := _code()
	check(code.find("ALPHA = alpha") >= 0, "alpha is set")
	check(code.find("0.25 * lod") < 0, "no mip-level alpha gain")
	check(code.find("log2(") < 0, "no mip level estimate left in the fragment")
