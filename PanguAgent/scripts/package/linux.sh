#!/bin/bash
# Package PanguAgent for Linux (AppImage/DEB)
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
OUTPUT_DIR="$PROJECT_DIR/output"
DIST_DIR="$PROJECT_DIR/dist"
VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
[ -z "$VERSION" ] && VERSION="0.1.0"

echo "Packaging PanguAgent v${VERSION} for Linux..."

mkdir -p "$DIST_DIR/linux"

# Create AppDir structure for AppImage
APPDIR="$DIST_DIR/linux/PanguAgent.AppDir"
mkdir -p "$APPDIR/usr/bin"
mkdir -p "$APPDIR/usr/share/applications"
mkdir -p "$APPDIR/usr/share/icons/hicolor/256x256/apps"

# Copy CLI binary
if [ -f "$PROJECT_DIR/target/release/pangu" ]; then
    cp "$PROJECT_DIR/target/release/pangu" "$APPDIR/usr/bin/pangu"
fi

# Copy Desktop binary
if [ -f "$PROJECT_DIR/target/release/pangu-desktop" ]; then
    cp "$PROJECT_DIR/target/release/pangu-desktop" "$APPDIR/usr/bin/pangu-desktop"
fi

# Create desktop entry
cat > "$APPDIR/usr/share/applications/pangu-agent.desktop" << EOF
[Desktop Entry]
Name=PanguAgent
Comment=Open-source cross-platform AI Agent runtime framework
Exec=pangu
Icon=pangu-agent
Terminal=true
Type=Application
Categories=Utility;Development;AI;
EOF

# Create AppRun
cat > "$APPDIR/AppRun" << 'APPRUN'
#!/bin/bash
DIR="$(dirname "$(readlink -f "$0")")"
export PATH="$DIR/usr/bin:$PATH"
exec "$DIR/usr/bin/pangu" "$@"
APPRUN
chmod +x "$APPDIR/AppRun"

# Try appimagetool or just create tar.gz
if command -v appimagetool &> /dev/null; then
    appimagetool "$APPDIR" "$DIST_DIR/linux/pangu-agent-${VERSION}-x86_64.AppImage"
else
    # Create desktop+CLI bundle
    cd "$DIST_DIR/linux"
    tar -czf "pangu-agent-${VERSION}-linux-x64.tar.gz" -C "$APPDIR" usr 2>/dev/null || true

    # Also create a simple standalone binary package
    mkdir -p "pangu-agent-${VERSION}-linux"
    if [ -f "$PROJECT_DIR/target/release/pangu" ]; then
        cp "$PROJECT_DIR/target/release/pangu" "pangu-agent-${VERSION}-linux/"
    fi
    cp "$APPDIR/usr/share/applications/pangu-agent.desktop" "pangu-agent-${VERSION}-linux/"
    tar -czf "pangu-agent-${VERSION}-linux-x64.tar.gz" "pangu-agent-${VERSION}-linux/"
    rm -rf "pangu-agent-${VERSION}-linux"
fi

echo "✓ Linux packaging complete: $DIST_DIR/linux/"
ls -la "$DIST_DIR/linux/"
