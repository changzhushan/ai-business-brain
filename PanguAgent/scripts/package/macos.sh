#!/bin/bash
# Package PanguAgent for macOS (DMG)
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
OUTPUT_DIR="$PROJECT_DIR/output"
DIST_DIR="$PROJECT_DIR/dist"
VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
[ -z "$VERSION" ] && VERSION="0.1.0"

echo "Packaging PanguAgent v${VERSION} for macOS..."

mkdir -p "$DIST_DIR/macos"

# Create .app bundle structure
APP_BUNDLE="$DIST_DIR/macos/PanguAgent.app"
mkdir -p "$APP_BUNDLE/Contents/MacOS"
mkdir -p "$APP_BUNDLE/Contents/Resources"

# Copy CLI binary
if [ -f "$PROJECT_DIR/target/release/pangu" ]; then
    cp "$PROJECT_DIR/target/release/pangu" "$APP_BUNDLE/Contents/MacOS/pangu"
fi

# Copy Desktop binary
if [ -f "$PROJECT_DIR/target/release/pangu-desktop" ]; then
    cp "$PROJECT_DIR/target/release/pangu-desktop" "$APP_BUNDLE/Contents/MacOS/pangu-desktop"
fi

# Create Info.plist
cat > "$APP_BUNDLE/Contents/Info.plist" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>pangu</string>
    <key>CFBundleIdentifier</key>
    <string>dev.pangu-agent</string>
    <key>CFBundleName</key>
    <string>PanguAgent</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
</dict>
</plist>
EOF

chmod +x "$APP_BUNDLE/Contents/MacOS/pangu"

# Create DMG (requires hdiutil, macOS only)
if command -v hdiutil &> /dev/null; then
    hdiutil create -volname "PanguAgent" -srcfolder "$APP_BUNDLE" -ov -format UDZO "$DIST_DIR/macos/pangu-agent-${VERSION}-arm64.dmg"
else
    # Just create a tar.gz
    tar -czf "$DIST_DIR/macos/pangu-agent-${VERSION}-macos.tar.gz" -C "$DIST_DIR/macos" PanguAgent.app
fi

echo "✓ macOS packaging complete: $DIST_DIR/macos/"
ls -la "$DIST_DIR/macos/"
