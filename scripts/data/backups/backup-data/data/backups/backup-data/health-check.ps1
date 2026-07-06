# ============================================================
# 健康检查脚本
# 检查系统环境、依赖、目录完整性
# ============================================================

param(
    [switch]$JsonOutput  # JSON 格式输出
)

$ProjectRoot = $PSScriptRoot + "\.."
$Results = @{}
$OverallStatus = "pass"

# 检查 Python
try {
    $pythonVer = python --version 2>&1
    $Results.Python = @{ Status = "ok"; Version = $pythonVer }
} catch {
    $Results.Python = @{ Status = "warn"; Version = "未找到" }
    $OverallStatus = "warn"
}

# 检查 Node.js
try {
    $nodeVer = node --version 2>&1
    $Results.Node = @{ Status = "ok"; Version = $nodeVer }
} catch {
    $Results.Node = @{ Status = "warn"; Version = "未找到" }
    $OverallStatus = "warn"
}

# 检查 Git
try {
    $gitVer = git --version 2>&1
    $Results.Git = @{ Status = "ok"; Version = $gitVer }
} catch {
    $Results.Git = @{ Status = "warn"; Version = "未找到" }
    $OverallStatus = "warn"
}

# 检查关键目录
$Dirs = @{
    "notes" = "$ProjectRoot\notes"
    "scripts" = "$ProjectRoot\scripts"
    "agents" = "$ProjectRoot\.claude\agents"
    "skills" = "C:\Users\Administrator\.agents\skills"
}

foreach ($name in $Dirs.Keys) {
    if (Test-Path $Dirs[$name]) {
        $Results[$name] = @{ Status = "ok"; Path = $Dirs[$name] }
    } else {
        $Results[$name] = @{ Status = "missing"; Path = $Dirs[$name] }
        $OverallStatus = "fail"
    }
}

# 检查笔记数量
$noteCount = 0
if (Test-Path "$ProjectRoot\notes\*.md") {
    $noteCount = (Get-ChildItem "$ProjectRoot\notes\*.md" -File).Count
}
$Results.Notes = @{ Status = "ok"; Count = $noteCount }

# 检查 Agent 数量
$agentCount = 0
if (Test-Path "$ProjectRoot\.claude\agents\*.md") {
    $agentCount = (Get-ChildItem "$ProjectRoot\.claude\agents\*.md" -File).Count
}
$Results.Agents = @{ Status = "ok"; Count = $agentCount }

# 输出
if ($JsonOutput) {
    $Results | ConvertTo-Json -Depth 5
} else {
    Write-Host "`n=== 系统健康检查 ===" -ForegroundColor Cyan
    Write-Host "日期: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')`n"
    
    foreach ($name in $Results.Keys) {
        $r = $Results[$name]
        $icon = switch ($r.Status) {
            "ok" { "[OK]" }
            "warn" { "[!!]" }
            "missing" { "[XX]" }
            default { "[?]" }
        }
        $color = switch ($r.Status) {
            "ok" { "Green" }
            "warn" { "Yellow" }
            "missing" { "Red" }
            default { "Gray" }
        }
        
        $detail = ""
        if ($r.Version) { $detail = " v$r.Version" }
        if ($r.Count) { $detail = " ($r.Count)" }
        if ($r.Path) { $detail = " -> $($r.Path)" }
        
        Write-Host "$icon $name$detail" -ForegroundColor $color
    }
    
    Write-Host "`n总体状态: " -NoNewline
    Write-Host $OverallStatus.ToUpper() -ForegroundColor $(switch ($OverallStatus) { "ok" {"Green"} "warn" {"Yellow"} default {"Red"} })
}
