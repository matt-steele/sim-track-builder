#!/usr/bin/env bash
# Proves the validator catches broken exports: makes deliberately broken copies of a
# good track folder and requires stb-validate to fail each one (exit code 1).
# Usage: scripts/check-broken-exports.sh <folder with stb-validate> <good track folder>
set -euo pipefail
bin=${1:?usage: $0 <bin dir> <good track dir>}
good=${2:?usage: $0 <bin dir> <good track dir>}
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
id=$(basename "$good")

# Each case: a name and the command that breaks the copy (run inside it).
cases=(
  "truncated kn5|head -c 100000 $id.kn5 > cut && mv cut $id.kn5"
  "missing AI line|rm ai/fast_lane.ai"
  "AI line shorter than ui_track.json says|sed -i 's/\"length\": \"[0-9]*\"/\"length\": \"99999\"/' ui/ui_track.json"
  "more pit boxes declared than placed|sed -i 's/\"pitboxes\": \"[0-9]*\"/\"pitboxes\": \"99\"/' ui/ui_track.json"
  "broken map.ini|printf '[PARAMETERS]\r\nWIDTH=0\r\n' > data/map.ini"
  "unparsable surfaces.ini|printf 'KEY=ROAD\r\n' > data/surfaces.ini"
)

{
  echo "### Deliberately broken exports must fail"
  echo
  echo "| Broken copy of \`$id\` | Validator |"
  echo "| --- | --- |"
} >> "$summary"
status=0
for case in "${cases[@]}"; do
  name=${case%%|*}
  break_it=${case#*|}
  copy="$work/$id"
  rm -rf "$copy"
  cp -r "$good" "$copy"
  (cd "$copy" && eval "$break_it")
  # Exit 1 is the only right answer: 0 missed the problem, 2 means the tool could not run.
  set +e
  "$bin/stb-validate" "$copy" > "$work/out.txt"
  code=$?
  set -e
  if [ "$code" -eq 1 ]; then
    echo "caught: $name"
    echo "| $name | ❌ failed, as it should |" >> "$summary"
  else
    echo "NOT caught (exit $code): $name"
    cat "$work/out.txt"
    echo "| $name | ⚠️ exit $code: not caught |" >> "$summary"
    status=1
  fi
done
echo >> "$summary"
exit $status
