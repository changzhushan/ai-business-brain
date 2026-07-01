# PanguAgent Agent自动学习
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "agent-team-auto-learn.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Agent Auto-Learn Started ===" | Out-File $Log -Append
$DataDir = Join-Path $PSScriptRoot "..\..\data"
$TeamDir = Join-Path $DataDir "agent_team"
if (Test-Path $TeamDir) {
    foreach ($teamFile in (Get-ChildItem $TeamDir -Filter "*.json" -ErrorAction SilentlyContinue)) {
        $Team = Get-Content $teamFile.FullName | ConvertFrom-Json
        if ($Team.Performance) {
            $AvgScore = $Team.Performance.AverageScore
            if ($AvgScore -lt 70) {
                "[$Timestamp] Team $($Team.Name) score low ($AvgScore), triggering retraining" | Out-File $Log -Append
                $Team.NeedsRetrain = $true
            }
            else {
                $Team.NeedsRetrain = $false
            }
        }
        $Team | ConvertTo-Json -Depth 5 | Out-File $teamFile.FullName -Encoding UTF8 -Force
    }
} else {
    New-Item -ItemType Directory -Path $TeamDir -Force | Out-Null
    "[$Timestamp] Agent team dir created" | Out-File $Log -Append
}
$LearnLog = Join-Path $DataDir "learning_log.json"
$PrevLearn = @{}
if (Test-Path $LearnLog) { $PrevLearn = Get-Content $LearnLog | ConvertFrom-Json }
$PrevLearn.LastLearn = $Timestamp
$PrevLearn | ConvertTo-Json | Out-File $LearnLog -Encoding UTF8 -Force
"[$Timestamp] === Agent Auto-Learn Complete ===" | Out-File $Log -Append
Write-Host "Agent auto-learn complete. Retraining triggered for underperforming teams."
