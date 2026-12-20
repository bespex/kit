#!/usr/bin/env bash
# Copies the kit's Compose sources (android/src) into an app, in a package of its own, or checks that the copies are current.
#
#   android/sync.sh <app source root> <package>           write
#   android/sync.sh --check <app source root> <package>   fail when a copy differs
#
# Example: android/sync.sh ../Spexlets/Maillet/android/app/src/main/java run.bespex.maillet.kit
set -euo pipefail
check=0
if [ "${1:-}" = "--check" ]; then check=1; shift; fi
if [ $# -ne 2 ]; then sed -n '2,8p' "$0"; exit 2; fi
here="$(cd "$(dirname "$0")" && pwd)"
root="$1"; pkg="$2"
dir="$root/$(echo "$pkg" | tr . /)"
version="$(cat "$here/VERSION")"
status=0
[ $check -eq 1 ] || mkdir -p "$dir"
for src in "$here"/src/*.kt; do
  name="$(basename "$src")"
  want="$(printf '// Generated from be spex kit, android/src/%s (kit android %s). Do not edit: change it in the kit and run android/sync.sh.\n' "$name" "$version"; sed "1s/^package spex\.kit\$/package $pkg/" "$src")"
  if [ $check -eq 1 ]; then
    if [ -f "$dir/$name" ] && [ "$(cat "$dir/$name")" = "$want" ]; then echo "same:      $dir/$name"
    else echo "DIFFERENT: $dir/$name" >&2; status=1; fi
  else
    printf '%s\n' "$want" > "$dir/$name"; echo "written:   $dir/$name"
  fi
done
# Files the kit no longer has.
for f in "$dir"/*.kt; do
  [ -e "$f" ] || continue
  [ -f "$here/src/$(basename "$f")" ] || { echo "NOT IN KIT: $f" >&2; status=1; }
done
exit $status
