#!/bin/bash
# Windows packaging script (PowerShell-style, but bash-compatible for cross-build)
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
DIST_DIR="$PROJECT_DIR/dist"
VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
[ -z "$VERSION" ] && VERSION="0.1.0"

echo "Packaging PanguAgent v${VERSION} for Windows (cross)..."
mkdir -p "$DIST_DIR/windows"

# Create Windows ZIP package
WINDOWS_DIR="$DIST_DIR/windows/pangu-agent-${VERSION}-win64"
mkdir -p "$WINDOWS_DIR"

# Copy binaries (from cross-compilation or native build)
for f in "$PROJECT_DIR/target/release/pangu.exe" "$PROJECT_DIR/target/release/pangu-cli.exe" "$PROJECT_DIR/target/release/pangu-desktop.exe"; do
    if [ -f "$f" ]; then
        cp "$f" "$WINDOWS_DIR/"
    fi
done

# Copy config files
mkdir -p "$WINDOWS_DIR/config"
cp -r "$PROJECT_DIR/config/"* "$WINDOWS_DIR/config/" 2>/dev/null || true

# Create README
cat > "$WINDOWS_DIR/README.txt" << EOF
PanguAgent v${VERSION} for Windows
===================================
Open-source cross-platform AI Agent runtime framework

Usage:
  pangu --help
  pangu run "analyze this data"

Desktop mode:
  pangu-desktop

Website: https://pangu-agent.dev
EOF

# Create install.bat
cat > "$WINDOWS_DIR/install.bat" << EOF
@echo off
echo Installing PanguAgent v${VERSION}...
set "INSTALL_DIR=%LOCALAPPDATA%\\Programs\\PanguAgent"
if not exist "%INSTALL_DIR%" mkdir "%INSTALL_DIR%"
xcopy /E /I /Y "%~dp0*" "%INSTALL_DIR%"
setx PATH "%PATH%;%INSTALL_DIR%"
echo Installation complete! Run 'pangu --help' to get started.
pause
EOF

# Package as ZIP
cd "$DIST_DIR/windows"
zip -r "pangu-agent-${VERSION}-win64.zip" "pangu-agent-${VERSION}-win64/" 2>/dev/null || true
rm -rf "pangu-agent-${VERSION}-win64"

echo "✓ Windows cross-packaging complete: $DIST_DIR/windows/"
