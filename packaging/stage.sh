#!/bin/bash
# stage.sh DEST: the files of the system-wide packages, as they lie on the disk
set -euo pipefail
dest=${1:?where to}; cd "$(dirname "$(readlink -f "$0")")/.."
app="$dest/usr/lib/bachira"
install -d "$app/bin" "$dest/usr/bin"
cp -r bachira data "$app/"
find "$app" -name __pycache__ -type d -prune -exec rm -rf {} +
rm "$app"/data/*.desktop "$app/data/preview.frag"
install -m755 bin/bachira "$app/bin/bachira"
ln -s ../lib/bachira/bin/bachira "$dest/usr/bin/bachira"
install -Dm644 -t "$dest/usr/share/applications" data/bachira.desktop data/bachira-link.desktop
install -Dm644 -t "$dest/usr/share/icons/hicolor/scalable/apps" data/bachira.svg
install -Dm644 LICENSE "$dest/usr/share/licenses/bachira/LICENSE"
