# PanguAgent 定期任务调度器
param(
    [ValidateSet("start", "stop", "status", "run-once", "install", "uninstall")]
    [string]$Action = "status",
    [string]$TaskName = $null
)

$LogDir = Join-Path $PSScriptRoot "..\..\logs\tasks"
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }

$Tasks = @{
    "memory-daily-review" = @{ Desc="记忆每日回顾"; Interval=86400; Script="memory-daily-review.ps1" }
    "memory-weekly-review" = @{ Desc="记忆每周回顾"; Interval=604800; Script="memory-weekly-review.ps1" }
    "memory-auto-cleanup" = @{ Desc="记忆自动清理"; Interval=3600; Script="memory-auto-cleanup.ps1" }
    "kb-index-update" = @{ Desc="知识库索引更新"; Interval=3600; Script="kb-index-update.ps1" }
    "kb-daily-maintenance" = @{ Desc="知识库每日维护"; Interval=86400; Script="kb-daily-maintenance.ps1" }
    "kb-weekly-dedup" = @{ Desc="知识库每周去重"; Interval=604800; Script="kb-weekly-dedup.ps1" }
    "skill-auto-upgrade" = @{ Desc="技能自动升级"; Interval=86400; Script="skill-auto-upgrade.ps1" }
    "skill-auto-adjust" = @{ Desc="技能自动分级"; Interval=43200; Script="skill-auto-adjust.ps1" }
    "skill-knowledge-optimize" = @{ Desc="技能知识库优化"; Interval=604800; Script="skill-knowledge-optimize.ps1" }
    "agent-team-auto-learn" = @{ Desc="Agent自动学习"; Interval=3600; Script="agent-team-auto-learn.ps1" }
    "agent-team-report" = @{ Desc="Agent性能报告"; Interval=604800; Script="agent-team-performance-report.ps1" }
    "system-health-check" = @{ Desc="系统健康检查"; Interval=3600; Script="system-health-check.ps1" }
    "system-backup" = @{ Desc="系统备份"; Interval=86400; Script="system-backup.ps1" }
}

function Show-TaskStatus {
    Write-Host ""
    Write-Host "=== PanguAgent Scheduled Tasks ===" -ForegroundColor Cyan
    Write-Host ("Time: " + (Get-Date -Format "yyyy-MM-dd HH:mm:ss"))
    Write-Host ""
    foreach ($Task in $Tasks.GetEnumerator()) {
        Write-Host ("  [" + $Task.Key + "] " + $Task.Value.Desc) -ForegroundColor Green
        Write-Host ("      Interval: " + $Task.Value.Interval + "s") -ForegroundColor DarkGray
    }
    Write-Host ("Total: " + $Tasks.Count + " tasks") -ForegroundColor Cyan
}

function Run-Task {
    param([string]$TaskId)
    if (-not $Tasks.ContainsKey($TaskId)) { Write-Host "Unknown: $TaskId"; return }
    $TaskDef = $Tasks[$TaskId]
    $TaskScript = Join-Path $PSScriptRoot $TaskDef.Script
    $StartTime = Get-Date
    Write-Host ("[" + (Get-Date -Format "HH:mm:ss") + "] Running: " + $TaskId) -ForegroundColor Green
    if (Test-Path $TaskScript) { & $TaskScript } else { Write-Host "Not found: " + $TaskScript -ForegroundColor Yellow }
    $Duration = ((Get-Date) - $StartTime).TotalSeconds
    $StateObj = @{ LastRun = (Get-Date).ToString("yyyy-MM-ddTHH:mm:ss"); Duration = [math]::Round($Duration, 2); Status = "Completed" }
    $StatePath = Join-Path $PSScriptRoot "..\..\data\task_state_" + $TaskId + ".json"
    New-Item (Split-Path $StatePath -Parent) -ItemType Directory -Force | Out-Null
    $StateObj | ConvertTo-Json | Set-Content $StatePath -Encoding UTF8
    Write-Host ("  Done (" + [math]::Round($Duration, 1) + "s)") -ForegroundColor Gray
}

