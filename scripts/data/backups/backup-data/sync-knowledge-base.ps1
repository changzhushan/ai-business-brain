# ============================================================
# 知识库增量同步脚本
# 功能：检测变更文件 -> 自动Git提交 -> 可选推送
# 用法：sync-knowledge-base.ps1 [-PushRemote]
# ============================================================

param(
    [switch]$PushRemote,
    [switch]$DryRun
)

$ProjectRoot = $PSScriptRoot + "\.."
$LogDir = Join-Path $ProjectRoot "logs"
$LogFile = Join-Path $LogDir "sync.log"
New-Item -ItemType Directory -Path $LogDir -Force | Out-Null

function Write-Log($msg, $level = "INFO") {
    $ts = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    $line = "[$ts] [$level] $msg"
    $line | Out-File -FilePath $LogFile -Append -Encoding UTF8
    if ($level -eq "ERROR") { Write-Host $line -ForegroundColor Red }
    elseif ($level -eq "WARN") { Write-Host $line -ForegroundColor Yellow }
    else { Write-Host $line -ForegroundColor Gray }
}

Write-Host "`n=== 知识库增量同步 ===" -ForegroundColor Cyan
Write-Host "时间: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" -ForegroundColor Gray
Write-Host "模式: $(if ($DryRun) {'模拟'} else {'实际'})`n" -ForegroundColor Gray

Write-Log "开始增量同步"

# 检查Git
$gitCmd = Get-Command git -ErrorAction SilentlyContinue
if (!$gitCmd) {
    Write-Log "Git未安装，跳过同步" "WARN"
    Write-Host "⚠ Git未安装，跳过同步" -ForegroundColor Yellow
    exit 0
}

# 检查.git目录
if (!(Test-Path "$ProjectRoot\.git")) {
    Write-Log "Git仓库未初始化" "ERROR"
    Write-Host "❌ Git仓库不存在，请先运行初始化" -ForegroundColor Red
    exit 1
}

Set-Location $ProjectRoot

# 检测变更（最近1小时内）
$since = (Get-Date).AddHours(-1)
$changedFiles = git status --porcelain 2>$null

if (!$changedFiles) {
    Write-Log "无文件变更"
    Write-Host "✅ 无变更文件" -ForegroundColor Green
    exit 0
}

# 解析变更文件
$changedFileList = @()
$changedFiles | ForEach-Object {
    $parts = $_ -split '\s+', 3
    if ($parts.Count -ge 3) {
        $changedFileList += $parts[2]
    }
}

Write-Log "发现 $($changedFileList.Count) 个变更文件"
foreach ($f in $changedFileList) { Write-Log "  - $f" }

# 统计变更类型
$mdCount = ($changedFileList | Where-Object { $_ -match '\.md$' }).Count
$otherCount = $changedFileList.Count - $mdCount

Write-Host "`n变更统计:" -ForegroundColor Cyan
Write-Host "  Markdown: $mdCount" -ForegroundColor Green
Write-Host "  其他文件: $otherCount" -ForegroundColor Gray

if ($DryRun) {
    Write-Log "[模拟模式] 不会执行实际提交" "WARN"
    Write-Host "`n💡 模拟模式完成，添加 -PushRemote 参数执行实际提交" -ForegroundColor Yellow
    exit 0
}

# 执行Git提交
try {
    git add -A
    $status = git status --porcelain
    
    if ($status) {
        $commitMsg = "自动同步 $(Get-Date -Format 'yyyy-MM-dd HH:mm'): $($changedFileList.Count)个文件变更"
        git commit -m $commitMsg
        Write-Log "提交成功: $commitMsg"
        Write-Host "`n✅ Git提交成功" -ForegroundColor Green
        Write-Host "   消息: $commitMsg" -ForegroundColor Gray
    } else {
        Write-Log "无新的暂存变更"
        Write-Host "ℹ 无新的变更需要提交" -ForegroundColor Cyan
    }
    
    # 推送远程（如果指定）
    if ($PushRemote) {
        Write-Log "推送到远程仓库..."
        git push 2>&1 | Out-Null
        if ($LASTEXITCODE -eq 0) {
            Write-Log "推送成功"
            Write-Host "✅ 远程推送成功" -ForegroundColor Green
        } else {
            Write-Log "推送失败" "WARN"
            Write-Host "⚠ 远程推送失败（可能没有配置远程仓库）" -ForegroundColor Yellow
        }
    }
    
    # 生成变更摘要
    $recentCommits = git log --oneline --since="1 hour ago" 2>$null
    if ($recentCommits) {
        Write-Host "`n最近提交:" -ForegroundColor Cyan
        $recentCommits | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
    }
    
} catch {
    Write-Log "同步失败: $_" "ERROR"
    Write-Host "❌ 同步失败: $_" -ForegroundColor Red
    exit 1
}

# 更新索引
& "$PSScriptRoot\knowledge-index.ps1"

Write-Host "`n✅ 同步完成" -ForegroundColor Green
