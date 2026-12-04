#!/usr/bin/env bash
set -euo pipefail
APP="zyro-client"
VERSION="$(sed -n 's/^version = "\\([^"]*\\)"/\\1/p' Cargo.toml | head -n1)"
ROOT="$(pwd)"
BIN="$ROOT/target/release/$APP"
DIST="$ROOT/dist"
STAGE="$ROOT/target/package-root"
test -x "$BIN"
mkdir -p "$DIST"
rm -rf "$STAGE"
mkdir -p "$STAGE/usr/bin" "$STAGE/usr/share/applications" "$STAGE/usr/share/icons/hicolor/256x256/apps"
install -m 0755 "$BIN" "$STAGE/usr/bin/$APP"
install -m 0644 resources/app-icon.png "$STAGE/usr/share/icons/hicolor/256x256/apps/zyro-client.png"
cat > "$STAGE/usr/share/applications/zyro-client.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Zyro Client
Comment=A native Minecraft launcher
Exec=zyro-client
Icon=zyro-client
Terminal=false
Categories=Game;
DESKTOP
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/share/doc/zyro-client"
install -m 0644 LICENSE.md "$STAGE/usr/share/doc/zyro-client/copyright"
# Keep the package metadata self-contained. dpkg-shlibdeps requires a Debian
# packaging context (including debian/control), which this standalone script
# does not provide. The previous invocation failed every Debian package build.
cat > "$STAGE/DEBIAN/control" <<CONTROL
Package: zyro-client
Version: $VERSION
Section: games
Priority: optional
Architecture: amd64
Maintainer: Zyro Client
Description: Native Minecraft launcher
CONTROL
dpkg-deb --root-owner-group --build "$STAGE" "$DIST/zyro-client_${VERSION}_amd64.deb"
ARCHROOT="$ROOT/target/arch-package"
rm -rf "$ARCHROOT"
mkdir -p "$ARCHROOT/usr/bin" "$ARCHROOT/usr/share/applications" "$ARCHROOT/usr/share/icons/hicolor/256x256/apps"
install -m 0755 "$BIN" "$ARCHROOT/usr/bin/$APP"
install -m 0644 resources/app-icon.png "$ARCHROOT/usr/share/icons/hicolor/256x256/apps/zyro-client.png"
install -m 0644 "$STAGE/usr/share/applications/zyro-client.desktop" "$ARCHROOT/usr/share/applications/zyro-client.desktop"
mkdir -p "$ARCHROOT/usr/share/licenses/zyro-client"
install -m 0644 LICENSE.md "$ARCHROOT/usr/share/licenses/zyro-client/LICENSE.md"
cat > "$ARCHROOT/.PKGINFO" <<PKGINFO
pkgname = zyro-client
pkgbase = zyro-client
pkgver = ${VERSION}-1
pkgdesc = Native Minecraft launcher
url = https://github.com/buildwithaiket/zyroclient
builddate = $(date +%s)
packager = Zyro Client
size = $(du -sb "$ARCHROOT" | cut -f1)
arch = x86_64
license = custom
PKGINFO
tar --zstd -cf "$DIST/zyro-client-${VERSION}-1-x86_64.pkg.tar.zst" -C "$ARCHROOT" .
