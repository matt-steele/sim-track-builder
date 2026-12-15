## Image helpers for the background photo (T-015, TRK-13): reading a picked file,
## preparing it the way the web app does (scaled down so its longest side fits, laid
## on white so transparent areas stay light, re-encoded as JPEG) and turning a
## stored image back into a texture. The size limit and JPEG quality come from the
## extension (NFR-18), so the two apps keep files alike.
extends RefCounted

## Media type of a prepared photo.
const JPEG_TYPE := "image/jpeg"
## Colour under transparent areas, as the web app paints them.
const UNDERLAY := Color.WHITE


## The size that fits `size` inside `max_px` on its longest side, never scaling up;
## whole pixels, at least 1 each way.
static func fitted_size(size: Vector2i, max_px: int) -> Vector2i:
	var k := minf(1.0, float(max_px) / float(maxi(maxi(size.x, size.y), 1)))
	return Vector2i(maxi(1, roundi(size.x * k)), maxi(1, roundi(size.y * k)))


## Reads an image file, or null when it cannot be read as one.
static func load_file(path: String) -> Image:
	if not FileAccess.file_exists(path):
		return null
	var image := Image.new()
	return image if image.load(path) == OK and not image.is_empty() else null


## A copy of `source` scaled to fit `max_px`, on white, as plain RGB.
static func prepare(source: Image, max_px: int) -> Image:
	# Step 1: lay it on white, which also drops any alpha channel.
	var image := Image.create_empty(source.get_width(), source.get_height(), false, Image.FORMAT_RGBA8)
	image.fill(UNDERLAY)
	var rgba := source.duplicate() as Image
	rgba.decompress()
	rgba.convert(Image.FORMAT_RGBA8)
	image.blend_rect(rgba, Rect2i(Vector2i.ZERO, rgba.get_size()), Vector2i.ZERO)
	image.convert(Image.FORMAT_RGB8)
	# Step 2: scale down so the longest side fits.
	var size := fitted_size(image.get_size(), max_px)
	if size != image.get_size():
		image.resize(size.x, size.y, Image.INTERPOLATE_LANCZOS)
	return image


## `image` encoded as JPEG at `quality` (0 to 1).
static func encode(image: Image, quality: float) -> PackedByteArray:
	return image.save_jpg_to_buffer(quality)


## A texture from encoded `bytes` of `media_type`, or null when they do not decode.
static func texture_from(bytes: PackedByteArray, media_type: String) -> ImageTexture:
	if bytes.is_empty():
		return null
	var image := Image.new()
	var error := ERR_FILE_UNRECOGNIZED
	match media_type:
		"image/jpeg":
			error = image.load_jpg_from_buffer(bytes)
		"image/png":
			error = image.load_png_from_buffer(bytes)
		"image/webp":
			error = image.load_webp_from_buffer(bytes)
	if error != OK or image.is_empty():
		return null
	return ImageTexture.create_from_image(image)
