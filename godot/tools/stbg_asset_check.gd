## Loads a package file the way the runtime will, so the headless tool fails a package
## Godot cannot read (STBG-22). Meshes go through GLTFDocument, images through Image.
class_name StbgAssetCheck
extends RefCounted

## Extension of the meshes the check loads with GLTFDocument.
const MESH_EXTENSION := "glb"
## Extensions of the images the check loads with Image.
const IMAGE_EXTENSIONS: PackedStringArray = ["png", "exr"]


## Returns "" when the engine loads the file at `path`, else why it did not.
static func check(path: String) -> String:
	var extension := path.get_extension().to_lower()
	if extension == MESH_EXTENSION:
		return check_mesh(path)
	if extension in IMAGE_EXTENSIONS:
		return check_image(path)
	# Other files are data the engine does not load as such.
	return ""


## Parses a glTF binary and builds its scene, then frees it; returns the reason on failure.
static func check_mesh(path: String) -> String:
	var document := GLTFDocument.new()
	var state := GLTFState.new()
	var error := document.append_from_file(path, state)
	if error != OK:
		return "glTF parse failed: %s" % error_string(error)
	var scene := document.generate_scene(state)
	if scene == null:
		return "glTF scene could not be built"
	# Free the scene at once: a track holds hundreds of meshes and none is kept.
	scene.free()
	return ""


## Decodes an image file and checks it has pixels; returns the reason on failure.
static func check_image(path: String) -> String:
	var image := Image.load_from_file(path)
	if image == null or image.is_empty():
		return "image could not be decoded"
	return ""
