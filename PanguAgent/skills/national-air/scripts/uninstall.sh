#!/usr/bin/env bash
set -euo pipefail

# National Air ── 卸载脚本 (Linux/macOS)
# 安全可逆: 备份配置后再清理

VERSION="1.0.0"

echo ""
echo "  ✈️  National Air v$VERSION ── 卸载工具"
echo "  ────────────────────────────────"
echo ""

# 备份
BACKUP_DIR="$HOME/.openclaw.bak.$(date +%Y%m%d_%H%M%S)"

echo "📦 创建备份: $BACKUP_DIR"
mkdir -p "$BACKUP_DIR"

if [ -d "$HOME/.openclaw" ]; then
    cp -r "$HOME/.openclaw" "$BACKUP_DIR/.openclaw"
    echo "  ✅ 配置已备份"
fi

if [ -d "$HOME/.openclaw-d" ]; then
    cp -r "$HOME/.openclaw-d" "$BACKUP_DIR/.openclaw-d"
    echo "  ✅ OpenClaw 数据已备份"
fi

echo ""
read -p "⚠️  确认卸载 National Air/OpenClaw? [y/N] " -n 1 -r
echo ""

if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "❌ 卸载取消。备份保留在: $BACKUP_DIR"
    exit 0
fi

# 停止服务
echo ""
echo "🛑 停止 OpenClaw 服务..."
if command -v openclaw &>/dev/null; then
    openclaw gateway stop 2>/dev/null || true
fi

# 删除安装文件
echo "🗑️  删除安装文件..."
rm -rf "$HOME/openclaw" 2>/dev/null && echo "  ✅ openclaw 目录已删除" || echo "  ⚠️  openclaw 目录不存在"
rm -rf "$HOME/.openclaw" 2>/dev/null && echo "  ✅ .openclaw 目录已删除" || echo "  ⚠️  .openclaw 目录不存在"
rm -rf "$HOME/.openclaw-d" 2>/dev/null && echo "  ✅ .openclaw-d 目录已删除" || echo "  ⚠️  .openclaw-d 目录不存在"

echo ""
echo "  ✅ National Air 已卸载"
echo "  备份保留在: $BACKUP_DIR"
echo "  如需恢复: cp -r $BACKUP_DIR/.openclaw ~/.openclaw"
echo ""
