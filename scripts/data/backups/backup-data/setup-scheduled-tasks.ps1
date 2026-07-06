# ============================================================
# 定时任务配置脚本
# 设置每日自动运行：健康检查、更新检测、日报生成
# ============================================================

Write-Host "`n=== 配置定时任务 ===" -ForegroundColor Cyan

$scriptDir = $PSScriptRoot
$projectDir = $scriptDir + "\.."

# 1. 每日 09:00 健康检查 + 索引重建
$action1 = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-ExecutionPolicy Bypass -File `"$scriptDir\run-all.ps1`" -Mode all -Quiet" `
    -WorkingDirectory $projectDir

$trigger1 = New-ScheduledTaskTrigger -Daily -At 9AM
$settings1 = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries

Register-ScheduledTask -TaskName "AI-Business-Brain-HealthCheck" `
    -Action $action1 -Trigger $trigger1 -Settings $settings1 `
    -Description "每日 09:00 执行健康检查和索引重建" -Force

Write-Host "✅ 定时任务 1: 健康检查 (每日 09:00)" -ForegroundColor Green

# 2. 每日 18:00 生成日报
$action2 = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-ExecutionPolicy Bypass -File `"$scriptDir\daily-report.ps1`"" `
    -WorkingDirectory $projectDir

$trigger2 = New-ScheduledTaskTrigger -Daily -At 6PM
$settings2 = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries

Register-ScheduledTask -TaskName "AI-Business-Brain-DailyReport" `
    -Action $action2 -Trigger $trigger2 -Settings $settings2 `
    -Description "每日 18:00 生成工作日报" -Force

Write-Host "✅ 定时任务 2: 日报生成 (每日 18:00)" -ForegroundColor Green

# 3. 每周日 10:00 技能更新检查
$action3 = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-ExecutionPolicy Bypass -File `"$scriptDir\skill-auto-update-checker.ps1`"" `
    -WorkingDirectory $projectDir

$trigger3 = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Sunday -At 10AM
$settings3 = New-ScheduledTaskSettingsSet

Register-ScheduledTask -TaskName "AI-Business-Brain-SkillUpdate" `
    -Action $action3 -Trigger $trigger3 -Settings $settings3 `
    -Description "每周日 10:00 检查技能更新" -Force

Write-Host "✅ 定时任务 3: 技能更新 (每周日 10:00)" -ForegroundColor Green

Write-Host "`n=== 定时任务配置完成 ===" -ForegroundColor Cyan
Write-Host "可通过 'taskschd.msc' 查看和管理" -ForegroundColor Gray
