# PanguAgent 全平台构建打包说明

## 一键打包

### Windows
```powershell
# PowerShell (推荐)
.\scripts\package-all.ps1

# CMD
.\scripts\package-all.bat

# 或手动编译
cargo build --release
```

### Linux / macOS
```bash
# 一键构建打包
chmod +x scripts/build-all.sh
./scripts/build-all.sh

# 或分步执行
cargo build --release
bash scripts/package/linux.sh
bash scripts/package/macos.sh
```

## 平台包结构

### Windows (pangu-agent-x64.exe + pangu-desktop-x64.exe)
- `dist/windows/pangu-agent-{version}-win64/`
  - `pangu.exe` — CLI 模式
  - `pangu-desktop.exe` — 桌面 GUI 模式
  - `install.bat` — 一键安装脚本
  - `README.txt` — 使用说明

### macOS (pangu-agent-arm64.dmg)
- `dist/macos/PanguAgent.app/`
  - `Contents/MacOS/pangu` — 可执行文件
  - `Contents/Info.plist` — 应用配置

### Linux (pangu-agent-x86_64.AppImage / tar.gz)
- `dist/linux/pangu-agent-{version}-linux/`
  - `bin/pangu` — CLI 可执行文件
  - `pangu-agent.desktop` — 桌面快捷方式

### HarmonyOS (pangu-agent-release.hap)
- `dist/harmonyos/pangu-agent/`
  - `entry/src/main/module.json5` — 鸿蒙模块配置
  - `AppScope/app.json5` — 应用级配置

## CI/CD 自动构建

提交流程：
1. 推送到 main 分支 → GitHub Actions 自动构建
2. 创建 Release → 自动构建四平台安装包并上传到 Release

输出目录：`dist/` 下按平台分类
目标目录（打包后自动复制）：`E:\IT课程\PanguAgent`
