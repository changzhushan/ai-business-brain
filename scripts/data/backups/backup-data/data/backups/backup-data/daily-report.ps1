# ============================================================
# 每日工作日报脚本
# 自动生成项目进度日报
# 用法: daily-report.ps1 [-Date "2026-06-26"]
# ============================================================

param(
    [string]$Date = (Get-Date -Format 'yyyy-MM-dd')
)

$ProjectRoot = $PSScriptRoot + "\.."
$NotesDir = "$ProjectRoot\notes"
$ProjectsDir = "$NotesDir\projects"
$ReportsDir = "$NotesDir\reports"
New-Item -ItemType Directory -Path $ReportsDir -Force | Out-Null

Write-Host "`n=== 每日工作日报 ===" -ForegroundColor Cyan
Write-Host "日期: $Date`n" -ForegroundColor Gray

# 统计项目数量
$projectDirs = Get-ChildItem $ProjectsDir -Directory 2>$null
$projectCount = if ($projectDirs) { $projectDirs.Count } else { 0 }

# 统计笔记总数
$noteFiles = Get-ChildItem $NotesDir -Filter "*.md" -File -Recurse 2>$null
$noteCount = if ($noteFiles) { $noteFiles.Count } else { 0 }

# 统计脚本数量
$scriptFiles = Get-ChildItem "$ProjectRoot\scripts" -Filter "*.ps1" -File 2>$null
$scriptCount = if ($scriptFiles) { $scriptFiles.Count } else { 0 }

# 统计 Agent 数量
$agentFiles = Get-ChildItem "$ProjectRoot\.claude\agents" -Filter "*.md" -File 2>$null
$agentCount = if ($agentFiles) { $agentFiles.Count } else { 0 }

# 生成日报
$report = @"
# 📊 每日工作日报

> 日期: $Date
> 生成时间: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
> 系统: AI 商业大脑 v2.0

---

## 一、系统概览

| 指标 | 数值 |
|------|------|
| 进行中的项目 | $projectCount |
| 知识库笔记 | $noteCount |
| 自动化脚本 | $scriptCount |
| 子 Agent | $agentCount |

## 二、项目进度

"@

if ($projectDirs) {
    $report += "| 项目名称 | 状态 | 最近更新 |\n"
    $report += "|----------|------|----------|\n"
    
    foreach ($proj in $projectDirs) {
        $lastUpdate = $proj.LastWriteTime.ToString('yyyy-MM-dd')
        # 简单判断状态
        $status = "进行中"
        if (Test-Path "$proj\项目总结报告.md") {
            $status = "已完成"
        }
        
        $report += "| $($proj.Name) | $status | $lastUpdate |\n"
    }
} else {
    $report += "暂无进行中的项目\n"
}

$report += @"

## 三、知识库动态

- 新增笔记: $noteCount 篇
- 最后更新: $($noteFiles | Sort-Object LastWriteTime -Descending | Select-Object -First 1 | ForEach-Object { $_.LastWriteTime.ToString('yyyy-MM-dd HH:mm') })

## 四、自动化任务

| 任务 | 状态 |
|------|------|
| 知识库索引 | ✅ 已配置 |
| 技能更新检查 | ✅ 已配置 |
| 健康检查 | ✅ 已配置 |
| 代码审查 | ✅ 已配置 |

## 五、待办事项

- [ ] 检查是否有待处理的客户咨询
- [ ] 确认是否有项目需要推进
- [ ] 检查技能是否需要更新
- [ ]  Review 代码审查报告

---
*本报告由 daily-report.ps1 自动生成*
"@

# 保存日报
$reportPath = "$ReportsDir\daily-report-$Date.md"
$report | Set-Content -Path $reportPath -Encoding UTF8

Write-Host "日报已生成: $reportPath" -ForegroundColor Green
Write-Host "`n--- 日报预览 ---" -ForegroundColor Gray
Write-Host $report.Substring(0, [Math]::Min(500, $report.Length))
Write-Host "...`n" -ForegroundColor Gray
