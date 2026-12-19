## Unit tests for tools/stbg_asset_check.gd, on small files written here.
extends "res://tests/unit_test.gd"

const AssetCheck := preload("res://tools/stbg_asset_check.gd")
const WORK := "user://stbg_asset_check_test"
## glTF chunk type codes ("JSON" and "BIN\0") and the file magic ("glTF").
const CHUNK_JSON := 0x4E4F534A
const CHUNK_BIN := 0x004E4942
const MAGIC := 0x46546C67
const GLB_VERSION := 2
## Bytes of one triangle's three float positions.
const TRIANGLE_BYTES := 36


## The path of a file in the scratch folder, which is made on first use.
func _path(name: String) -> String:
	DirAccess.make_dir_recursive_absolute(WORK)
	return ProjectSettings.globalize_path(WORK).path_join(name)


## A valid one-triangle glTF binary.
func _triangle_glb() -> PackedByteArray:
	var gltf := {
		"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}],
		"meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
		"buffers": [{"byteLength": TRIANGLE_BYTES}],
		"bufferViews": [{"buffer": 0, "byteLength": TRIANGLE_BYTES, "target": 34962}],
		"accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
			"min": [0, 0, 0], "max": [1, 0, 1]}],
	}
	var json := JSON.stringify(gltf).to_utf8_buffer()
	while json.size() % 4 != 0:
		json.append(0x20)
	var bin := PackedFloat32Array([0, 0, 0, 1, 0, 0, 0, 0, 1]).to_byte_array()
	var out := StreamPeerBuffer.new()
	for value in [MAGIC, GLB_VERSION, 12 + 8 + json.size() + 8 + bin.size(), json.size(), CHUNK_JSON]:
		out.put_u32(value)
	out.put_data(json)
	out.put_u32(bin.size())
	out.put_u32(CHUNK_BIN)
	out.put_data(bin)
	return out.data_array


## Writes `bytes` to a scratch file and returns its path.
func _write(name: String, bytes: PackedByteArray) -> String:
	var path := _path(name)
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_buffer(bytes)
	file.close()
	return path


func test_a_valid_mesh_loads() -> void:
	check(AssetCheck.check(_write("tri.glb", _triangle_glb())) == "", "triangle loads")


func test_a_truncated_mesh_is_refused_with_the_reason() -> void:
	var cut := _triangle_glb().slice(0, 40)
	check(AssetCheck.check(_write("cut.glb", cut)).begins_with("glTF parse failed"), "named")


func test_a_valid_image_loads_and_garbage_is_refused() -> void:
	var path := _path("ok.png")
	Image.create_empty(4, 4, false, Image.FORMAT_RGB8).save_png(path)
	check(AssetCheck.check(path) == "", "png loads")
	var junk := _write("junk.png", PackedByteArray([1, 2, 3, 4]))
	check(AssetCheck.check(junk) == "image could not be decoded", "junk refused")


func test_other_files_are_not_loaded() -> void:
	check(AssetCheck.check(_write("data.bin", PackedByteArray([1]))) == "", "bin skipped")
	check(AssetCheck.check_mesh(_path("none.glb")).begins_with("glTF parse failed"), "missing")
