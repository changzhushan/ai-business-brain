# ============================================================
# 知识库搜索增强脚本
# 支持全文搜索、标签过滤、日期范围、内容类型
# ============================================================

param(
    [string]$Query = "",
    [string]$Tag = "",
    [string]$Type = "",  # strategy/sales/finance/tech/content/design/research/qa
    [datetime]$From = [datetime]::MinValue,
    [datetime]$To = [datetime]::MaxValue,
    [switch]$CaseSensitive,
    [int]$MaxResults = 20
)

$ProjectRoot = $PSScriptRoot + "\.."
$NotesDir = "$ProjectRoot\notes"

if (-not (Test-Path $NotesDir)) {
    Write-Host "错误: notes 目录不存在" -ForegroundColor Red
    exit 1
}

Write-Host "`n=== 知识库搜索 ===" -ForegroundColor Cyan
Write-Host "查询: '$Query' | 标签: '$Tag' | 类型: '$Type' | 时间: $($From.ToString('yyyy-MM-dd')) ~ $($To.ToString('yyyy-MM-dd'))`n" -ForegroundColor Gray

$results = @()

# 获取所有 markdown 文件
$files = Get-ChildItem $NotesDir -Filter "*.md" -Recurse -File

foreach ($file in $files) {
    $content = Get-Content $file.FullName -Raw -Encoding UTF8
    $relPath = $file.FullName.Replace("$ProjectRoot\notes\", "")
    
    # 类型过滤
    if ($Type -and $relPath -notmatch "\\$Type\\") {
        continue
    }
    
    # 标签过滤
    if ($Tag -and $content -notmatch "#$Tag") {
        continue
    }
    
    # 搜索查询
    $matched = $false
    $matchFields = @()
    
    if ($Query) {
        $flags = if ($CaseSensitive) { "SimpleMatch" } else { "IgnoreCase" }
        
        # 搜索标题
        if ($content -match "^#\s+(.+)" -and $matches[1] -imatch [regex]::Escape($Query)) {
            $matched = $true
            $matchFields += "标题"
        }
        
        # 搜索正文
        if ($content -imatch [regex]::Escape($Query)) {
            $matched = $true
            $matchFields += "内容"
        }
    } else {
        $matched = $true
        $matchFields += "全部"
    }
    
    if ($matched) {
        # 提取元数据
        $title = ""
        if ($content -match "^#\s+(.+)") { $title = $matches[1] }
        
        $tags = @()
        $tagMatches = [regex]::Matches($content, "#(\w[\w\-]*)")
        foreach ($m in $tagMatches) {
            $tag = $m.Groups[1].Value
            if ($tag -notin @("Markdown", "HTML", "CSS", "JSON", "YAML")) {
                $tags += $tag
            }
        }
        $tags = $tags | Select-Object -Unique
        
        $dateStr = $file.LastWriteTime.ToString("yyyy-MM-dd")
        $dateObj = [datetime]::ParseExact($dateStr, "yyyy-MM-dd", $null)
        
        if ($dateObj -ge $From -and $dateObj -le $To) {
            $results += [PSCustomObject]@{
                Title = $title
                Path = $relPath
                Tags = ($tags -join ", ")
                Date = $dateStr
                Match = ($matchFields -join "/")
                Size = "{0:N0}" -f $file.Length
            }
        }
    }
    
    if ($results.Count -ge $MaxResults) { break }
}

# 输出结果
if ($results.Count -eq 0) {
    Write-Host "未找到匹配的结果" -ForegroundColor Yellow
} else {
    Write-Host "找到 $($results.Count) 个结果:`n" -ForegroundColor Green
    $results | Format-Table -Property Title, Path, Tags, Date, Size -AutoSize
    
    Write-Host "`n详细信息:" -ForegroundColor Gray
    foreach ($r in $results) {
        Write-Host "  📄 $($r.Title)" -ForegroundColor White
        Write-Host "     路径: $($r.Path)" -ForegroundColor Gray
        Write-Host "     标签: $($r.Tags) | 日期: $($r.Date)" -ForegroundColor Gray
        Write-Host ""
    }
}

Write-Host "搜索完成: $($results.Count) 个结果 | 耗时: $(Get-Date -Format 'HH:mm:ss')" -ForegroundColor Cyan
