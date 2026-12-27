# cargo build --release --locked && rpmbuild -bb --define "_src FOLDER" --define "_v VERSION" packaging/bachira.spec
%global debug_package %{nil}
Name:           bachira
Version:        %{_v}
Release:        1%{?dist}
Summary:        Corestrap alternative for Linux, on top of Sober
License:        GPL-3.0-only
URL:            https://github.com/Araryarch67/Bachira
Requires:       qt6-qtdeclarative, qt6-qtsvg, gamescope, flatpak, xdg-utils, hicolor-icon-theme
Recommends:     mangohud, pulseaudio-utils, libnotify

%description
A Roblox launcher with flags, mods, fonts, pointers, earlier servers, MangoHud, low latency and sharper lines. Sober is installed from Flathub by Bachira itself.

%install
bash %{_src}/packaging/stage.sh %{buildroot}

%files
/usr/lib/bachira
/usr/bin/bachira
/usr/share/applications/bachira.desktop
/usr/share/applications/bachira-link.desktop
/usr/share/icons/hicolor/scalable/apps/bachira.svg
%license /usr/share/licenses/bachira/LICENSE
