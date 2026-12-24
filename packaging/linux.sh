#!/bin/sh
# Baut .deb, .rpm und .tar.gz aus target/release/mein-tool und target/LIZENZEN.txt (tools/lizenzen.py).
# Aufruf: packaging/linux.sh 0.1.0
set -eu
version=${1:?Version fehlt}
cd "$(dirname "$0")/.."
bin=${BIN:-target/release/mein-tool}
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -Dm755 "$bin" "$root/usr/bin/mein-tool"
install -Dm644 packaging/icon.png "$root/usr/share/icons/hicolor/256x256/apps/mein-tool.png"
install -Dm644 packaging/icon.svg "$root/usr/share/icons/hicolor/scalable/apps/mein-tool.svg"
install -Dm644 packaging/mein-tool.desktop "$root/usr/share/applications/mein-tool.desktop"
install -Dm644 LICENSE "$root/usr/share/doc/mein-tool/copyright"
install -Dm644 target/LIZENZEN.txt "$root/usr/share/doc/mein-tool/LIZENZEN.txt"
mkdir -p dist
# die jüngste Fassung der C-Bibliothek, die das Programm verlangt
glibc=$(objdump -T "$bin" | sed -n 's/.*GLIBC_\([0-9.]*\)).*/\1/p' | sort -Vu | tail -1)
echo "glibc $glibc"
tar -C "$root/usr" --owner=0 --group=0 -czf "dist/Mein-Tool-Linux-x86_64.tar.gz" bin share

# Fenster- und Grafikbibliotheken lädt das Programm erst beim Start, ldd zeigt sie nicht.
mkdir "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<CONTROL
Package: mein-tool
Version: $version
Architecture: amd64
Maintainer: DcBexter <2346602+DcBexter@users.noreply.github.com>
Section: utils
Priority: optional
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: libc6 (>= $glibc), libgcc-s1, libwayland-client0, libwayland-cursor0, libwayland-egl1, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libegl1, libvulkan1
Recommends: mesa-vulkan-drivers, xdg-utils
Description: Short description
CONTROL
dpkg-deb --root-owner-group --build "$root" "dist/Mein-Tool-Linux-amd64.deb"

# Fedora, openSUSE und Verwandte. Namen von Bibliotheken statt Paketen: die heißen überall gleich.
rm -r "$root/DEBIAN"
spec=$(mktemp)
cat > "$spec" <<SPEC
Name: mein-tool
Version: $version
Release: 1
Summary: Short description
License: MIT
URL: https://github.com/DcBexter/mein-tool
Requires: libwayland-client.so.0()(64bit), libwayland-cursor.so.0()(64bit), libwayland-egl.so.1()(64bit)
Requires: libxkbcommon.so.0()(64bit), libxkbcommon-x11.so.0()(64bit), libX11.so.6()(64bit), libX11-xcb.so.1()(64bit)
Requires: libXcursor.so.1()(64bit), libXi.so.6()(64bit), libEGL.so.1()(64bit), libvulkan.so.1()(64bit)
Recommends: xdg-utils
%description
Short description
%install
cp -a $root/usr %{buildroot}/
%files
/usr/bin/mein-tool
/usr/share/applications/mein-tool.desktop
/usr/share/icons/hicolor/256x256/apps/mein-tool.png
/usr/share/icons/hicolor/scalable/apps/mein-tool.svg
%dir /usr/share/doc/mein-tool
%license /usr/share/doc/mein-tool/copyright
%doc /usr/share/doc/mein-tool/LIZENZEN.txt
SPEC
rpmbuild -bb --quiet --target x86_64 --define "_topdir $root/top" \
  --define "_rpmdir $root/out" --define "_rpmfilename Mein-Tool-Linux-x86_64.rpm" \
  --define "__os_install_post %{nil}" --define "_build_id_links none" "$spec"
rm "$spec"
cp "$root/out/Mein-Tool-Linux-x86_64.rpm" dist/
