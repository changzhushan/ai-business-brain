# PanguAgent 记忆每周回顾
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "memory-weekly-review.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Weekly Memory Review Started ===" | Out-File $Log -Append
$DataDir = Join-Path $PSScriptRoot "..\..\data"
$ExperienceFiles = Get-ChildItem $DataDir -Filter "experience_*" -ErrorAction SilentlyContinue
$Count = ($ExperienceFiles | Measure-Object).Count
"[$Timestamp] Experience memories found: $Count" | Out-File $Log -Append
if ($Count -gt 0) {
    $TotalSize = (Get-ChildItem $ExperienceFiles | Measure-Object Length -Sum).Sum
    $MaxSizeMB = 50
    if ($TotalSize / 1MB -gt $MaxSizeMB) {
        $Sorted = $ExperienceFiles | Sort-Object LastWriteTime
        $ToRemove = $Sorted[0..([Math]::Max(0, $Sorted.Count - 5))]
        foreach ($r in $ToRemove) {
            Remove-Item $r.FullName -Force
            "[$Timestamp] Pruned old experience: $($r.Name)" | Out-File $Log -Append
        }
    }
}
$SemanticFiles = Get-ChildItem $DataDir -Filter "semantic_*" -ErrorAction SilentlyContinue
"[$Timestamp] Semantic memories: $(($SemanticFiles | Measure-Object).Count)" | Out-File $Log -Append
"[$Timestamp] === Weekly Memory Review Complete ===" | Out-File $Log -Append
Write-Host "Weekly memory review complete. Pruned experience memory if over $MaxSizeMB MB."
