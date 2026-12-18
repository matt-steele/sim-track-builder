## Settings shared by the visual checks: picture sizes, camera views and how much two
## pictures may differ before a check fails. Kept in one place so CI and the unit tests agree.
extends RefCounted

## Size of every track render, pixels. Small keeps pictures light and software GL quick.
const RENDER_SIZE := Vector2i(640, 480)
## Window size for editor screenshots (the editor's default window size).
const UI_SIZE := Vector2i(1280, 720)
## Background of track renders (sky blue, so a missing mesh is obvious).
const BACKGROUND := Color(0.55, 0.70, 0.85)

## A pixel differs when any channel (0-255) is further than this from the base commit's picture.
## Absorbs rounding and driver differences between software and hardware GL.
const CHANNEL_TOLERANCE := 12
## A track render fails when more than this fraction of its pixels differ.
const TRACK_MAX_BAD_FRACTION := 0.002
## Editor screenshots hold text, which different font rasterisers shift slightly: looser.
const UI_MAX_BAD_FRACTION := 0.02

## Frames to wait before grabbing a picture, so the viewport has drawn the scene.
const SETTLE_FRAMES := 3

## Camera views of each track: name, then the view's settings (see track_renderer.gd).
const VIEWS := {
	"top": {"orthographic": true, "height_over_size": 1.0},
	"iso": {"orthographic": false, "direction": Vector3(1.0, 1.1, 1.0), "fov": 45.0},
}
## Extra room around the track in the picture, as a multiple of its size.
const VIEW_MARGIN := 1.15

## File extension of base and actual pictures.
const PICTURE_EXT := "png"
## Folder names under the output folder.
const ACTUAL_DIR := "actual"
const DIFF_DIR := "diff"
