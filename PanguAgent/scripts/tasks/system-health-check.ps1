# PanguAgent 系统健康检查
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "system-health-check.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === System Health Check Started ===" | Out-File $Log -Append
$DiskC = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
$UsedGB = [math]::Round(($DiskC.Size - $DiskC.FreeSpace) / 1GB, 2)
$TotalGB = [math]::Round($DiskC.Size / 1GB, 2)
$PercentUsed = [math]::Round($UsedGB / $TotalGB * 100, 1)
$MemUsage = Get-CimInstance Win32_OperatingSystem
$FreeMemGB = [math]::Round($MemUsage.FreePhysicalMemory / 1MB, 2)
$TotalMemGB = [math]::Round($MemUsage.TotalVisibleMemorySize / 1MB, 2)
"[$Timestamp] Disk C: ${PercentUsed}% used ($UsedGB/$TotalGB GB)" | Out-File $Log -Append
"[$Timestamp] Memory: ${FreeMemGB}GB free / ${TotalMemGB}GB total" | Out-File $Log -Append
$Processes = Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 5
"[$Timestamp] Top 5 memory consumers:" | Out-File $Log -Append
foreach ($p in $Processes) {
    "  - $($p.ProcessName): $([math]::Round($p.WorkingSet64/1MB, 1)) MB" | Out-File $Log -Append
}
$PanguHome = Join-Path $PSScriptRoot "..\.."
$CrateCheck = Get-ChildItem $PanguHome -Filter "Cargo.toml" -ErrorAction SilentlyContinue
if ($CrateCheck) {
    "[$Timestamp] Project structure intact" | Out-File $Log -Append
} else {
    "[$Timestamp] WARNING: Project structure may be damaged" | Out-File $Log -Append
}
"[$Timestamp] === System Health Check Complete ===" | Out-File $Log -Append
Write-Host "System health check complete."
