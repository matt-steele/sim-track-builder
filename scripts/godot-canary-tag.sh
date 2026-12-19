#!/usr/bin/env bash
# Prints the newest Godot beta or release candidate newer than the pinned runtime release,
# or nothing when there is none (STBG-20). Needs the `gh` CLI and a token that can read public repos.
# Usage: scripts/godot-canary-tag.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=scripts/lib/release.sh
. "$here/lib/release.sh"
# shellcheck source=scripts/lib/canary.sh
. "$here/lib/canary.sh"

# Releases come newest first; read the tag names of the latest page.
repo="${GODOT_CANARY_REPO:-godotengine/godot-builds}"
mapfile -t tags < <(gh api "repos/$repo/releases?per_page=30" --jq '.[].tag_name')
canary_pick "$(pin GODOT_RUNTIME_VERSION)" "${tags[@]}"
