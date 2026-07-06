# ============================================================
# 知识库完整性校验脚本
# 功能：检查链接有效性、重复标题、空文件、标签一致性
# 用法：verify-knowledge-base.ps1
# ============================================================

$ProjectRoot = $PSScriptRoot + "\.."
$NotesDir = Join-Path $ProjectRoot "notes"
$LogDir = Join-Path $ProjectRoot "logs"
$ReportDir = Join-Path $NotesDir "qa"
New-Item -ItemType Directory -Path $LogDir -Force | Out-Null
New-Item -ItemType Directory -Path $ReportDir -Force | Out-Null

$errors = @()
$warnings = @()
$stats = @{ totalFiles = 0; totalLines = 0; totalSize = 0; emptyFiles = 0; brokenLinks = 0; duplicateTitles = 0; orphanTags = 0 }

Write-Host "`n=== 知识库完整性校验 ===" -ForegroundColor Cyan
Write-Host "时间: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')`n" -ForegroundColor Gray

# 1. 检查文件完整性
Write-Host "📁 检查文件完整性..." -ForegroundColor Cyan
$allMdFiles = Get-ChildItem -Path $NotesDir -Filter "*.md" -Recurse -File -ErrorAction SilentlyContinue

foreach ($file in $allMdFiles) {
    $stats.totalFiles++
    $stats.totalSize += $file.Length
    
    $content = Get-Content $file.FullName -Raw -Encoding UTF8 -ErrorAction SilentlyContinue
    if (!$content) {
        $stats.emptyFiles++
        $warnings += "空文件: $($file.FullName.Replace($ProjectRoot + '\', ''))"
        Write-Host "  ⚠ 空文件: $($file.Name)" -ForegroundColor Yellow
        continue
    }
    
    $stats.totalLines += ($content -split "`n").Count
    
    # 检查内部链接
    $internalLinks = [regex]::Matches($content, '\[.*?\]\(.*?\.md\)')
    foreach ($link in $internalLinks) {
        $linkPath = $link.Value -match '\((.*?)\)' | ForEach-Object { $Matches[1] }
        if ($linkPath -and $linkPath -notmatch '^http') {
            $resolvedPath = Join-Path (Split-Path $file.FullName) $linkPath
            if (!(Test-Path $resolvedPath)) {
                $stats.brokenLinks++
                $errors += "损坏链接: $($file.Name) -> $linkPath"
            }
        }
    }
}

Write-Host "  文件: $($stats.totalFiles) | 空文件: $($stats.emptyFiles) | 总行数: $($stats.totalLines)" -ForegroundColor Gray

# 2. 检查重复标题
Write-Host "`n🔍 检查重复标题..." -ForegroundColor Cyan
$titleMap = @{}
foreach ($file in $allMdFiles) {
    $content = Get-Content $file.FullName -Raw -Encoding UTF8
    if ($content -match "^#\s+(.+)") {
        $title = $Matches[1].Trim()
        if ($titleMap.ContainsKey($title)) {
            $stats.duplicateTitles++
            $errors += "重复标题: '$title' 出现在 $($titleMap[$title]) 和 $($file.Name)"
            Write-Host "  ⚠ 重复: '$title'" -ForegroundColor Red
        } else {
            $titleMap[$title] = $file.Name
        }
    }
}

if ($stats.duplicateTitles -eq 0) {
    Write-Host "  ✅ 无重复标题" -ForegroundColor Green
}

# 3. 检查孤立标签
Write-Host "`n🏷 检查标签一致性..." -ForegroundColor Cyan
$allTags = @{}
foreach ($file in $allMdFiles) {
    $content = Get-Content $file.FullName -Raw -Encoding UTF8
    $tagMatches = [regex]::Matches($content, "#(\w[\w\-]*)")
    foreach ($m in $tagMatches) {
        $tag = $m.Groups[1].Value
        if ($tag -notin @("Markdown", "HTML", "CSS", "JSON", "YAML", "PowerShell", "Python", "Git", "Windows", "Linux", "Docker", "API", "Web", "AI", "Agent", "Cloud", "DevOps", "Finance", "Sales", "Strategy", "Research", "Tech", "Design", "QA", "Content", "Orchestrator", "Projects")) {
            if ($allTags.ContainsKey($tag)) { $allTags[$tag]++ } else { $allTags[$tag] = 1 }
        }
    }
}

