# Skill Auto-Update Checker
# Checks all installed skills for updates and reports status

$skillsDir = "C:\Users\Administrator\.agents\skills"
$outputFile = Join-Path $PSScriptRoot "..\notes\技能更新状态-$(Get-Date -Format 'yyyyMMdd').md"

Write-Host "=== Skill Auto-Update Checker ===" -ForegroundColor Cyan

$report = "# 技能更新状态报告`n"
$report += "> 自动生成于 $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')`n"
$report += "---`n"
$report += "| 技能名称 | 状态 | 最近更新 |`n"
$report += "|----------|------|----------|`n"

$count = 0
$hasUpdates = $false

if (Test-Path $skillsDir) {
    Get-ChildItem $skillsDir -Directory | ForEach-Object {
        $count++
        $skillName = $_.Name
        $skillPath = $_.FullName
        
        # Check if it's a git repo
        $gitDir = Join-Path $skillPath ".git"
        $lastUpdate = "未知"
        $status = "需要检查"
        
        if (Test-Path $gitDir) {
            try {
                $env:GIT_LFS_SKIP_SMUDGE = "1"
                $lastCommit = git -C $skillPath log -1 --format="%ci" 2>&1
                $lastUpdate = $lastCommit.Trim()
                $env:GIT_LFS_SKIP_SMUDGE = ""
                
                # Check for updates
                $fetchResult = git -C $skillPath fetch origin --dry-run 2>&1
                if ($fetchResult -match "From") {
                    $status = "有新版本"
                    $hasUpdates = $true
                } else {
                    $status = "已是最新"
                }
            } catch {
                $status = "检查失败"
            }
        } else {
            $status = "非 git 仓库"
            $lastUpdate = "N/A"
        }
        
        $report += "| $skillName | $status | $lastUpdate |`n"
    }
}

$report += "---`n"
$report += "`n**总计**: $count 个技能"
if ($hasUpdates) {
    $report += "`n**发现更新**: 运行 \`npx skills update\` 进行批量更新"
} else {
    $report += "`n**状态**: 所有技能均为最新版本"
}

# Write report
$report | Out-File -FilePath $outputFile -Encoding UTF8

# Also update the knowledge base index
& "$PSScriptRoot\knowledge-index.ps1"

Write-Host "`n报告已保存: $outputFile" -ForegroundColor Green
Write-Host "共检查 $count 个技能" -ForegroundColor Green
if ($hasUpdates) { Write-Host "发现有待更新的技能！" -ForegroundColor Yellow }