function Start-Scheduler {
    Write-Host ""
    Write-Host "=== Starting Scheduler ===" -ForegroundColor Cyan
    Write-Host "Press Ctrl+C to stop" -ForegroundColor Yellow
    while ($true) {
        $Now = Get-Date
        $StateDir = Join-Path $PSScriptRoot "..\..\data"
        New-Item $StateDir -ItemType Directory -Force | Out-Null
        foreach ($Task in $Tasks.GetEnumerator()) {
            $TaskId = $Task.Key
            $StatePath = Join-Path $StateDir ("task_state_" + $TaskId + ".json")
            $ShouldRun = $true
            if (Test-Path $StatePath) {
                $State = Get-Content $StatePath | ConvertFrom-Json
                if ($State.LastRun) {
                    $LastRunTime = [datetime]::Parse($State.LastRun)
                    $Elapsed = ($Now - $LastRunTime).TotalSeconds
                    if ($Elapsed -lt $Task.Value.Interval) { $ShouldRun = $false }
                }
            }
            if ($ShouldRun) { Run-Task $TaskId }
        }
        Write-Host ("[" + $Now.ToString("HH:mm:ss") + "] Waiting 300s...") -ForegroundColor DarkGray
        Start-Sleep -Seconds 300
    }
}

switch ($Action) {
    "status"  { Show-TaskStatus }
    "run-once" {
        if (-not $TaskName) { Write-Host "Usage: scheduler.ps1 run-once <task-id>"; exit 1 }
        Run-Task $TaskName
    }
    "start"   { Start-Scheduler }
    "install" {
        Write-Host "" -ForegroundColor Cyan
        Write-Host "=== Installing Windows Scheduled Tasks ===" -ForegroundColor Cyan
        Write-Host "[!] Requires Administrator privileges!" -ForegroundColor Yellow
        $PsPath = (Get-Command pwsh).Source
        $PanguHome = Join-Path $PSScriptRoot "..\.."
        $nextRun = (Get-Date).AddMinutes(15).ToString("HH:mm")
        foreach ($Task in $Tasks.GetEnumerator()) {
            $tId = $Task.Key
            $fullCmd = "`"$PsPath`" -NoProfile -ExecutionPolicy Bypass -File `"$PanguHome\scripts\tasks\scheduler.ps1`" run-once $tId"
            $result = schtasks /Create /TN "PanguAgent\$tId" /TR $fullCmd /SC ONCE /ST $nextRun /RL HIGHEST /F 2>&1
            if ($LASTEXITCODE -eq 0) {
                Write-Host ("  [OK] [" + $tId + "]") -ForegroundColor Green
            } else {
                Write-Host ("  [FAIL] [" + $tId + "] - Access denied. Run as Administrator.") -ForegroundColor Red
            }
        }
        Write-Host ""
        Write-Host "To verify: schtasks /query /TN `"PanguAgent\*`" /fo TABLE" -ForegroundColor Cyan
        Write-Host "Or use: .\install-scheduled-tasks.ps1 (run as Admin)" -ForegroundColor Cyan
    }
    "uninstall" {
        Write-Host "" -ForegroundColor Cyan
        Write-Host "=== Uninstalling Scheduled Tasks ===" -ForegroundColor Cyan
        foreach ($Task in $Tasks.GetEnumerator()) {
            $tId = $Task.Key
            schtasks /Delete /TN "PanguAgent\$tId" /F 2>&1 | Out-Null
            Write-Host ("  Removed: [" + $tId + "]") -ForegroundColor Yellow
        }
        Write-Host "`nAll tasks uninstalled." -ForegroundColor Cyan
    }
    default { Write-Host "Unknown action: $Action"; Write-Host "Valid: status, run-once, start, install, uninstall" }
}
