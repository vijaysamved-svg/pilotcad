#!/usr/bin/env bash
# Stage the PilotCAD Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.pilotcad-nightly"
mv "$stage/bin/pilotcad" "$stage/bin/.pilotcad-nightly/pilotcad"
cp "$here/nightly-arch-launch.sh" "$stage/bin/pilotcad"
chmod 755 "$stage/bin/pilotcad"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
