# PanguAgent 记忆每日回顾
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "memory-daily-review.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Memory Daily Review Started ===" | Out-File $Log -Append
$DataDir = Join-Path $PSScriptRoot "..\..\data"
$MemoryFiles = Get-ChildItem $DataDir -Filter "short_term_*" -ErrorAction SilentlyContinue
$Count = ($MemoryFiles | Measure-Object).Count
"[$Timestamp] Found $Count short-term memory files" | Out-File $Log -Append
if ($Count -gt 0) {
    foreach ($f in $MemoryFiles) {
        $Age = (Get-Date) - (Get-Item $f).LastWriteTime
        if ($Age.TotalHours -gt 24) {
            $CompactPath = Join-Path $DataDir "compact_$($f.Name)"
            Get-Content $f.FullName | ConvertTo-Json | Out-File $CompactPath -Encoding UTF8
            "[$Timestamp] Compact: $($f.Name)" | Out-File $Log -Append
        }
    }
}
$LongTerm = Get-ChildItem $DataDir -Filter "long_term_*" -ErrorAction SilentlyContinue
"[$Timestamp] Long-term memories: $(($LongTerm | Measure-Object).Count)" | Out-File $Log -Append
"[$Timestamp] === Memory Daily Review Complete ===" | Out-File $Log -Append
Write-Host "Memory daily review complete. Checked $($Count) short-term files."
