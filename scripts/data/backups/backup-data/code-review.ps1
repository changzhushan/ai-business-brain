# ============================================================
# 代码审查脚本
# 检查 Python 代码质量、规范、潜在问题
# 用法: code-review.ps1 -Path "项目目录"
# ============================================================

param(
    [Parameter(Mandatory=$true)]
    [string]$Path,
    
    [switch]$FixIssues  # 自动修复部分问题
)

$ProjectRoot = $PSScriptRoot + "\.."
$ReviewDir = "$ProjectRoot\notes\qa\reviews"
New-Item -ItemType Directory -Path $ReviewDir -Force | Out-Null

Write-Host "`n=== 代码审查 ===" -ForegroundColor Cyan
Write-Host "路径: $Path" -ForegroundColor Gray
Write-Host "日期: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')`n" -ForegroundColor Gray

$issues = @()
$passed = 0
$total = 0

# 检查 Python 文件
$pyFiles = Get-ChildItem $Path -Filter "*.py" -Recurse -File 2>$null

if ($pyFiles.Count -eq 0) {
    Write-Host "未找到 Python 文件" -ForegroundColor Yellow
    exit 0
}

Write-Host "找到 $($pyFiles.Count) 个 Python 文件`n" -ForegroundColor Green

foreach ($file in $pyFiles) {
    $content = Get-Content $file.FullName -Raw -Encoding UTF8
    $relPath = $file.FullName.Replace("$ProjectRoot\notes\", "")
    
    # 检查 1: 文件编码
    $total++
    if ($content -match "^#!/.*python") {
        $passed++
    } else {
        $issues += [PSCustomObject]@{
            File = $relPath
            Line = 1
            Type = "warning"
            Message = "缺少 shebang 声明"
        }
    }
    
    # 检查 2: 文件头注释
    $total++
    if ($content -match "^#.*==") {
        $passed++
    } else {
        $issues += [PSCustomObject]@{
            File = $relPath
            Line = 1
            Type = "info"
            Message = "缺少文件头注释"
        }
    }
    
    # 检查 3: 使用 print 而非 logging
    $total++
    $printLines = Select-String -Path $file.FullName -Pattern "^\s*print\s*\(" -AllMatches
    if ($printLines.Count -eq 0) {
        $passed++
    } else {
        $issues += [PSCustomObject]@{
            File = $relPath
            Line = $printLines[0].LineNumber
            Type = "error"
            Message = "使用 print 而非 logging"
        }
    }
    
    # 检查 4: 硬编码密码/API Key
    $total++
    if ($content -match "(password|api_key|secret)\s*=\s*['""][^'""\s]+['""]") {
        $issues += [PSCustomObject]@{
            File = $relPath
            Line = 0
            Type = "critical"
            Message = "发现硬编码敏感信息!"
        }
    } else {
        $passed++
    }
    
    # 检查 5: 缺少异常处理
    $total++
    if ($content -match "try:") {
        $passed++
    } else {
        $issues += [PSCustomObject]@{
            File = $relPath
            Line = 0
            Type = "warning"
            Message = "缺少异常处理"
        }
    }
}

# 输出结果
Write-Host "=== 审查结果 ===" -ForegroundColor Cyan
Write-Host "总检查项: $total | 通过: $passed | 问题: $($issues.Count)`n" -ForegroundColor $(if ($issues.Count -eq 0) {"Green"} else {"Yellow"})

if ($issues.Count -gt 0) {
    Write-Host "发现的问题:`n" -ForegroundColor Red
    $issues | Format-Table -Property File, Line, Type, Message -AutoSize
} else {
    Write-Host "✅ 未发现重大问题" -ForegroundColor Green
}

# 保存报告
$report = @"
# 代码审查报告

> 日期: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
> 路径: $Path
> 文件数: $($pyFiles.Count)
> 总检查项: $total
> 通过: $passed
> 问题: $($issues.Count)

---

## 问题列表
"@

if ($issues.Count -gt 0) {
    $report += "`n" + ($issues | ForEach-Object { "### $($_.File):$($_.Line)`n- [$($_.Type)] $($_.Message)`n" }) -join "`n"
} else {
    $report += "`n✅ 无问题"
}

$report | Set-Content "$ReviewDir\review-$(Get-Date -Format 'yyyyMMdd-HHmmss').md" -Encoding UTF8
Write-Host "`n报告已保存: $ReviewDir" -ForegroundColor Gray
