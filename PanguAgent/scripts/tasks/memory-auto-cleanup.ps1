# PanguAgent 记忆自动清理
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "memory-auto-cleanup.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Auto Cleanup Started ===" | Out-File $Log -Append
$DataDir = Join-Path $PSScriptRoot "..\..\data"
$StaleThreshold = (Get-Date).AddDays(-7)
$CleanupCount = 0
foreach ($f in (Get-ChildItem $DataDir -Filter "*.json" -ErrorAction SilentlyContinue)) {
    if ($f.LastWriteTime -lt $StaleThreshold -and $f.Name -notmatch "^task_state_") {
        $f.Delete()
        "[$Timestamp] Deleted stale: $($f.Name)" | Out-File $Log -Append
        $CleanupCount++
    }
}
"[$Timestamp] Cleaned up $CleanupCount stale files" | Out-File $Log -Append
"[$Timestamp] === Auto Cleanup Complete ===" | Out-File $Log -Append
Write-Host "Auto cleanup complete. Removed $CleanupCount stale files."
