#!/bin/bash
# stage.sh DEST: the files of the system-wide packages, as they lie on the disk. Build first: cargo build --release --locked
set -euo pipefail
dest=${1:?where to}; cd "$(dirname "$(readlink -f "$0")")/.."
app="$dest/usr/lib/bachira"
bash packaging/app.sh "$app"
install -d "$dest/usr/bin"
ln -s ../lib/bachira/bin/bachira "$dest/usr/bin/bachira"
install -Dm644 -t "$dest/usr/share/applications" data/bachira.desktop data/bachira-link.desktop
install -Dm644 -t "$dest/usr/share/icons/hicolor/scalable/apps" data/bachira.svg
install -Dm644 LICENSE "$dest/usr/share/licenses/bachira/LICENSE"
