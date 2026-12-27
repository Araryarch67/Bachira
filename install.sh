#!/bin/bash
# Installs Bachira for this user, without a password.   --remove takes it away again
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
share="${XDG_DATA_HOME:-$HOME/.local/share}"; app="$share/bachira-app"; bin="$HOME/.local/bin"; apps="$share/applications"; icons="$share/icons/hicolor/scalable/apps"
menu() { update-desktop-database "$apps" 2>/dev/null || true; gtk-update-icon-cache -q -t "$share/icons/hicolor" 2>/dev/null || true; }

if [ "${1:-}" = --remove ]; then
    if [ -x "$app/bin/bachira" ]; then "$app/bin/bachira" back || true; fi       # Roblox gets its own fonts and pointer back
    if [ "$(xdg-mime query default x-scheme-handler/roblox 2>/dev/null)" = bachira-link.desktop ]; then xdg-mime default org.vinegarhq.Sober.desktop x-scheme-handler/roblox x-scheme-handler/roblox-player || true; fi
    rm -rf "$app"
    rm -f "$bin/bachira" "$apps/bachira.desktop" "$apps/bachira-link.desktop" "$icons/bachira.svg" "$HOME/.local/share/gamescope/reshade/Shaders/Bachira.fx"
    menu
    echo "Bachira is gone. Sober and Roblox are still here. Your settings are in $share/bachira"
    exit
fi

missing=()
python3 -c 'import PySide6.QtQuick, PySide6.QtQuickControls2' 2>/dev/null || missing+=(PySide6)
command -v gamescope >/dev/null || missing+=(gamescope)
command -v flatpak >/dev/null || missing+=(flatpak)
if [ ${#missing[@]} -gt 0 ]; then
    echo "Please install first: ${missing[*]}"
    echo "  Arch:   sudo pacman -S pyside6 gamescope flatpak"
    echo "  Fedora: sudo dnf install python3-pyside6 gamescope flatpak"
    echo "  Other:  the packages may have other names"
    exit 1
fi
new="$app.new"; rm -rf "$new"; mkdir -p "$new" "$bin" "$apps" "$icons"
cp -r bachira bin data LICENSE "$new/"
find "$new" -name __pycache__ -type d -prune -exec rm -rf {} +
rm -rf "$app"; mv "$new" "$app"
ln -sfn "$app/bin/bachira" "$bin/bachira"
for f in bachira bachira-link; do sed "s|^Exec=bachira|Exec=\"$app/bin/bachira\"|" "data/$f.desktop" > "$apps/$f.desktop"; done
cp data/bachira.svg "$icons/"
menu
echo "Bachira $("$app/bin/bachira" --version | cut -d' ' -f2) is in your menu"
