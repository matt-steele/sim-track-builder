#!/usr/bin/env bash
# Helpers for the Godot canary (STBG-20, STBG-NFR-1): find the newest Godot beta or release
# candidate, newer than the runtime release we pin, and fetch it with its checksum.
# Source this file; it defines functions only and changes no shell options. Every function
# has a test in scripts/tests/test-canary-lib.sh.

# Tag suffixes that mark a pre-release build in godotengine/godot-builds.
STB_CANARY_KINDS='beta|rc|dev'
# Where each release lists the SHA-512 of every file it ships.
export STB_CANARY_SUMS_FILE="SHA512-SUMS.txt"

# Prints "major.minor" for a Godot tag such as 4.9-beta2 or 4.8-stable, or fails.
# Usage: canary_minor <tag>
canary_minor() {
  local tag="$1"
  if [[ "$tag" =~ ^([0-9]+\.[0-9]+)(\.[0-9]+)?-[a-z0-9]+$ ]]; then
    echo "${BASH_REMATCH[1]}"
  else
    echo "not a Godot tag: $tag" >&2
    return 1
  fi
}

# Succeeds when the text is a Godot pre-release tag such as 4.9-beta2, so a typo fails early.
# Usage: canary_check_tag <tag>
canary_check_tag() {
  local tag="$1"
  if canary_minor "$tag" >/dev/null 2>&1 && [[ "$tag" =~ -(${STB_CANARY_KINDS})[0-9]*$ ]]; then
    return 0
  fi
  echo "'$tag' is not a Godot beta, rc or dev tag (for example 4.9-beta1)" >&2
  return 1
}

# Prints the tag to run the canary on, or nothing when there is none: the first
# beta/rc/dev tag (the list is newest first) whose major.minor is above the pinned runtime's.
# Usage: canary_pick <pinned runtime tag> <tag>...
canary_pick() {
  local pinned="$1" pinned_minor tag minor
  shift
  pinned_minor="$(canary_minor "$pinned")" || return 1
  for tag in "$@"; do
    # Only pre-releases, and only for a Godot newer than the one we run on.
    [[ "$tag" =~ -(${STB_CANARY_KINDS})[0-9]*$ ]] || continue
    minor="$(canary_minor "$tag")" || continue
    if [ "$(printf '%s\n%s\n' "$pinned_minor" "$minor" | sort -V | tail -1)" = "$minor" ] \
      && [ "$minor" != "$pinned_minor" ]; then
      echo "$tag"
      return 0
    fi
  done
  return 0
}

# Prints the zip name for a canary tag by swapping the version in the pinned runtime's name.
# Usage: canary_name <pinned name> <pinned tag> <canary tag>
canary_name() {
  local name="$1" pinned="$2" tag="$3"
  echo "${name//$pinned/$tag}"
}

# Prints the SHA-512 listed for a file in a SHA512-SUMS.txt, or fails when it is not listed.
# Usage: canary_sum <sums file> <file name>
canary_sum() {
  local sums="$1" name="$2" sum
  sum="$(awk -v n="$name" '$2 == n { print $1 }' "$sums")"
  if [ -z "$sum" ]; then
    echo "$name is not listed in $sums" >&2
    return 1
  fi
  echo "$sum"
}
