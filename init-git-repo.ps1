# 初始化 Git 仓库脚本
# 用法: powershell -ExecutionPolicy Bypass -File init-git-repo.ps1

$ErrorActionPreference = "Stop"
$base = Split-Path -Parent $MyInvocation.MyCommand.Path

Write-Host "=== Git 仓库初始化 ===" -ForegroundColor Cyan

# 检查是否已有 .git
if (Test-Path "$base\.git") {
    Write-Host "[INFO] Git 仓库已存在" -ForegroundColor Yellow
    git -C $base log --oneline -5
} else {
    # 初始化
    git -C $base init -b main
    Write-Host "[OK] 已初始化 Git 仓库 (分支: main)" -ForegroundColor Green
}

# 添加所有文件
git -C $base add .
Write-Host "[OK] 已暂存所有文件" -ForegroundColor Green

# 首次提交
$commitMsg = "初始提交: 知识库整理 + 项目结构"
git -C $base commit -m $commitMsg
Write-Host "[OK] 首次提交完成" -ForegroundColor Green

# 显示统计
Write-Host ""
Write-Host "=== 仓库统计 ===" -ForegroundColor Cyan
git -C $base status --short | Measure-Object | ForEach-Object {
    Write-Host "文件数: $($_.Count)" -ForegroundColor White
}
git -C $base ls-files | Measure-Object | ForEach-Object {
    Write-Host "已追踪文件: $($_.Count)" -ForegroundColor White
}

Write-Host ""
Write-Host "=== 下一步 ===" -ForegroundColor Cyan
Write-Host "1. 配置远程仓库: git remote add origin <url>"
Write-Host "2. 推送: git push -u origin main"
