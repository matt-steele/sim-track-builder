#!/usr/bin/env bash
# Delivers a slice: builds a fixture from the checked-out commit and puts the zipped AC
# package, the build report and a record (delivery-<fixture>.json and .md, with what changed
# since the last delivery of that fixture) in <ROOT>/<slice slug>/. No pictures unless
# --renders is given (Matt: files only); then the standard preview views are drawn too.
#   scripts/deliver.sh "<Feature>: <outcome>" --to ROOT [--fixture cholla] [--size WxH]
#                      [--samples N] [--allow-branch] [--renders] [--no-terrain]
# Fixtures are listed in scripts/deliver.json; a fixture's "terrain" (ingest artefact,
# zip or folder) is looked up under ROOT and must exist there: the build stops
# loudly when it is missing (--no-terrain builds with a flat far ground on purpose).
# Refuses unless HEAD is origin/main with a clean tree (--allow-branch to try a branch).
# Takes about 4 minutes on 4 cores; --renders adds about 20 at the default 1280x720.
set -euo pipefail
cd "$(dirname "$0")/.."
PY="${PYTHON:-python}"
FIXTURES="scripts/deliver.json"
OUT="out/deliver"
name="${1:-}"
shift || true
fixture=cholla root="" allow=0 renders=0 no_terrain=0 preview_args=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --to) root="$2"; shift 2 ;;
    --fixture) fixture="$2"; shift 2 ;;
    --size|--samples) preview_args+=("$1" "$2"); shift 2 ;;
    --allow-branch) allow=1; shift ;;
    --renders) renders=1; shift ;;
    --no-terrain) no_terrain=1; shift ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done
if [[ -z "$name" || -z "$root" ]]; then
  echo 'usage: scripts/deliver.sh "<Feature>: <outcome>" --to ROOT [--fixture NAME]' >&2
  exit 2
fi
slug="$($PY -m stb_plus.chores slice-check "$name" | tr -d '\r')"

# Windows (Git Bash): Python prints CRLF, and `$(...)` and `read` keep the \r, so every value
# taken from Python output goes through `tr -d '\r'`.

# Step 1: build what main holds, unless told otherwise.
git fetch -q origin main
commit="$(git rev-parse HEAD)" ref="main"
if [[ "$commit" != "$(git rev-parse origin/main)" || -n "$(git status --porcelain)" ]]; then
  if [[ "$allow" != 1 ]]; then
    echo "refused: HEAD is not a clean origin/main (git checkout --detach origin/main, or --allow-branch)" >&2
    exit 1
  fi
  ref="$(git branch --show-current)"
  ref="${ref:-detached}"
fi

# Step 2: the fixture's inputs; the terrain artefact must be under ROOT (or --no-terrain).
declare -A input
while IFS='=' read -r key value; do input[$key]="$value"; done \
  < <($PY -m stb_plus.chores fixture "$FIXTURES" "$fixture" | tr -d '\r')
work="$OUT/$fixture"
rm -rf "$work" && mkdir -p "$work"
build_args=()
if [[ -n "${input[terrain]}" && -e "$root/${input[terrain]}" ]]; then
  terrain="$($PY -m stb_plus.chores terrain "$root/${input[terrain]}" "$work/terrain" | tr -d '\r')"
  build_args+=(--terrain "$terrain")
  echo "terrain  $terrain"
elif [[ -n "${input[terrain]}" && "$no_terrain" != 1 ]]; then
  echo "refused: no terrain artefact at $root/${input[terrain]} (copy it there, or --no-terrain for a flat far ground)" >&2
  exit 1
fi

# Step 3: build (and render only when asked), full logs kept in files, only the tail printed on failure.
run() {
  local label="$1" log="$work/$1.log"
  shift
  if "$@" >"$log" 2>&1; then echo "ok    $label"; else
    echo "FAIL  $label (log: $log)"; tail -n 20 "$log" | sed 's/^/      /'; exit 1
  fi
}
run build scripts/blender/build.sh "${input[document]}" "${input[package]}" \
  "$work/track.blend" "${build_args[@]}"
track="$($PY -c 'import json,sys; print(json.load(open(sys.argv[1]))["trackId"])' "$work/track.report.json" | tr -d '\r')"
if [[ "$renders" == 1 ]]; then
  run preview scripts/blender/preview.sh "${input[document]}" "$work/$track" "$work/preview" \
    "${preview_args[@]}"
fi

# Step 4: zip, copy, record.
$PY -m stb_plus.chores deliver-files "$name" "$fixture" --root "$root" --ref "$ref" \
  --commit "$commit" --package "$work/$track" --pictures "$work/preview" \
  --report "$work/track.report.json"
echo "next: attach the $root/$slug/ zip in the report; delivery-$fixture.md has the numbers"
