<#
.SYNOPSIS
    National Air ── Windows AI 安装脚本
.DESCRIPTION
    在 Windows 上自动安装 OpenClaw + 配置大模型 API
    Requirements: Windows 10+, PowerShell 5.1+, winget
.NOTES
    Version: 1.0.0
    Author: National Air Team
#>

$ErrorActionPreference = "Stop"
$VERSION = "1.0.0"

function Write-Log {
    param([string]$Message, [string]$Level = "INFO")
    $timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    Write-Host "[$timestamp] [$Level] $Message"
}

function Confirm-Action {
    param([string]$Prompt)
    $response = Read-Host "`n⚠️  $Prompt [y/N]"
    return $response -match '^(y|yes|是)$'
}

Write-Host @"

  ✈️  National Air v$VERSION ── Windows AI 安装代理
  ──────────────────────────────────────────────
  融合 Claude + Hermes + OpenClaw + 国内外大模型

"@

# Step 1: 检测环境
Write-Log "检测 Windows 环境..."
$osInfo = Get-CimInstance Win32_OperatingSystem
Write-Host "  OS: $($osInfo.Caption) (Build $($osInfo.BuildNumber))"
Write-Host "  Arch: $env:PROCESSOR_ARCHITECTURE"

# Step 2: 检查 winget
if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
    Write-Log "winget 未安装，请从 Microsoft Store 安装应用安装程序" "ERROR"
    Write-Host "下载: https://www.microsoft.com/store/productId/9NBLGGH4NNS1"
    exit 1
}

# Step 3: 检查 Python
$pythonInstalled = $false
try {
    $pyVersion = python --version 2>&1
    Write-Log "Python: $pyVersion" "OK"
    $pythonInstalled = $true
} catch {
    Write-Log "Python 未安装" "WARN"
}

if (-not $pythonInstalled) {
    if (Confirm-Action "安装 Python 3.12?") {
        winget install -e --id Python.Python.3.12
        $env:Path = [Environment]::GetEnvironmentVariable("Path", "User") + ";$env:Path"
    }
}

# Step 4: 检查 Node.js
$nodeInstalled = $false
try {
    $nodeVersion = node --version
    Write-Log "Node.js: $nodeVersion" "OK"
    $nodeInstalled = $true
} catch {
    Write-Log "Node.js 未安装" "WARN"
}

if (-not $nodeInstalled) {
    if (Confirm-Action "安装 Node.js?") {
        winget install -e --id OpenJS.NodeJS
    }
}

# Step 5: 检查 Git
if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Log "Git 未安装" "WARN"
    if (Confirm-Action "安装 Git?") {
        winget install -e --id Git.Git
    }
}

# Step 6: 克隆 OpenClaw
$openclawDir = "$env:USERPROFILE\openclaw"
if (-not (Test-Path $openclawDir)) {
    if (Confirm-Action "克隆 OpenClaw 仓库?") {
        git clone https://github.com/openclaw/openclaw.git $openclawDir
    }
} else {
    Write-Log "OpenClaw 已存在于 $openclawDir" "OK"
}

# Step 7: 配置 API Key
$envDir = "$env:USERPROFILE\.openclaw"
$envFile = "$envDir\.env"
New-Item -ItemType Directory -Force -Path $envDir | Out-Null

if (-not (Test-Path $envFile)) {
    Write-Host "`n📝 配置 API 密钥（直接回车跳过）" -ForegroundColor Cyan
    
    $keys = @{
        "OPENAI_API_KEY" = "OpenAI API Key"
        "ANTHROPIC_API_KEY" = "Anthropic Claude API Key"
        "DEEPSEEK_API_KEY" = "DeepSeek API Key"
        "ZHIPU_API_KEY" = "智谱 GLM API Key"
    }
    
    "# National Air ── API Key 配置文件`r`n" | Out-File $envFile
    foreach ($key in $keys.Keys) {
        $value = Read-Host "  $($keys[$key])"
        if ($value) {
            "$key=$value`r`n" | Out-File $envFile -Append
        }
    }
    Write-Log "密钥已保存至 $envFile" "OK"
}

# Step 8: 完成
Write-Host @"

  🎉 National Air 安装完成！
  
  下一步:
    1. 启动 OpenClaw: openclaw gateway start
    2. 查看状态:     openclaw gateway status
  
  更多信息: https://github.com/openclaw/openclaw

"@ -ForegroundColor Green
