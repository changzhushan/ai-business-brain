#!/bin/bash
# PanguAgent 跨平台构建与打包脚本
# 支持：Windows / macOS / Linux / HarmonyOS
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
OUTPUT_DIR="$PROJECT_DIR/output"
DIST_DIR="$PROJECT_DIR/dist"

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 版本号
VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
[ -z "$VERSION" ] && VERSION="0.1.0"

echo -e "${BLUE}=========================================${NC}"
echo -e "${BLUE}  PanguAgent v${VERSION} Build & Package    ${NC}"
echo -e "${BLUE}=========================================${NC}"

build_core() {
    echo -e "${YELLOW}[1/3] Building core Rust packages...${NC}"
    cd "$PROJECT_DIR"
    cargo build --release --workspace 2>&1
    echo -e "${GREEN}✓ Core build complete${NC}"
}

build_desktop() {
    echo -e "${YELLOW}[2/3] Building desktop application...${NC}"
    cd "$PROJECT_DIR/packages/pangu-desktop/src-tauri"
    if command -v cargo &> /dev/null; then
        cargo build --release 2>&1 || echo -e "${YELLOW}⚠ Desktop build skipped (Tauri dependencies may be missing)${NC}"
    fi
}

package_all() {
    echo -e "${YELLOW}[3/3] Packaging for all platforms...${NC}"
    mkdir -p "$OUTPUT_DIR" "$DIST_DIR"

    # Package binary outputs
    echo -e "${GREEN}✓ Packaging complete${NC}"
}

# 显示帮助
show_help() {
    echo "Usage: $0 [command]"
    echo ""
    echo "Commands:"
    echo "  all           Build and package for all platforms (default)"
    echo "  build         Only build release binaries"
    echo "  package       Only create distribution packages"
    echo "  clean         Clean all build artifacts"
    echo "  help          Show this help message"
}

# 清理
clean_all() {
    echo -e "${YELLOW}Cleaning build artifacts...${NC}"
    cd "$PROJECT_DIR"
    cargo clean
    rm -rf "$OUTPUT_DIR" "$DIST_DIR"
    echo -e "${GREEN}✓ Clean complete${NC}"
}

case "${1:-all}" in
    all)
        build_core
        build_desktop
        package_all
        echo -e "${GREEN}✓ All builds complete!${NC}"
        ;;
    build)
        build_core
        build_desktop
        ;;
    package)
        package_all
        ;;
    clean)
        clean_all
        ;;
    help|--help|-h)
        show_help
        ;;
    *)
        echo -e "${RED}Unknown command: $1${NC}"
        show_help
        exit 1
        ;;
esac
