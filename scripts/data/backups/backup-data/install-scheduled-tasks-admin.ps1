# ============================================================
# 管理员权限安装脚本 - 知识库自动化定时任务
# 用法: 右键 → 以管理员身份运行
# ============================================================

Write-Host "`n=== 知识库自动化定时任务安装 ===" -ForegroundColor Cyan
Write-Host "请以管理员身份运行此脚本！`n" -ForegroundColor Yellow

# 检查管理员权限
$currentPrincipal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $currentPrincipal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Host "❌ 请以管理员身份运行！" -ForegroundColor Red
    Write-Host "右键 → '以管理员身份运行' PowerShell" -ForegroundColor Yellow
    Read-Host "按回车退出"
    exit 1
}

$scriptDir = "E:\Business woark\Ai business brain\scripts"
$projectDir = "E:\Business woark\Ai business brain"

# 1. 每日 06:00 知识库备份
$action1 = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-ExecutionPolicy Bypass -NoProfile -File `"$scriptDir\backup-knowledge-base.ps1`"" `
    -WorkingDirectory $scriptDir

$trigger1 = New-ScheduledTaskTrigger -Daily -At 6AM
$settings1 = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable

Register-ScheduledTask -TaskName "AI-Business-Brain-KBBackup" `
    -Action $action1 -Trigger $trigger1 -Settings $settings1 `
    -Description "每日 06:00 知识库定期备份" -Force -User "SYSTEM"

Write-Host "✅ 定时任务 1: 知识库备份 (每日 06:00)" -ForegroundColor Green

# 2. 每4小时 增量同步
$action2 = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-ExecutionPolicy Bypass -NoProfile -File `"$scriptDir\sync-knowledge-base.ps1`"" `
    -WorkingDirectory $scriptDir

$trigger2 = New-ScheduledTaskTrigger -Once -At (Get-Date -Hour 8 -Minute 0 -Second 0) `
    -RepetitionInterval (New-TimeSpan -Hours 4) `
    -RepetitionDuration (New-TimeSpan -Days 365)

Register-ScheduledTask -TaskName "AI-Business-Brain-KBSync" `
    -Action $action2 -Trigger $trigger2 -Settings $settings1 `
    -Description "每4小时 知识库增量同步" -Force -User "SYSTEM"

Write-Host "✅ 定时任务 2: 增量同步 (每4小时)" -ForegroundColor Green

# 3. 每周日 10:00 完整性校验
$action3 = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-ExecutionPolicy Bypass -NoProfile -File `"$scriptDir\verify-knowledge-base.ps1`"" `
    -WorkingDirectory $scriptDir

$trigger3 = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Sunday -At 10AM
$settings3 = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries

Register-ScheduledTask -TaskName "AI-Business-Brain-KBVerify" `
    -Action $action3 -Trigger $trigger3 -Settings $settings3 `
    -Description "每周日 10:00 知识库完整性校验" -Force -User "SYSTEM"

Write-Host "✅ 定时任务 3: 完整性校验 (每周日 10:00)" -ForegroundColor Green

# 4. 每周六 22:00 全量维护
$action4 = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-ExecutionPolicy Bypass -NoProfile -File `"$scriptDir\run-all.ps1`" -Mode all" `
    -WorkingDirectory $scriptDir

$trigger4 = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Saturday -At 10PM
$settings4 = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries

Register-ScheduledTask -TaskName "AI-Business-Brain-WeeklyFull" `
    -Action $action4 -Trigger $trigger4 -Settings $settings4 `
    -Description "每周六 22:00 全量维护" -Force -User "SYSTEM"

Write-Host "✅ 定时任务 4: 全量维护 (每周六 22:00)" -ForegroundColor Green

Write-Host "`n=== 所有定时任务注册完成 ===" -ForegroundColor Green
Write-Host "可通过 'taskschd.msc' 查看和管理" -ForegroundColor Gray
Write-Host "`n如需卸载，运行: Unregister-ScheduledTask -TaskName 'AI-Business-Brain-*' -Confirm:`$false" -ForegroundColor Gray
Read-Host "按回车退出"
