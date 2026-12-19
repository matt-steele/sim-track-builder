#!/usr/bin/env bash
# Layer rules for the runtime add-on godot/addons/stbg_runtime (STBG-11, STBG-FR-16):
#   loader/   reads data; uses no other layer
#   adapter/  makes every engine call that can change between Godot releases; uses no other layer
#   features/ builds the track; may use loader/ and adapter/
# A layer names another by a res://addons/stbg_runtime/<layer>/ path in a preload or load.
# Sourced by scripts/check-addon-layers.sh and its test.

# The add-on's res:// prefix, which every cross-layer reference starts with.
ADDON_RES="res://addons/stbg_runtime"
# The layers, in the order a dependency may point (later ones may use earlier ones only).
ADDON_LAYERS="loader adapter features"

# Prints the layers a file in layer $1 must not reference (one per line).
# Usage: forbidden_layers <layer>
forbidden_layers() {
  local layer="$1" other
  for other in $ADDON_LAYERS; do
    # A layer may use itself; features may also use loader and adapter.
    if [ "$other" = "$layer" ]; then continue; fi
    if [ "$layer" = features ] && [ "$other" != features ]; then continue; fi
    echo "$other"
  done
}

# Prints the layer a path under the add-on belongs to, or nothing for a top-level file.
# Usage: layer_of <addon dir> <file>
layer_of() {
  local rel="${2#"$1"/}"
  case "$rel" in
    */*) echo "${rel%%/*}" ;;
  esac
}

# Prints "<file>: <layer> must not use <other>" for every violation in the add-on folder.
# Usage: layer_violations <addon dir>
layer_violations() {
  local dir="$1" file layer other
  while IFS= read -r file; do
    layer="$(layer_of "$dir" "$file")"
    [ -n "$layer" ] || continue
    for other in $(forbidden_layers "$layer"); do
      if grep -q "$ADDON_RES/$other/" "$file"; then
        echo "$file: $layer must not use $other"
      fi
    done
  done < <(find "$dir" -name '*.gd' | sort)
}
