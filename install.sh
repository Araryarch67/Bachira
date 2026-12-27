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
    rm -f "$bin/bachira" "$apps/bachira.desktop" "$apps/bachira-link.desktop" "$icons/bachira.svg"
    menu
    echo "Bachira is gone. Sober and Roblox are still here. Your settings are in $share/bachira"
    exit
fi

missing=()
command -v cargo >/dev/null || missing+=(cargo)
pkg-config --exists Qt6Quick Qt6QuickControls2 2>/dev/null || missing+=("Qt 6 with its files for building")
command -v flatpak >/dev/null || missing+=(flatpak)
if [ ${#missing[@]} -gt 0 ]; then
    printf 'Please install first:'; printf ' %s,' "${missing[@]}" | sed 's/,$/\n/'
    echo "  Arch:   sudo pacman -S rust pkgconf qt6-declarative qt6-svg gamescope flatpak"
    echo "  Fedora: sudo dnf install cargo gcc-c++ qt6-qtdeclarative-devel qt6-qtsvg gamescope flatpak"
    echo "  Other:  the packages may have other names"
    exit 1
fi
cargo build --release --locked
new="$app.new"; rm -rf "$new"; mkdir -p "$new" "$bin" "$apps" "$icons"
bash packaging/app.sh "$new"; cp LICENSE "$new/"
rm -rf "$app"; mv "$new" "$app"
ln -sfn "$app/bin/bachira" "$bin/bachira"
for f in bachira bachira-link; do sed "s|^Exec=bachira|Exec=\"$app/bin/bachira\"|" "data/$f.desktop" > "$apps/$f.desktop"; done
cp data/bachira.svg "$icons/"
menu
echo "Bachira $("$app/bin/bachira" --version | cut -d' ' -f2) is in your menu"
