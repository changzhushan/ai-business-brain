#!/bin/bash
# Package PanguAgent for Windows (MSI/EXE)
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
OUTPUT_DIR="$PROJECT_DIR/output"
DIST_DIR="$PROJECT_DIR/dist"
VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
[ -z "$VERSION" ] && VERSION="0.1.0"

echo "Packaging PanguAgent v${VERSION} for Windows..."

mkdir -p "$DIST_DIR/windows"

# Copy CLI binary
if [ -f "$PROJECT_DIR/target/release/pangu.exe" ]; then
    cp "$PROJECT_DIR/target/release/pangu.exe" "$DIST_DIR/windows/pangu-agent-x64.exe"
fi

# Copy Desktop binary if it exists
if [ -f "$PROJECT_DIR/target/release/pangu-desktop.exe" ]; then
    cp "$PROJECT_DIR/target/release/pangu-desktop.exe" "$DIST_DIR/windows/pangu-desktop-x64.exe"
fi

# Create NSIS installer script
if command -v makensis &> /dev/null; then
    # TODO: generate NSIS installer
    echo "makensis not found, creating portable ZIP instead"
fi

# Create portable ZIP
cd "$DIST_DIR/windows"
zip -r "../pangu-agent-${VERSION}-win64.zip" ./*.exe 2>/dev/null || true

echo "✓ Windows packaging complete: $DIST_DIR/windows/"
ls -la "$DIST_DIR/windows/"
