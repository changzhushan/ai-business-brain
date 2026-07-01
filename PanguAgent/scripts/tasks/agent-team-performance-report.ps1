# PanguAgent Agent性能报告
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "agent-team-performance.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Performance Report Started ===" | Out-File $Log -Append
$DataDir = Join-Path $PSScriptRoot "..\..\data"
$TeamDir = Join-Path $DataDir "agent_team"
$ReportDir = Join-Path $PSScriptRoot "..\..\reports"
if (-not (Test-Path $ReportDir)) { New-Item -ItemType Directory -Path $ReportDir -Force | Out-Null }
$ReportFile = Join-Path $ReportDir "weekly_performance_$(Get-Date -Format yyyyMMdd).md"
"## PanguAgent Agent Team Weekly Performance Report" | Out-File $ReportFile -Encoding UTF8
"Generated: $Timestamp" | Out-File $ReportFile -Append -Encoding UTF8
"" | Out-File $ReportFile -Append -Encoding UTF8
"| Agent Team | Score | Tasks | Uptime |" | Out-File $ReportFile -Append -Encoding UTF8
"|---|---|---|---|" | Out-File $ReportFile -Append -Encoding UTF8
if (Test-Path $TeamDir) {
    foreach ($tf in (Get-ChildItem $TeamDir -Filter "*.json" -ErrorAction SilentlyContinue)) {
        $Team = Get-Content $tf.FullName | ConvertFrom-Json
        $Name = $Team.Name
        $Score = if ($Team.Performance) { $Team.Performance.AverageScore } else { "N/A" }
        $Tasks = if ($Team.Performance) { $Team.Performance.TasksCompleted } else { 0 }
        "| $Name | $Score | $Tasks | Active |" | Out-File $ReportFile -Append -Encoding UTF8
    }
} else {
    "| No teams found | N/A | 0 | N/A |" | Out-File $ReportFile -Append -Encoding UTF8
}
"[$Timestamp] Report saved to $ReportFile" | Out-File $Log -Append
"[$Timestamp] === Performance Report Complete ===" | Out-File $Log -Append
Write-Host "Performance report generated: $ReportFile"
