#!/bin/bash
# deb.sh DEST: builds bachira_VERSION_all.deb in DEST
set -euo pipefail
here="$(dirname "$(readlink -f "$0")")"; dest=$(readlink -f "${1:?where to}"); v=$(bash "$here/version.sh")
root=$(mktemp -d); trap 'rm -rf "$root"' EXIT; chmod 755 "$root"
bash "$here/stage.sh" "$root"
install -Dm644 "$here/../LICENSE" "$root/usr/share/doc/bachira/copyright"; rm -r "$root/usr/share/licenses"
mkdir "$root/DEBIAN"
qml=$(printf ', qml6-module-qtquick%s' '' -controls -dialogs -effects -layouts -shapes -templates -window)
# gamescope is not in every Debian and Ubuntu, and Bachira runs without it, only without the picture settings
cat > "$root/DEBIAN/control" <<X
Package: bachira
Version: $v
Architecture: all
Maintainer: Araryarch67 <323543383+Araryarch67@users.noreply.github.com>
Section: contrib/games
Priority: optional
Homepage: https://github.com/Araryarch67/Bachira
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: python3 (>= 3.11), python3-pyside6.qtcore, python3-pyside6.qtgui, python3-pyside6.qtqml, python3-pyside6.qtquick, python3-pyside6.qtquickcontrols2$qml, qt6-svg-plugins, qt6-wayland, flatpak, xdg-utils
Recommends: gamescope, mangohud, pulseaudio-utils, libnotify-bin
Description: Corestrap alternative for Linux, on top of Sober
 A Roblox launcher with flags, mods, fonts, pointers, earlier servers,
 MangoHud, low latency and picture settings.
X
dpkg-deb --root-owner-group --build "$root" "$dest/bachira_${v}_all.deb"
