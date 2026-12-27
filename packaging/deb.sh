#!/bin/bash
# deb.sh DEST: builds bachira_VERSION_amd64.deb in DEST. Build first: cargo build --release --locked
set -euo pipefail
here="$(dirname "$(readlink -f "$0")")"; dest=$(readlink -f "${1:?where to}"); v=$(bash "$here/version.sh")
top=$(mktemp -d); trap 'rm -rf "$top"' EXIT; root="$top/root"; mkdir -m755 "$root"
bash "$here/stage.sh" "$root"
install -Dm644 "$here/../LICENSE" "$root/usr/share/doc/bachira/copyright"; rm -r "$root/usr/share/licenses"
mkdir "$root/DEBIAN" "$top/debian"
# which libraries the two programs need, and from which version on
printf 'Source: bachira\n\nPackage: bachira\nArchitecture: any\n' > "$top/debian/control"
libs=$(cd "$top" && dpkg-shlibdeps -O root/usr/lib/bachira/bin/* 2>/dev/null | sed -n 's/^shlibs:Depends=//p')
[ -n "$libs" ] || { echo "The libraries could not be found out" >&2; exit 1; }
qml=$(printf ', qml6-module-qtquick%s' '' -controls -dialogs -effects -layouts -shapes -templates -window)
# gamescope is not in every Debian and Ubuntu, and Bachira runs without it, only without MangoHud and limits
cat > "$root/DEBIAN/control" <<X
Package: bachira
Version: $v
Architecture: amd64
Maintainer: Araryarch67 <323543383+Araryarch67@users.noreply.github.com>
Section: contrib/games
Priority: optional
Homepage: https://github.com/Araryarch67/Bachira
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: $libs$qml, qt6-svg-plugins, qt6-wayland, flatpak, xdg-utils
Recommends: gamescope, mangohud, pulseaudio-utils, libnotify-bin
Description: Corestrap alternative for Linux, on top of Sober
 A Roblox launcher with flags, mods, fonts, pointers, earlier servers,
 MangoHud, low latency and sharper lines.
X
dpkg-deb --root-owner-group --build "$root" "$dest/bachira_${v}_amd64.deb"
