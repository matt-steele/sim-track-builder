# Scenery: signs and kinds without art stay as drawn

- **2026-12-19: Blender draws only grandstand, gantry, marshalPost, cone and lightPole from the decor list; brakingBoard, hoarding, banner, building, wall, tyreStack and custom keep the editor's drawn mesh.** Alternatives: draw boards and hoardings from the library models; map tyreStack to the Tecpro run. Why: the editor owns each sign's text and picture, so a library board would overwrite what the person typed; Tecpro blocks are not tyres. Reverse: add the kind to KIND_MODELS in props/decor.py.
