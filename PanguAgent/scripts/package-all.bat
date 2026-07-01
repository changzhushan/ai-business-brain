@echo off
REM =============================================
REM PanguAgent 全平台构建打包 (Windows CMD)
REM 用法: scripts\package-all.bat
REM =============================================

setlocal enabledelayedexpansion

set "PROJECT_DIR=%~dp0.."
set "DIST_DIR=%PROJECT_DIR%\dist"
set "TARGET_DIR=E:\IT课程\PanguAgent"
set "VERSION=0.1.0"

echo ====================================================
echo   PanguAgent v%VERSION% 全平台构建打包脚本 (CMD)
echo ====================================================
echo.

REM 创建目录
echo [1/4] 创建分发目录...
if not exist "%DIST_DIR%\windows" mkdir "%DIST_DIR%\windows"
if not exist "%DIST_DIR%\linux" mkdir "%DIST_DIR%\linux"
if not exist "%DIST_DIR%\macos" mkdir "%DIST_DIR%\macos"
if not exist "%DIST_DIR%\harmonyos" mkdir "%DIST_DIR%\harmonyos"

REM ----- Windows 打包 -----
echo [2/4] 打包 Windows 安装包...
set "WIN_DIR=%DIST_DIR%\windows\pangu-agent-%VERSION%-win64"
if not exist "%WIN_DIR%" mkdir "%WIN_DIR%"

if exist "%PROJECT_DIR%\target\release\pangu.exe" copy "%PROJECT_DIR%\target\release\pangu.exe" "%WIN_DIR%\"
if exist "%PROJECT_DIR%\target\release\pangu-desktop.exe" copy "%PROJECT_DIR%\target\release\pangu-desktop.exe" "%WIN_DIR%\"
if exist "%PROJECT_DIR%\LICENSE" copy "%PROJECT_DIR%\LICENSE" "%WIN_DIR%\"
if exist "%PROJECT_DIR%\README.md" copy "%PROJECT_DIR%\README.md" "%WIN_DIR%\"

REM ----- Linux 打包 -----
echo [3/4] 打包 Linux 安装包...
set "LINUX_DIR=%DIST_DIR%\linux\pangu-agent-%VERSION%-linux"
if not exist "%LINUX_DIR%" mkdir "%LINUX_DIR%"
if not exist "%LINUX_DIR%\bin" mkdir "%LINUX_DIR%\bin"

if exist "%PROJECT_DIR%\target\release\pangu.exe" copy "%PROJECT_DIR%\target\release\pangu.exe" "%LINUX_DIR%\bin\pangu"
if exist "%PROJECT_DIR%\LICENSE" copy "%PROJECT_DIR%\LICENSE" "%LINUX_DIR%"

echo [Desktop Entry] > "%LINUX_DIR%\pangu-agent.desktop"
echo Name=PanguAgent >> "%LINUX_DIR%\pangu-agent.desktop"
echo Comment=AI Agent Runtime Framework >> "%LINUX_DIR%\pangu-agent.desktop"
echo Exec=pangu >> "%LINUX_DIR%\pangu-agent.desktop"
echo Terminal=true >> "%LINUX_DIR%\pangu-agent.desktop"
echo Type=Application >> "%LINUX_DIR%\pangu-agent.desktop"
echo Categories=Utility;Development;AI; >> "%LINUX_DIR%\pangu-agent.desktop"

REM ----- macOS 打包 -----
echo [3/4] 打包 macOS 安装包...
set "MACOS_DIR=%DIST_DIR%\macos\PanguAgent.app\Contents"
if not exist "%MACOS_DIR%\MacOS" mkdir "%MACOS_DIR%\MacOS"
if not exist "%MACOS_DIR%\Resources" mkdir "%MACOS_DIR%\Resources"

if exist "%PROJECT_DIR%\target\release\pangu.exe" copy "%PROJECT_DIR%\target\release\pangu.exe" "%MACOS_DIR%\MacOS\pangu"

REM ----- HarmonyOS 打包 -----
echo [3/4] 打包 HarmonyOS 安装包...
set "HARMONY_DIR=%DIST_DIR%\harmonyos\pangu-agent"
if not exist "%HARMONY_DIR%\entry\src\main\ets\default" mkdir "%HARMONY_DIR%\entry\src\main\ets\default"
if not exist "%HARMONY_DIR%\entry\src\main\resources\base\element" mkdir "%HARMONY_DIR%\entry\src\main\resources\base\element"
if not exist "%HARMONY_DIR%\entry\src\main\resources\base\profile" mkdir "%HARMONY_DIR%\entry\src\main\resources\base\profile"
if not exist "%HARMONY_DIR%\AppScope" mkdir "%HARMONY_DIR%\AppScope"

REM 复制到目标
echo [4/4] 复制到 %TARGET_DIR% ...
if not exist "%TARGET_DIR%" mkdir "%TARGET_DIR%"
xcopy /E /I /Y "%DIST_DIR%" "%TARGET_DIR%" >nul 2>&1

echo.
echo ====================================================
echo  打包完成！
echo  源目录: %DIST_DIR%
echo  目标: %TARGET_DIR%
echo ====================================================
echo.
echo 下一步: 在 Windows 上运行 scripts\build.ps1 编译 Rust
echo 或在 GitHub Actions 中启用 CI 自动构建
pause
