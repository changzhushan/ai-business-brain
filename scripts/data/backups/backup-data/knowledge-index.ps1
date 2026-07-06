# Knowledge Base Auto-Index Script
# Scans notes/ directory, extracts titles/tags, builds searchable index

$notesDir = Join-Path $PSScriptRoot "..\notes"
$indexFile = Join-Path $PSScriptRoot "..\notes\_INDEX.md"

Write-Host "=== Knowledge Base Auto-Index ===" -ForegroundColor Cyan
Write-Host "Scanning: $notesDir`n" -ForegroundColor Gray

# Scan all markdown files
$files = Get-ChildItem $notesDir -Filter "*.md" -File
$results = @()

foreach ($file in $files) {
    $raw = Get-Content $file.FullName -Raw
    $title = ""
    $tags = @()
    
    # Extract title
    $titleMatch = [regex]::Match($raw, "^#\s+(.+)", "Multiline")
    if ($titleMatch.Success) { $title = $titleMatch.Groups[1].Value.Trim() }
    
    # Extract tags
    $tagMatches = [regex]::Matches($raw, "#(\w[\w\-]*)")
    foreach ($m in $tagMatches) {
        $tag = $m.Groups[1].Value
        if ($tag -notin @("Markdown", "HTML", "CSS", "JSON", "YAML")) {
            $tags += $tag
        }
    }
    $tags = $tags | Select-Object -Unique
    
    # Word count
    $words = ($raw -split '\s+').Where({ $_.Length -gt 0 }).Count
    
    $results += [PSCustomObject]@{
        Name = $file.Name
        Title = $title
        Tags = ($tags -join ", ")
        Size = "{0:N0}" -f $file.Length
        Words = $words
        Modified = $file.LastWriteTime.ToString("yyyy-MM-dd HH:mm")
    }
}

# Build index
$index = @"
# 知识库索引

> 自动生成于 $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")
> 共 $($results.Count) 篇笔记

---

## 按标题排序

| 文件名 | 标题 | 标签 | 字数 | 大小 | 修改时间 |
|--------|------|------|------|------|---------|
"@

foreach ($r in $results) {
    $index += "| [$(($r.Name).Replace(' ', '%20'))](./$(($r.Name).Replace(' ', '%20'))) | $($r.Title) | $($r.Tags) | $($r.Words) | $($r.Size) | $($r.Modified) |`n"
}

$index += @"

---

## 按标签分组

"@

# Group by tags
$tagGroups = @{}
foreach ($r in $results) {
    if ($r.Tags) {
        $r.Tags.Split(", ") | ForEach-Object {
            $tag = $_.Trim()
            if ($tagGroups.ContainsKey($tag)) {
                $tagGroups[$tag] += @($r.Name)
            } else {
                $tagGroups[$tag] = @($r.Name)
            }
        }
    }
}

foreach ($tag in ($tagGroups.Keys | Sort-Object)) {
    $index += "### #$tag`n"
    foreach ($name in $tagGroups[$tag]) {
        $index += "- $name`n"
    }
    $index += "`n"
}

$index += "---`n*此文件由 scripts/knowledge-index.ps1 自动生成，请勿手动编辑*"

# Write index
$index | Out-File -FilePath $indexFile -Encoding UTF8

# Print summary
Write-Host "索引已更新: $indexFile" -ForegroundColor Green
Write-Host "笔记总数: $($results.Count)" -ForegroundColor Green
Write-Host "标签数: $($tagGroups.Count)" -ForegroundColor Green