# 检查只有1次使用的标签（可能是孤立的）
$orphanTags = @{}
foreach ($tag in $allTags.Keys) {
    if ($allTags[$tag] -le 1) {
        $orphanTags[$tag] = $allTags[$tag]
    }
}
$stats.orphanTags = $orphanTags.Count

if ($orphanTags.Count -gt 0) {
    Write-Host "  ⚠ 孤立标签 ($($orphanTags.Count)个):" -ForegroundColor Yellow
    $orphanTags.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 10 | ForEach-Object {
        Write-Host "    #$($_.Key) (出现$($_.Value)次)" -ForegroundColor Gray
    }
} else {
    Write-Host "  ✅ 标签使用正常" -ForegroundColor Green
}

# 4. 检查文件大小
Write-Host "`n📊 文件大小统计..." -ForegroundColor Cyan
$largeFiles = $allMdFiles | Where-Object { $_.Length -gt 50000 } | Sort-Object Length -Descending
if ($largeFiles.Count -gt 0) {
    Write-Host "  ⚠ 大文件 (>50KB):" -ForegroundColor Yellow
    foreach ($f in $largeFiles) {
        Write-Host "    $($f.Name) ($([math]::Round($f.Length/1024, 1)) KB)" -ForegroundColor Gray
    }
} else {
    Write-Host "  ✅ 无过大文件" -ForegroundColor Green
}

# 5. 生成报告
Write-Host "`n📋 生成校验报告..." -ForegroundColor Cyan
$report = @"
# 知识库完整性校验报告

> 校验时间: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
> 知识库路径: $NotesDir

---

## 统计概览

| 指标 | 数值 |
|------|------|
| 总文件数 | $($stats.totalFiles) |
| 总行数 | $($stats.totalLines) |
| 总大小 | $([math]::Round($stats.totalSize/1024, 1)) KB |
| 空文件 | $($stats.emptyFiles) |
| 损坏链接 | $($stats.brokenLinks) |
| 重复标题 | $($stats.duplicateTitles) |
| 孤立标签 | $($stats.orphanTags) |

---
"@

if ($errors.Count -gt 0) {
    $report += "`n## ❌ 错误列表`n"
    foreach ($e in $errors) { $report += "- $e`n" }
}

if ($warnings.Count -gt 0) {
    $report += "`n## ⚠ 警告列表`n"
    foreach ($w in $warnings) { $report += "- $w`n" }
}

$report += "`n---`n*本报告由 verify-knowledge-base.ps1 自动生成*"

$reportPath = Join-Path $ReportDir "verify-$(Get-Date -Format 'yyyyMMdd-HHmmss').md"
$report | Out-File -FilePath $reportPath -Encoding UTF8

# 输出总结
Write-Host "`n=== 校验结果 ===" -ForegroundColor Cyan
$totalIssues = $errors.Count + $warnings.Count
if ($totalIssues -eq 0) {
    Write-Host "✅ 知识库健康，无问题！" -ForegroundColor Green
} else {
    if ($errors.Count -gt 0) { Write-Host "❌ 错误: $($errors.Count)" -ForegroundColor Red }
    if ($warnings.Count -gt 0) { Write-Host "⚠ 警告: $($warnings.Count)" -ForegroundColor Yellow }
}

Write-Host "报告已保存: $reportPath" -ForegroundColor Gray
Write-Host "总耗时: $(Get-Date -Format 'HH:mm:ss')" -ForegroundColor Gray
