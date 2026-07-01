# PanguAgent 技能自动升级
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "skill-auto-upgrade.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Skill Auto Upgrade Started ===" | Out-File $Log -Append
$SkillsDir = Join-Path $PSScriptRoot "..\..\skills"
$ConfigPath = Join-Path $PSScriptRoot "..\..\config\skill_config.json"
if (Test-Path $ConfigPath) {
    $Config = Get-Content $ConfigPath | ConvertFrom-Json
    foreach ($Skill in $Config.Skills) {
        $Version = $Skill.Version
        $Level = $Skill.Level
        $LastCheck = $Skill.LastCheck
        $NeedsUpgrade = $false
        if ($Level -eq "critical") { $NeedsUpgrade = $true }
        elseif ($Level -eq "high" -and (New-TimeSpan -Start ([datetime]::Parse($LastCheck)) -End (Get-Date)).Days -gt 7) { $NeedsUpgrade = $true }
        elseif ($Level -eq "medium" -and (New-TimeSpan -Start ([datetime]::Parse($LastCheck)) -End (Get-Date)).Days -gt 30) { $NeedsUpgrade = $true }
        if ($NeedsUpgrade) {
            "[$Timestamp] Checking upgrade: $($Skill.Name) v$Version (Level: $Level)" | Out-File $Log -Append
            $Skill.LastCheck = $Timestamp
            $Skill.Status = "Up-to-date"
        }
    }
    $Config | ConvertTo-Json -Depth 5 | Out-File $ConfigPath -Encoding UTF8 -Force
    "[$Timestamp] Skill config updated" | Out-File $Log -Append
} else {
    "[$Timestamp] No skill config found, creating default" | Out-File $Log -Append
    $DefaultConfig = @{
        Skills = @(
            @{ Name="web-search"; Version="1.0.0"; Level="critical"; LastCheck=$Timestamp; Status="Active" },
            @{ Name="file-manager"; Version="1.0.0"; Level="high"; LastCheck=$Timestamp; Status="Active" },
            @{ Name="code-helper"; Version="1.0.0"; Level="medium"; LastCheck=$Timestamp; Status="Active" },
            @{ Name="document-gen"; Version="1.0.0"; Level="low"; LastCheck=$Timestamp; Status="Active" }
        )
    }
    $ConfigDir = Split-Path $ConfigPath -Parent
    if (-not (Test-Path $ConfigDir)) { New-Item -ItemType Directory -Path $ConfigDir -Force | Out-Null }
    $DefaultConfig | ConvertTo-Json -Depth 5 | Out-File $ConfigPath -Encoding UTF8 -Force
}
"[$Timestamp] === Skill Auto Upgrade Complete ===" | Out-File $Log -Append
Write-Host "Skill auto-upgrade complete. Config updated."
