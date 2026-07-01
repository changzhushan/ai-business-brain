# PanguAgent 知识库索引更新
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "kb-index-update.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === KB Index Update Started ===" | Out-File $Log -Append
$DocsDir = Join-Path $PSScriptRoot "..\..\docs"
$IndexDir = Join-Path $PSScriptRoot "..\..\data\kb_index"
if (-not (Test-Path $IndexDir)) { New-Item -ItemType Directory -Path $IndexDir -Force | Out-Null }
$DocFiles = Get-ChildItem $DocsDir -Recurse -Include "*.md","*.txt","*.json" -ErrorAction SilentlyContinue
$IndexCount = 0
foreach ($doc in $DocFiles) {
    $Content = Get-Content $doc.FullName -Raw -ErrorAction SilentlyContinue
    if ($Content) {
        $IndexFile = Join-Path $IndexDir "$($doc.BaseName)_index.json"
        $IndexObj = @{
            Path = $doc.FullName
            Size = $doc.Length
            Words = ($Content -split '\s+').Count
            LastModified = $doc.LastWriteTime.ToString("yyyy-MM-ddTHH:mm:ss")
            Preview = $Content.Substring(0, [Math]::Min(500, $Content.Length))
        }
        $IndexObj | ConvertTo-Json | Out-File $IndexFile -Encoding UTF8 -Force
        $IndexCount++
    }
}
"[$Timestamp] Indexed $IndexCount documents" | Out-File $Log -Append
"[$Timestamp] === KB Index Update Complete ===" | Out-File $Log -Append
Write-Host "KB index update complete. Indexed $IndexCount documents."
