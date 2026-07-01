# PanguAgent 系统备份
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "system-backup.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === System Backup Started ===" | Out-File $Log -Append
$PanguHome = Join-Path $PSScriptRoot "..\.."
$BackupDir = Join-Path $PSScriptRoot "..\..\backups"
if (-not (Test-Path $BackupDir)) { New-Item -ItemType Directory -Path $BackupDir -Force | Out-Null }
$BackupName = "pangu_backup_$(Get-Date -Format yyyyMMdd_HHmmss)"
$BackupPath = Join-Path $BackupDir $BackupName
Copy-Item (Join-Path $PanguHome "packages") -Destination $BackupPath -Recurse -Force -ErrorAction SilentlyContinue
Copy-Item (Join-Path $PanguHome "config") -Destination (Join-Path $BackupPath "config") -Recurse -Force -ErrorAction SilentlyContinue
Copy-Item (Join-Path $PanguHome "scripts") -Destination (Join-Path $BackupPath "scripts") -Recurse -Force -ErrorAction SilentlyContinue
Copy-Item (Join-Path $PanguHome "skills") -Destination (Join-Path $BackupPath "skills") -Recurse -Force -ErrorAction SilentlyContinue
Copy-Item (Join-Path $PanguHome "docs") -Destination (Join-Path $BackupPath "docs") -Recurse -Force -ErrorAction SilentlyContinue
$BackupSize = (Get-ChildItem $BackupPath -Recurse -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
"[$Timestamp] Backup created: $BackupPath ($([math]::Round($BackupSize / 1MB, 2)) MB)" | Out-File $Log -Append
# Clean old backups (keep last 5)
$Backups = Get-ChildItem $BackupDir -Directory | Sort-Object Name
if ($Backups.Count -gt 5) {
    $ToRemove = $Backups[0..($Backups.Count - 6)]
    foreach ($b in $ToRemove) {
        Remove-Item $b.FullName -Recurse -Force
        "[$Timestamp] Removed old backup: $($b.Name)" | Out-File $Log -Append
    }
}
"[$Timestamp] === System Backup Complete ===" | Out-File $Log -Append
Write-Host "System backup complete: $BackupPath"
