# Scenery: Custom item size stretches the mesh

- **2026-12-19: A new custom item takes the mesh's own size in metres (held to the item limits); width, height and depth then stretch it per axis about the middle of its footprint, base on the lowest point.** Alternatives: uniform scale only (the inspector has three size boxes already); keeping the file's pivot (arbitrary between exporters). Why: it matches every other item, so move, turn and resize work unchanged.
