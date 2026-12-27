#!/bin/bash
# app.sh DEST: the folder Bachira runs from, the same for packages and install.sh
set -euo pipefail
dest=${1:?where to}; cd "$(dirname "$(readlink -f "$0")")/.."
built="${CARGO_TARGET_DIR:-target}/release"
install -Dm755 -t "$dest/bin" "$built/bachira" "$built/bachira-window"
cp -r qml "$dest/"
install -Dm644 -t "$dest/data" data/bachira.svg
