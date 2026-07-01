# PanguAgent 知识库每日维护
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "kb-daily-maintenance.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === KB Daily Maintenance Started ===" | Out-File $Log -Append
$DataDir = Join-Path $PSScriptRoot "..\..\data"
$EmbeddingDir = Join-Path $DataDir "embeddings"
if (Test-Path $EmbeddingDir) {
    $EmbedCount = (Get-ChildItem $EmbeddingDir -ErrorAction SilentlyContinue | Measure-Object).Count
    "[$Timestamp] Embedding vectors: $EmbedCount" | Out-File $Log -Append
}
$ChunksDir = Join-Path $DataDir "chunks"
if (Test-Path $ChunksDir) {
    $ChunkCount = (Get-ChildItem $ChunksDir -ErrorAction SilentlyContinue | Measure-Object).Count
    "[$Timestamp] Chunks stored: $ChunkCount" | Out-File $Log -Append
}
$CacheDir = Join-Path $PSScriptRoot "..\..\cache"
if (Test-Path $CacheDir) {
    $CacheSize = (Get-ChildItem $CacheDir -Recurse -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
    "[$Timestamp] Cache size: $([math]::Round($CacheSize / 1MB, 2)) MB" | Out-File $Log -Append
    if ($CacheSize / 1MB -gt 500) {
        Get-ChildItem $CacheDir -Recurse | Sort-Object LastWriteTime | Select-Object -First [Math]::Max(0, (Get-ChildItem $CacheDir -Recurse | Measure-Object).Count - 50) | Remove-Item -Force
        "[$Timestamp] Trimmed old cache files" | Out-File $Log -Append
    }
}
"[$Timestamp] === KB Daily Maintenance Complete ===" | Out-File $Log -Append
Write-Host "KB daily maintenance complete."
