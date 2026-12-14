#!/bin/sh
set -eu
. "$(dirname "$0")/env.sh"
cd "$FOLIO_ROOT"
PROFILE=${1:-release}
if [ "$PROFILE" = debug ]; then cargo build --locked; else cargo build --release --locked; fi
APP="$FOLIO_ROOT/dist/Folio.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$FOLIO_ROOT/work/Folio.iconset"
cp "target/$PROFILE/note-rusty" "$APP/Contents/MacOS/Folio"
if [ ! -f assets/Folio.icns ]; then
  swift scripts/icon.swift work/icon-1024.png
  for n in 16 32 128 256 512; do
    sips -z "$n" "$n" work/icon-1024.png --out "work/Folio.iconset/icon_${n}x${n}.png" >/dev/null
    double=$((n * 2))
    sips -z "$double" "$double" work/icon-1024.png --out "work/Folio.iconset/icon_${n}x${n}@2x.png" >/dev/null
  done
  iconutil -c icns work/Folio.iconset -o assets/Folio.icns
fi
cp assets/Folio.icns "$APP/Contents/Resources/Folio.icns"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Folio</string>
<key>CFBundleDisplayName</key><string>Folio</string>
<key>CFBundleIdentifier</key><string>dev.noterusty.folio</string>
<key>CFBundleExecutable</key><string>Folio</string>
<key>CFBundleIconFile</key><string>Folio.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict></plist>
PLIST
codesign --force --deep --sign - "$APP"
echo "Built $APP"
