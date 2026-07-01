# PanguAgent 技能知识库优化
param([string]$LogDir = "$PSScriptRoot\..\..\logs\tasks")
if (-not (Test-Path $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
$Log = Join-Path $LogDir "skill-knowledge-optimize.log"
$Timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$Timestamp] === Skill Knowledge Optimize Started ===" | Out-File $Log -Append
$SkillsDir = Join-Path $PSScriptRoot "..\..\skills"
$Optimized = 0
if (Test-Path $SkillsDir) {
    foreach ($skillDir in (Get-ChildItem $SkillsDir -Directory -ErrorAction SilentlyContinue)) {
        $SkillMd = Join-Path $skillDir.FullName "SKILL.md"
        if (Test-Path $SkillMd) {
            $Content = Get-Content $SkillMd -Raw
            $WordCount = ($Content -split '\s+').Count
            if ($WordCount -gt 5000) {
                $Summary = $Content.Substring(0, 2000) + "`n... [truncated]"
                $Summary | Out-File $SkillMd -Encoding UTF8
                "[$Timestamp] Truncated $($skillDir.Name) ($WordCount -> 2000 words)" | Out-File $Log -Append
                $Optimized++
            }
        }
    }
}
"[$Timestamp] Optimized $Optimized skill files" | Out-File $Log -Append
"[$Timestamp] === Skill Knowledge Optimize Complete ===" | Out-File $Log -Append
Write-Host "Skill knowledge optimization complete. Optimized $Optimized files."
