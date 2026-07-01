# PanguAgent 技能自动分级
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "skill-auto-adjust.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Skill Auto Adjust Started ===" | Out-File $Log -Append
$ConfigPath = Join-Path $PSScriptRoot "..\..\config\skill_config.json"
if (Test-Path $ConfigPath) {
    $Config = Get-Content $ConfigPath | ConvertFrom-Json
    $UsageDir = Join-Path $PSScriptRoot "..\..\data\skill_usage"
    if (Test-Path $UsageDir) {
        foreach ($Skill in $Config.Skills) {
            $UsageFile = Join-Path $UsageDir "$($Skill.Name)_usage.json"
            if (Test-Path $UsageFile) {
                $Usage = Get-Content $UsageFile | ConvertFrom-Json
                $Calls = $Usage.TotalCalls
                $SuccessRate = $Usage.SuccessRate
                if ($SuccessRate -gt 95 -and $Calls -gt 1000) { $Skill.Level = "critical" }
                elseif ($SuccessRate -gt 85 -and $Calls -gt 500) { $Skill.Level = "high" }
                elseif ($Calls -lt 10) { $Skill.Level = "low" }
                "[$Timestamp] $($Skill.Name): calls=$Calls, rate=${SuccessRate}%, level=$($Skill.Level)" | Out-File $Log -Append
            }
        }
    }
    $Config | ConvertTo-Json -Depth 5 | Out-File $ConfigPath -Encoding UTF8 -Force
}
"[$Timestamp] === Skill Auto Adjust Complete ===" | Out-File $Log -Append
Write-Host "Skill auto-adjust complete. Levels recalculated."
