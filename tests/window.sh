#!/bin/bash
# window.sh [FOLDER]: opens every page and the start window without a screen, and fails on any complaint of Qt.
# FOLDER is where bachira-window lies; without it the one that was just built is taken.
set -uo pipefail
bin="${1:-$(dirname "$(readlink -f "$0")")/../target/debug}/bachira-window"
home=$(mktemp -d); trap 'rm -rf "$home"' EXIT
one() {
    mkdir -p "$home/$1"
    said=$(env -u XDG_DATA_HOME -u XDG_CACHE_HOME -u XDG_CONFIG_HOME HOME="$home/$1" QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software BACHIRA_CHECK=4000 timeout 60 "$bin" "${@:2}" 2>&1)
    code=$?
    if [ $code = 0 ]; then echo "ok   $1"; else echo "FAIL $1 ($code) $said"; return 1; fi
}
jobs=()
for page in play activity flags look studio upkeep settings; do one "$page" show "$page" & jobs+=($!); done
one start start & jobs+=($!)
bad=0; for j in "${jobs[@]}"; do wait "$j" || bad=1; done
exit $bad
