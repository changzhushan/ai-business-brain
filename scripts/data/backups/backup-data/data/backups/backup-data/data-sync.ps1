# ============================================================
# AI 商业大脑 — 数据自动同步模块
# 功能：检测笔记变更 -> 自动 Git 提交 -> 推送远程
# 日期：2026-06-28
# ============================================================

param(
    [string] =  + '\..',
    [switch],
    [switch],
    [switch]
)

Continue = 'Continue'
 = 'Cyan'
 = 'Green'
 = 'Yellow'
 = 'Red'

function Log-Info() {
    if (-not ) { Write-Host "[SYNC] " -ForegroundColor  }
}

function Log-Success() {
    if (-not ) { Write-Host "[OK]   " -ForegroundColor  }
}

function Log-Warn() {
    Write-Host "[WARN] " -ForegroundColor 
}

function Log-Error() {
    Write-Host "[FAIL] " -ForegroundColor 
}

 = Join-Path  'config\auto-config.json'
if (Test-Path ) {
     = Get-Content  -Raw | ConvertFrom-Json
} else {
    Log-Error "配置文件不存在: "
    exit 1
}

 = .sync
 = Join-Path  .project.notes_dir
 = Join-Path  .project.logs_dir

Log-Info '数据自动同步模块启动'

 = Get-Command git -ErrorAction SilentlyContinue
if (-not ) {
    Log-Warn 'Git 未安装，跳过同步'
    exit 0
}

 = Join-Path  '.git'
if (-not (Test-Path )) {
    Log-Info 'Git 仓库未初始化，正在初始化...'
    Set-Location 
    try {
        & git init -q
        & git config user.name .git_user
        & git config user.email .git_email

         = @'
.obsidian/
*.tmp
*.bak
.DS_Store
Thumbs.db
logs/
data/collections/*.json
data/collections/*.html
data/collections/*.pdf
'@
         = Join-Path  '.gitignore'
        if (-not (Test-Path )) {
             | Out-File -FilePath  -Encoding UTF8
            Log-Success '已创建 .gitignore'
        }

        & git add -A -q
        & git commit -m '初始提交: AI 商业大脑知识库' -q 2>
        if ( -eq 0) {
            Log-Success '首次 Git 提交完成'
        } else {
            Log-Info '无变更需要提交'
        }
    } catch {
        Log-Error "Git 初始化失败: "
        exit 1
    }
}

Set-Location 
Log-Info '检测文件变更...'

 = if (.sync_interval_minutes) { .sync_interval_minutes } else { 30 }
 = (Get-Date).AddMinutes(-)

 = Get-ChildItem -Path  -Recurse -File -Include '*.md' -ErrorAction SilentlyContinue |
    Where-Object { .LastWriteTime -ge  } |
    Select-Object -ExpandProperty FullName

 = Get-ChildItem -Path (Join-Path  'prompthub') -Recurse -File -Include '*.md' -ErrorAction SilentlyContinue |
    Where-Object { .LastWriteTime -ge  } |
    Select-Object -ExpandProperty FullName

 = @() + @() | Where-Object {  -ne  } | Sort-Object -Unique

if (.Count -eq 0) {
    Log-Success " 分钟内无变更"
    exit 0
}

Log-Info "发现 0 个变更文件:"
foreach ( in ) {
    Log-Info "  - "
}

if () {
    Log-Info '[模拟模式] 将执行提交操作但不实际运行'
    exit 0
}

try {
    foreach ( in ) {
         = .Replace( + '\', '').Replace('\', '/')
        & git add  -q 2>
    }

     = & git diff --cached --name-only 2>
    if ([string]::IsNullOrWhiteSpace()) {
        Log-Info '没有新的暂存变更'
        exit 0
    }
     = @( | Where-Object {  -ne '' })
     = .Count

     = Get-Date -Format 'yyyy-MM-dd HH:mm'
     = "自动同步 []:  个文件变更"
    & git commit -m  -q

    if ( -eq 0) {
        Log-Success "提交成功: "
    }

    if (.remote_url -and .remote_url -ne '') {
        Log-Info '推送到远程仓库...'
         = & git remote get-url origin 2>
        if () {
            & git push -q 2>&1 | Out-Null
            if ( -eq 0) {
                Log-Success '远程推送成功'
            } else {
                Log-Warn '远程推送失败'
            }
        }
    }
} catch {
    Log-Error "同步失败: "
     = Join-Path  'alerts.log'
    "2026-06-28 00:53:03 [ERROR] 数据同步失败: " | Out-File -FilePath  -Append -Encoding UTF8
}

Log-Success '数据同步模块执行完毕'
