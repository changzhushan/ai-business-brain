@"
# PanguAgent 全平台打包脚本 (Windows PowerShell ISE / CLI)
# 用法: .\scripts\package-all.ps1
# 或者: 右键 "使用 PowerShell 运行"

# =========================================
#  PanguAgent 全平台构建打包
# =========================================

$ErrorActionPreference = "Stop"
$ProjectDir = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$DistDir = Join-Path $ProjectDir "dist"
$TargetDir = "E:\IT课程\PanguAgent"
$Version = "0.1.0"

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "  PanguAgent v$Version 全平台构建打包" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: 编译 Rust
Write-Host "[1/5] 编译 Rust workspace (release)..." -ForegroundColor Yellow
Set-Location $ProjectDir
cargo build --release 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "  ⚠ Rust 编译有错误，将使用现有二进制文件" -ForegroundColor Yellow
}

# Step 2: 编译 Desktop
Write-Host "[2/5] 编译 Desktop GUI..." -ForegroundColor Yellow
Set-Location (Join-Path $ProjectDir "packages\pangu-desktop\src-tauri")
cargo build --release 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "  ⚠ Desktop 编译跳过" -ForegroundColor Yellow
}

# Step 3: 创建目录
Write-Host "[3/5] 创建分发目录结构..." -ForegroundColor Yellow
@("windows", "linux", "macos", "harmonyos") | ForEach-Object {
    $null = New-Item -ItemType Directory -Force -Path (Join-Path $DistDir $_)
}

Set-Location $ProjectDir

# Step 4: 打包各平台
Write-Host "[4/5] 打包各平台安装包..." -ForegroundColor Yellow

# ===== Windows =====
Write-Host "   打包 Windows..." -ForegroundColor Green
$WinDir = Join-Path $DistDir "windows\pangu-agent-$Version-win64"
$null = New-Item -ItemType Directory -Force -Path $WinDir

# 复制二进制文件
@("pangu.exe", "pangu-desktop.exe") | ForEach-Object {
    $src = Join-Path $ProjectDir "target\release\$_"
    if (Test-Path $src) { Copy-Item $src $WinDir }
}

# 复制文档
Copy-Item (Join-Path $ProjectDir "LICENSE") $WinDir -ErrorAction SilentlyContinue
Copy-Item (Join-Path $ProjectDir "README.md") $WinDir -ErrorAction SilentlyContinue

# 创建 install.bat
@"
@echo off
echo Installing PanguAgent...
set "INSTALL_DIR=%LOCALAPPDATA%\Programs\PanguAgent"
if not exist "%INSTALL_DIR%" mkdir "%INSTALL_DIR%"
xcopy /E /I /Y "%~dp0*" "%INSTALL_DIR%"
setx PATH "%PATH%;%INSTALL_DIR%"
echo Installation complete!
pause
"@ | Out-File -FilePath (Join-Path $WinDir "install.bat") -Encoding ASCII

# ===== Linux =====
Write-Host "   打包 Linux..." -ForegroundColor Green
$LinuxDir = Join-Path $DistDir "linux\pangu-agent-$Version-linux"
$null = New-Item -ItemType Directory -Force -Path (Join-Path $LinuxDir "bin")

if (Test-Path (Join-Path $ProjectDir "target\release\pangu.exe")) {
    Copy-Item (Join-Path $ProjectDir "target\release\pangu.exe") (Join-Path $LinuxDir "bin\pangu")
}

# desktop entry
@"
[Desktop Entry]
Name=PanguAgent
Comment=AI Agent Runtime Framework
Exec=pangu
Terminal=true
Type=Application
Categories=Utility;Development;AI;
"@ | Out-File -FilePath (Join-Path $LinuxDir "pangu-agent.desktop") -Encoding UTF8

Copy-Item (Join-Path $ProjectDir "LICENSE") $LinuxDir -ErrorAction SilentlyContinue

# ===== macOS =====
Write-Host "   打包 macOS..." -ForegroundColor Green
$MacOSDir = Join-Path $DistDir "macos\PanguAgent.app\Contents"
$null = New-Item -ItemType Directory -Force -Path (Join-Path $MacOSDir "MacOS")
$null = New-Item -ItemType Directory -Force -Path (Join-Path $MacOSDir "Resources")

if (Test-Path (Join-Path $ProjectDir "target\release\pangu.exe")) {
    Copy-Item (Join-Path $ProjectDir "target\release\pangu.exe") (Join-Path $MacOSDir "MacOS\pangu")
}

@"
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
    <string>$Version</string>
    <key>CFBundleShortVersionString</key>
    <string>$Version</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
</dict>
</plist>
"@ | Out-File -FilePath (Join-Path $MacOSDir "Info.plist") -Encoding UTF8

# ===== HarmonyOS =====
Write-Host "   打包 HarmonyOS..." -ForegroundColor Green
$HarmonyDir = Join-Path $DistDir "harmonyos\pangu-agent"

@(
    "entry\src\main\ets\default",
    "entry\src\main\resources\base\element",
    "entry\src\main\resources\base\profile",
    "entry\src\main\resources\rawfile\libs",
    "AppScope"
) | ForEach-Object {
    $null = New-Item -ItemType Directory -Force -Path (Join-Path $HarmonyDir $_)
}

# module.json5
@"
{"module":{"name":"pangu-agent","type":"entry","description":"PanguAgent AI Agent Runtime","mainElement":"MainAbility","deviceTypes":["phone","tablet","2in1"],"deliveryWithInstall":true,"installationFree":false,"abilities":[{"name":"MainAbility","srcEntry":"./ets/default/Ability.ts","description":"PanguAgent Main Ability","icon":"\$media:icon","label":"\$string:app_name","startWindowIcon":"\$media:icon","startWindowBackground":"#FFFFFF","visible":true}]}}
"@ | Out-File -FilePath (Join-Path $HarmonyDir "entry\src\main\module.json5") -Encoding UTF8

# app.json5
@"
{"app":{"bundleName":"dev.pangu-agent","vendor":"PanguAgent","versionCode":1,"versionName":"$Version","minAPIVersion":12,"targetAPIVersion":12}}
"@ | Out-File -FilePath (Join-Path $HarmonyDir "AppScope\app.json5") -Encoding UTF8

# Step 5: 复制到 E:\IT课程\PanguAgent
Write-Host "[5/5] 复制安装包到 $TargetDir ..." -ForegroundColor Yellow
$null = New-Item -ItemType Directory -Force -Path $TargetDir
Copy-Item "$DistDir\*" $TargetDir -Recurse -Force

Write-Host ""
Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "  打包完成！" -ForegroundColor Green
Write-Host "  输出目录: $DistDir" -ForegroundColor White
Write-Host "  目标目录: $TargetDir" -ForegroundColor White
Write-Host "=========================================" -ForegroundColor Cyan
"@
