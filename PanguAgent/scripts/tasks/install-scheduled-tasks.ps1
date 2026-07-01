# ============================================
# PanguAgent 定时任务安装脚本
# 用法: 右键 PowerShell > 以管理员身份运行
#       然后执行: .\install-scheduled-tasks.ps1
# ============================================

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path $MyInvocation.MyCommand.Path -Parent
$panguHome = Join-Path $scriptDir "..\.."
$psPath = (Get-Command pwsh).Source

$tasks = @(
    @{ Id="system-health-check"; Desc="PanguAgent 系统健康检查" },
    @{ Id="kb-index-update"; Desc="PanguAgent 知识库索引更新" },
    @{ Id="memory-daily-review"; Desc="PanguAgent 记忆每日回顾" },
    @{ Id="memory-weekly-review"; Desc="PanguAgent 记忆每周回顾" },
    @{ Id="memory-auto-cleanup"; Desc="PanguAgent 记忆自动清理" },
    @{ Id="kb-daily-maintenance"; Desc="PanguAgent 知识库每日维护" },
    @{ Id="kb-weekly-dedup"; Desc="PanguAgent 知识库每周去重" },
    @{ Id="skill-auto-upgrade"; Desc="PanguAgent 技能自动升级" },
    @{ Id="skill-auto-adjust"; Desc="PanguAgent 技能自动分级" },
    @{ Id="skill-knowledge-optimize"; Desc="PanguAgent 技能知识库优化" },
    @{ Id="agent-team-auto-learn"; Desc="PanguAgent Agent自动学习" },
    @{ Id="agent-team-performance-report"; Desc="PanguAgent Agent性能报告" },
    @{ Id="system-backup"; Desc="PanguAgent 系统备份" }
)

Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "  PanguAgent 定时任务安装器" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

# 检查管理员权限
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "[!] 请以管理员身份运行此脚本！" -ForegroundColor Yellow
    Write-Host "    右键点击 PowerShell > 以管理员身份运行" -ForegroundColor Yellow
    Write-Host ""
    exit 1
}

Write-Host "[*] 正在注册 $($tasks.Count) 个定时任务..." -ForegroundColor White

$success = 0
$failed = 0
$skipped = 0

foreach ($task in $tasks) {
    $tId = $task.Id
    $tDesc = $task.Desc
    $nextRun = (Get-Date).AddMinutes(15).ToString("HH:mm")
    $fullCmd = "`"$psPath`" -NoProfile -ExecutionPolicy Bypass -File `"$panguHome\scripts\tasks\scheduler.ps1`" run-once $tId"
    
    try {
        # 检查是否已存在
        $existing = schtasks /query /TN "PanguAgent\$tId" /fo LIST 2>&1
        if ($existing -match "Ready") {
            Write-Host "  [跳过] $tId - 已存在" -ForegroundColor DarkYellow
            $skipped++
            continue
        }
        
        # 创建任务
        $result = schtasks /Create /TN "PanguAgent\$tId" /TR $fullCmd /SC ONCE /ST $nextRun /RL HIGHEST /F 2>&1
        
        if ($LASTEXITCODE -eq 0) {
            # 立即运行一次
            Invoke-Expression $fullCmd 2>&1 | Out-Null
            Write-Host "  [成功] $tId - $tDesc" -ForegroundColor Green
            $success++
        } else {
            Write-Host "  [失败] $tId - $result" -ForegroundColor Red
            $failed++
        }
    } catch {
        Write-Host "  [失败] $tId - $($_.Exception.Message)" -ForegroundColor Red
        $failed++
    }
}

Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "  安装结果" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "  成功: $success" -ForegroundColor Green
Write-Host "  跳过: $skipped" -ForegroundColor Yellow
Write-Host "  失败: $failed" -ForegroundColor Red
Write-Host ""

if ($failed -eq 0) {
    Write-Host "[✓] 所有任务安装成功！" -ForegroundColor Green
    Write-Host ""
    Write-Host "管理命令:" -ForegroundColor Cyan
    Write-Host "  查看任务: schtasks /query /TN `""PanguAgent\*`" /fo TABLE" -ForegroundColor Gray
    Write-Host "  手动运行: .\scheduler.ps1 run-once <task-id>" -ForegroundColor Gray
    Write-Host "  启动调度: .\scheduler.ps1 start" -ForegroundColor Gray
    Write-Host "  卸载全部: .\scheduler.ps1 uninstall" -ForegroundColor Gray
} else {
    Write-Host "[!] 部分任务安装失败，请检查错误信息。" -ForegroundColor Yellow
}
Write-Host ""
