# PanguAgent 知识库每周去重
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "kb-weekly-dedup.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === KB Weekly Dedup Started ===" | Out-File $Log -Append
$DocsDir = Join-Path $PSScriptRoot "..\..\docs"
$SeenHashes = @{}
$DupCount = 0
foreach ($f in (Get-ChildItem $DocsDir -Recurse -Include "*.md","*.txt" -ErrorAction SilentlyContinue)) {
    $Hash = Get-FileHash $f.FullName -Algorithm SHA256 -ErrorAction SilentlyContinue
    if ($Hash) {
        if ($SeenHashes.ContainsKey($Hash.Hash)) {
            "[$Timestamp] Duplicate: $($f.Name) (matches $seenHashes[$Hash.Hash])" | Out-File $Log -Append
            $DupCount++
        } else {
            $SeenHashes[$Hash.Hash] = $f.Name
        }
    }
}
"[$Timestamp] Found $DupCount duplicate files" | Out-File $Log -Append
"[$Timestamp] === KB Weekly Dedup Complete ===" | Out-File $Log -Append
Write-Host "KB weekly dedup complete. Found $DupCount duplicates."
