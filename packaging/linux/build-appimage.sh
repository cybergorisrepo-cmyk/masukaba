#!/usr/bin/env bash
# Builds Masukaba-Linux.AppImage from target/release/Masukaba.
# Usage: packaging/linux/build-appimage.sh [path/to/appimagetool]
set -euo pipefail
cd "$(dirname "$0")/../.."
TOOL="${1:-appimagetool}"
APP=target/appimage/Masukaba.AppDir
rm -rf target/appimage && mkdir -p "$APP/usr/bin" "$APP/usr/share/applications" "$APP/usr/share/icons/hicolor/512x512/apps"
cp target/release/Masukaba "$APP/usr/bin/Masukaba"
cp packaging/linux/masukaba.desktop "$APP/masukaba.desktop"
cp packaging/linux/masukaba.desktop "$APP/usr/share/applications/"
cp packaging/linux/masukaba.png "$APP/masukaba.png"
cp packaging/linux/masukaba.png "$APP/usr/share/icons/hicolor/512x512/apps/"
cat > "$APP/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/Masukaba" "$@"
RUN
chmod +x "$APP/AppRun" "$APP/usr/bin/Masukaba"
ARCH=x86_64 "$TOOL" --no-appstream "$APP" target/Masukaba-Linux.AppImage
echo "built target/Masukaba-Linux.AppImage"
