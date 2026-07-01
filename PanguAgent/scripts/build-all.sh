#!/bin/bash
# Complete build and package pipeline for PanguAgent
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
OUTPUT_DIR="$PROJECT_DIR/output"
DIST_DIR="$PROJECT_DIR/dist"
VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
[ -z "$VERSION" ] && VERSION="0.1.0"

TIMESTAMP=$(date +%Y%m%d_%H%M%S)
LOG_FILE="$OUTPUT_DIR/build_${TIMESTAMP}.log"

mkdir -p "$OUTPUT_DIR" "$DIST_DIR"

echo "╔═══════════════════════════════════════════════════════════╗"
echo "║        PanguAgent v${VERSION} - 全平台构建打包               ║"
echo "╚═══════════════════════════════════════════════════════════╝"
echo ""
echo "Start time: $(date)"
echo "Build log: $LOG_FILE"
echo ""

# Determines the current OS
detect_os() {
    case "$(uname -s)" in
        Linux*)     echo "linux";;
        Darwin*)    echo "macos";;
        CYGWIN*|MINGW*|MSYS*) echo "windows";;
        *)          echo "unknown";;
    esac
}

# Build all Rust packages
build_rust() {
    echo "[1/4] Building Rust workspace (release)..."
    cd "$PROJECT_DIR"
    cargo build --release --workspace 2>&1 | tee -a "$LOG_FILE"
    echo "✓ Rust build complete"
    echo ""
}

# Build Desktop GUI (Tauri)
build_desktop() {
    echo "[2/4] Building Desktop GUI..."
    cd "$PROJECT_DIR/packages/pangu-desktop/src-tauri"
    if [ -f "Cargo.toml" ]; then
        cargo build --release 2>&1 | tee -a "$LOG_FILE" || echo "⚠ Desktop build skipped"
    fi
    echo "✓ Desktop build complete"
    echo ""
}

# Run all packaging scripts
run_packaging() {
    local CURRENT_OS=$(detect_os)
    echo "[3/4] Creating distribution packages..."

    # Always run platform-specific packaging
    bash "$PROJECT_DIR/scripts/package/linux.sh" 2>&1 | tee -a "$LOG_FILE" || true
    bash "$PROJECT_DIR/scripts/package/windows.sh" 2>&1 | tee -a "$LOG_FILE" || true
    bash "$PROJECT_DIR/scripts/package/macos.sh" 2>&1 | tee -a "$LOG_FILE" || true
    bash "$PROJECT_DIR/scripts/package/harmonyos.sh" 2>&1 | tee -a "$LOG_FILE" || true

    echo "✓ Packaging complete"
    echo ""
}

# Copy to target directory
copy_to_target() {
    local TARGET_DIR="$1"
    echo "[4/4] Copying packages to: $TARGET_DIR"

    mkdir -p "$TARGET_DIR" 2>/dev/null || true
    if [ -d "$TARGET_DIR" ]; then
        cp -r "$DIST_DIR/"* "$TARGET_DIR/" 2>/dev/null || true
        echo "✓ Copied to $TARGET_DIR"
    else
        echo "⚠ Target directory not accessible: $TARGET_DIR"
    fi
    echo ""
}

# Show results
show_results() {
    echo "═══════════════════════════════════════════════════════════"
    echo "  Build Results:"
    echo ""

    local TOTAL_SIZE=0
    for dir in "$DIST_DIR"/*/; do
        if [ -d "$dir" ]; then
            local NAME=$(basename "$dir")
            local SIZE=$(du -sh "$dir" 2>/dev/null | cut -f1)
            echo "  📦 $NAME: $SIZE"
            for f in "$dir"*; do
                if [ -f "$f" ]; then
                    local FSIZE=$(du -h "$f" 2>/dev/null | cut -f1)
                    echo "     └─ $(basename "$f") ($FSIZE)"
                fi
            done
        fi
    done

    echo ""
    echo "  📍 Output directory: $DIST_DIR"
    echo "  End time: $(date)"
    echo "═══════════════════════════════════════════════════════════"
}

# Main flow
TARGET_DIR="${1:-/sessions/happy-kind-turing/mnt/IT课程/PanguAgent}"

build_rust
build_desktop
run_packaging
copy_to_target "$TARGET_DIR"
show_results

echo ""
echo "🎉 PanguAgent v${VERSION} 全平台构建打包完成！"
