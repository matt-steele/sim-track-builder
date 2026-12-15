## Unit tests for ui/photo_image.gd.
extends "res://tests/unit_test.gd"

const PhotoImage := preload("res://ui/photo_image.gd")
const Helpers := preload("res://tests/helpers.gd")


## A `w` by `h` image filled with `colour`, with an alpha channel.
static func _image(w: int, h: int, colour: Color) -> Image:
	var image := Image.create_empty(w, h, false, Image.FORMAT_RGBA8)
	image.fill(colour)
	return image


func test_fitted_size_scales_down_only() -> void:
	check(PhotoImage.fitted_size(Vector2i(4096, 2048), 2048) == Vector2i(2048, 1024), "wide")
	check(PhotoImage.fitted_size(Vector2i(1000, 3000), 1500) == Vector2i(500, 1500), "tall")
	check(PhotoImage.fitted_size(Vector2i(300, 200), 2048) == Vector2i(300, 200), "scaled up")
	check(PhotoImage.fitted_size(Vector2i(0, 0), 2048) == Vector2i(1, 1), "empty")


func test_prepare_lays_on_white_and_fits() -> void:
	var clear := _image(400, 100, Color(0, 0, 0, 0))
	var prepared := PhotoImage.prepare(clear, 200)
	check(prepared.get_size() == Vector2i(200, 50), "size %s" % prepared.get_size())
	check(prepared.get_format() == Image.FORMAT_RGB8, "format")
	check(prepared.get_pixel(10, 10).is_equal_approx(Color.WHITE), "not on white")
	check(clear.get_size() == Vector2i(400, 100), "source changed")
	var red := PhotoImage.prepare(_image(10, 10, Color.RED), 2048)
	check(red.get_size() == Vector2i(10, 10) and red.get_pixel(5, 5).r > 0.9, "opaque colour lost")


func test_encode_and_texture_round_trip() -> void:
	var bytes := PhotoImage.encode(PhotoImage.prepare(_image(64, 32, Color.BLUE), 2048), 0.85)
	check(bytes.size() > 0, "no bytes")
	var texture := PhotoImage.texture_from(bytes, PhotoImage.JPEG_TYPE)
	check(texture != null and texture.get_size() == Vector2(64, 32), "jpeg texture")
	var png := _image(8, 4, Color.GREEN).save_png_to_buffer()
	check(PhotoImage.texture_from(png, "image/png") != null, "png texture")
	var webp := _image(8, 4, Color.GREEN).save_webp_to_buffer()
	check(PhotoImage.texture_from(webp, "image/webp") != null, "webp texture")
	check(PhotoImage.texture_from(PackedByteArray(), "image/png") == null, "empty")
	check(PhotoImage.texture_from(png, "image/gif") == null, "unknown type")
	check(PhotoImage.texture_from(PackedByteArray([1, 2, 3]), "image/png") == null, "garbage")


func test_load_file_reads_images_only() -> void:
	var folder := Helpers.temp_folder("photo-image")
	var path := folder.path_join("p.png")
	_image(6, 3, Color.RED).save_png(path)
	var image := PhotoImage.load_file(path)
	check(image != null and image.get_size() == Vector2i(6, 3), "png not read")
	check(PhotoImage.load_file(folder.path_join("missing.png")) == null, "missing")
	var text := folder.path_join("t.png")
	var f := FileAccess.open(text, FileAccess.WRITE)
	f.store_string("not an image")
	f.close()
	check(PhotoImage.load_file(text) == null, "text read as image")
	Helpers.remove_folder(folder)
