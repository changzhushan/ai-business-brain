# Skill Auto-Search and Install Script
# Searches multiple platforms and installs new skills with deduplication

param(
    [string]$Query = "",
    [switch]$ScanAll,
    [switch]$DryRun
)

$skillsDir = "C:\Users\Administrator\.agents\skills"
$logFile = Join-Path $PSScriptRoot "..\notes\技能安装记录\每日安装记录-$(Get-Date -Format 'yyyy-MM-dd').md"

Write-Host "=== Skill Auto-Search & Install ===" -ForegroundColor Cyan

# Get installed skill names for dedup
$installed = @{}
if (Test-Path $skillsDir) {
    Get-ChildItem $skillsDir -Directory | ForEach-Object {
        $installed[$_.Name.ToLower()] = $_.FullName
    }
}

Write-Host "已安装技能: $($installed.Count) 个`n" -ForegroundColor Gray

# Search function
function Search-Skills {
    param([string]$Platform, [string]$Query)
    
    Write-Host "[搜索] $Platform - '$Query'" -ForegroundColor Yellow
    
    # Use npx skills find for Skills.sh
    if ($Platform -eq "skills.sh") {
        try {
            $result = npx skills find $Query 2>&1
            Write-Host $result
        } catch {
            Write-Host "搜索失败: $_" -ForegroundColor Red
        }
    }
}

# Install function with dedup
function Install-Skill {
    param([string]$Repo, [string]$SkillName)
    
    $key = $SkillName.ToLower()
    if ($installed.ContainsKey($key)) {
        Write-Host "跳过 (已安装): $SkillName" -ForegroundColor Gray
        return
    }
    
    if ($DryRun) {
        Write-Host "[dry-run] 将安装: $Repo -> $SkillName" -ForegroundColor Green
        return
    }
    
    try {
        git clone --depth 1 --single-branch "https://github.com/$Repo.git" (Join-Path $skillsDir $SkillName) 2>&1 | Out-Null
        if (LASTEXITCODE -eq 0) {
            Write-Host "安装成功: $SkillName" -ForegroundColor Green
            $installed[$key] = Join-Path $skillsDir $SkillName
        } else {
            Write-Host "安装失败: $SkillName" -ForegroundColor Red
        }
    } catch {
        Write-Host "安装出错: $_" -ForegroundColor Red
    }
}

# Main execution
if ($ScanAll) {
    # Scan all platforms with common queries
    $queries = @("agent", "coding", "web", "data", "writing", "design", "devops", "testing")
    foreach ($q in $queries) {
        Search-Skills "skills.sh" $q
    }
} elseif ($Query) {
    Search-Skills "skills.sh" $Query
} else {
    Write-Host "用法:" -ForegroundColor Cyan
    Write-Host "  .\skill-auto-install.ps1 -Query '关键词'" -ForegroundColor White
    Write-Host "  .\skill-auto-install.ps1 -ScanAll" -ForegroundColor White
    Write-Host "  .\skill-auto-install.ps1 -Query '关键词' -DryRun" -ForegroundColor White
}
