# ============================================================
# AI 商业大脑 — 一键启动脚本
# 功能：启动所有定时任务、重建索引、检查更新
# 作者：devops-tool Agent
# 日期：2026-06-26
# ============================================================

param(
    [string]$Mode = "all",  # all / index / update / check
    [switch]$Quiet          # 静默模式（用于定时任务）
)

$ErrorActionPreference = "Stop"
$ProjectRoot = $PSScriptRoot + "\.."
$NotesDir = "$ProjectRoot\notes"
$ScriptsDir = $PSScriptRoot

# 颜色配置
$ColorInfo = "Cyan"
$ColorSuccess = "Green"
$ColorWarn = "Yellow"
$ColorError = "Red"

function Log-Info($msg) {
    if (-not $Quiet) { Write-Host "[INFO] $msg" -ForegroundColor $ColorInfo }
}

function Log-Success($msg) {
    if (-not $Quiet) { Write-Host "[OK]   $msg" -ForegroundColor $ColorSuccess }
}

function Log-Warn($msg) {
    if (-not $Quiet) { Write-Host "[WARN] $msg" -ForegroundColor $ColorWarn }
}

function Log-Error($msg) {
    Write-Host "[ERROR] $msg" -ForegroundColor $ColorError
}

# 开始计时
$startTime = Get-Date
Log-Info "=" * 50
Log-Info "AI 商业大脑 — 一键启动"
Log-Info "模式: $Mode"
Log-Info "时间: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
Log-Info "=" * 50

try {
    switch ($Mode.ToLower()) {
        "index" {
            # 仅重建索引
            Log-Info "重建知识库索引..."
            & "$ScriptsDir\knowledge-index.ps1"
            Log-Success "索引重建完成"
        }
        
        "update" {
            # 仅检查更新
            Log-Info "检查技能更新..."
            & "$ScriptsDir\skill-auto-update-checker.ps1"
            Log-Success "更新检查完成"
        }
        
        "check" {
            # 仅健康检查
            Log-Info "执行健康检查..."
            
            $checks = @()
            
            # 检查 Python
            $python = Get-Command python -ErrorAction SilentlyContinue
            if ($python) {
                $checks += "Python: $($python.Source)"
                Log-Success "Python 正常: $($python.Source)"
            } else {
                $checks += "Python: 未找到"
                Log-Warn "Python 未找到"
            }
            
            # 检查 Node.js
            $node = Get-Command node -ErrorAction SilentlyContinue
            if ($node) {
                $checks += "Node.js: $($node.Version)"
                Log-Success "Node.js 正常: $($node.Version)"
            } else {
                $checks += "Node.js: 未找到"
                Log-Warn "Node.js 未找到"
            }
            
            # 检查 Git
            $git = Get-Command git -ErrorAction SilentlyContinue
            if ($git) {
                $checks += "Git: $($git.Version)"
                Log-Success "Git 正常"
            } else {
                $checks += "Git: 未找到"
                Log-Warn "Git 未找到"
            }
            
            # 检查 notes 目录
            if (Test-Path $NotesDir) {
                $noteCount = (Get-ChildItem $NotesDir -Filter "*.md" -File).Count
                $checks += "笔记文件: $noteCount 个"
                Log-Success "笔记文件: $noteCount 个"
            } else {
                $checks += "笔记目录: 不存在"
                Log-Error "笔记目录不存在!"
            }
            
            # 检查 agents 目录
            $agentsDir = "$ProjectRoot\.claude\agents"
            if (Test-Path $agentsDir) {
                $agentCount = (Get-ChildItem $agentsDir -Filter "*.md" -File).Count
                $checks += "子 Agent: $agentCount 个"
                Log-Success "子 Agent: $agentCount 个"
            } else {
                $checks += "Agent 目录: 不存在"
                Log-Error "Agent 目录不存在!"
            }
            
            Log-Info "健康检查完成"
        }
        
        "all" {
            # 全部执行
            Log-Info "1/3 重建知识库索引..."
            & "$ScriptsDir\knowledge-index.ps1"
            Log-Success "索引重建完成"
            
            Log-Info "2/3 检查技能更新..."
            & "$ScriptsDir\skill-auto-update-checker.ps1"
            Log-Success "更新检查完成"
            
            Log-Info "3/3 执行健康检查..."
            & "$ScriptsDir\health-check.ps1"
            Log-Success "健康检查完成"
            
            Log-Success "全部任务完成！"
        }
    }
    
    $elapsed = ((Get-Date) - $startTime).TotalSeconds
    Log-Info "总耗时: ${elapsed:.1f} 秒"
    
} catch {
    Log-Error "执行失败: $_"
    exit 1
}
