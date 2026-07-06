# ============================================================
# 项目模板创建脚本
# 用法: new-project.ps1 -Name "项目名称" -Type "data-auto|crawler|api-integration|report-dashboard"
# ============================================================

param(
    [Parameter(Mandatory=$true)]
    [string]$Name,
    
    [Parameter(Mandatory=$true)]
    [ValidateSet("data-auto", "crawler", "api-integration", "report-dashboard")]
    [string]$Type,
    
    [datetime]$Date = (Get-Date)
)

$ProjectRoot = $PSScriptRoot + "\.."
$NotesDir = "$ProjectRoot\notes"
$ProjectsDir = "$NotesDir\projects"

$projectDir = "$ProjectsDir\$Name"
New-Item -ItemType Directory -Path $projectDir -Force | Out-Null

Write-Host "`n=== 创建项目: $Name ===" -ForegroundColor Cyan
Write-Host "类型: $Type" -ForegroundColor Gray
Write-Host "目录: $projectDir`n" -ForegroundColor Gray

$dateStr = $Date.ToString('yyyy-MM-dd')

# 通用项目章程
$charter = @"
# 项目章程：$Name

> 创建日期: $dateStr
> 项目负责人: project-manager Agent
> 状态: 规划中

---

## 一、项目概述
[待填写]

## 二、项目目标
- [ ] 目标 1: ...
- [ ] 目标 2: ...
- [ ] 目标 3: ...

## 三、团队成员
| 角色 | Agent | 职责 |
|------|-------|------|
| BD/销售 | bd-sales | 需求沟通、报价 |
| 技术架构师 | tech-lead | 方案设计 |
| 全栈开发 | fullstack-dev | 代码实现 |
| QA 测试 | qa-engineer | 测试验证 |
| 内容创作 | content-creator | 文档编写 |
| 项目管理 | project-manager | 进度跟踪 |

## 四、里程碑
| 阶段 | 交付物 | 预计日期 | 状态 |
|------|--------|----------|------|
| 需求确认 | 客户档案 | $dateStr | 待开始 |
| 方案设计 | 技术方案 | $dateStr | 待开始 |
| 开发实现 | 代码实现 | $dateStr | 待开始 |
| 测试验收 | 测试报告 | $dateStr | 待开始 |
| 交付上线 | 使用说明书 | $dateStr | 待开始 |

## 五、预算
| 项目 | 金额 |
|------|------|
| 开发费 | TBD |
| 维护费 | TBD/月 |
| 总预算 | TBD |
"@

$charter | Set-Content "$projectDir\项目章程.md" -Encoding UTF8

# 根据类型创建不同模板
switch ($Type) {
    "data-auto" {
        New-Item -ItemType Directory -Path "$projectDir\src" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\config" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\output" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\tests" -Force | Out-Null
        
        @"
pandas>=2.0.0
openpyxl>=3.1.0
matplotlib>=3.7.0
pyyaml>=6.0
"@ | Set-Content "$projectDir\requirements.txt" -Encoding UTF8
        
        Write-Host "✅ 数据自动化项目模板已创建" -ForegroundColor Green
    }
    "crawler" {
        New-Item -ItemType Directory -Path "$projectDir\src" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\data" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\logs" -Force | Out-Null
        
        @"
requests>=2.31.0
beautifulsoup4>=4.12.0
lxml>=4.9.0
playwright>=1.40.0
"@ | Set-Content "$projectDir\requirements.txt" -Encoding UTF8
        
        Write-Host "✅ 爬虫项目模板已创建" -ForegroundColor Green
    }
    "api-integration" {
        New-Item -ItemType Directory -Path "$projectDir\src" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\config" -Force | Out-Null
        
        @"
requests>=2.31.0
httpx>=0.25.0
tenacity>=8.2.0
pyyaml>=6.0
"@ | Set-Content "$projectDir\requirements.txt" -Encoding UTF8
        
        Write-Host "✅ API 集成项目模板已创建" -ForegroundColor Green
    }
    "report-dashboard" {
        New-Item -ItemType Directory -Path "$projectDir\src" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\templates" -Force | Out-Null
        New-Item -ItemType Directory -Path "$projectDir\output" -Force | Out-Null
        
        @"
pandas>=2.0.0
matplotlib>=3.7.0
plotly>=5.18.0
jinja2>=3.1.0
"@ | Set-Content "$projectDir\requirements.txt" -Encoding UTF8
        
        Write-Host "✅ 报告看板项目模板已创建" -ForegroundColor Green
    }
}

New-Item -ItemType Directory -Path "$projectDir\weekly-reports" -Force | Out-Null

Write-Host "`n📁 项目目录: $projectDir" -ForegroundColor Cyan
Write-Host "📋 下一步: 编辑项目章程，填写具体需求" -ForegroundColor Gray
