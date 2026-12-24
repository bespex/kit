#!/bin/sh
# Copies the provider list the crate ships (the offline copy) from github.com/bespex/Data, `main`
# branch. Run before a release.
#
#   dav/update-data.sh                 from GitHub
#   dav/update-data.sh ../Data         from a local clone
set -eu
target="$(cd "$(dirname "$0")" && pwd)/data/dav-providers-v1.json"
path="dav-providers/v1/providers.json"
if [ -n "${1:-}" ]; then
  cp "$1/$path" "$target"
else
  curl -fsSL "https://raw.githubusercontent.com/bespex/Data/main/$path" -o "$target"
fi
echo "$target"
