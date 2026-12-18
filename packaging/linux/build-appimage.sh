#!/usr/bin/env bash
# Builds Masukaba-Linux.AppImage from target/release/Kodzy.
# Usage: packaging/linux/build-appimage.sh [path/to/appimagetool]
set -euo pipefail
cd "$(dirname "$0")/../.."
TOOL="${1:-appimagetool}"
APP=target/appimage/Kodzy.AppDir
rm -rf target/appimage && mkdir -p "$APP/usr/bin" "$APP/usr/share/applications" "$APP/usr/share/icons/hicolor/512x512/apps"
cp target/release/Kodzy "$APP/usr/bin/Kodzy"
cp packaging/linux/masukaba.desktop "$APP/masukaba.desktop"
cp packaging/linux/masukaba.desktop "$APP/usr/share/applications/"
cp packaging/linux/masukaba.png "$APP/masukaba.png"
cp packaging/linux/masukaba.png "$APP/usr/share/icons/hicolor/512x512/apps/"
cat > "$APP/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/Kodzy" "$@"
RUN
chmod +x "$APP/AppRun" "$APP/usr/bin/Kodzy"
ARCH=x86_64 "$TOOL" --no-appstream "$APP" target/Masukaba-Linux.AppImage
echo "built target/Masukaba-Linux.AppImage"
