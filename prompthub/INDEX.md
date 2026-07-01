# 📦 AI 商业大脑 — PromptHub 资产索引

> 生成日期: 2026-06-26
> 版本: v1.0
> 状态: 已准备就绪，等待 PromptHub 安装后导入

---

## 目录结构

`
prompthub/
├── prompts/
│   └── codex/          ← 3 套 Codex 接单提示词模板
├── skills/
│   ├── agents/         ← 13 个子 Agent 定义（SKILL.md 格式）
│   └── business/       ← 4 个业务知识库
└── rules/              ← 项目规则文件
`

## 一、Prompt 模板（3 个）

| 文件名 | 用途 | 标签 |
|--------|------|------|
| 01-需求拆解提示词.md | 将客户需求拆解为可执行子任务 | 接单/需求分析 |
| 02-进度汇报提示词.md | 自动生成标准化客户进度汇报 | 接单/进度管理 |
| 03-使用说明书提示词.md | 生成傻瓜式客户操作文档 | 接单/交付文档 |

## 二、Agent Skills（13 个）

| 名称 | 职责 | 分类 |
|------|------|------|
| orchestrator | 总调度，接收需求、拆分任务、协调分发 | 核心 |
| kb-manager | 知识库管理：搜索、索引、更新、安装技能 | 核心 |
| ceo-strategist | CEO/战略家：商业方向、定价策略、赛道选择 | 商业 |
| bd-sales | BD/销售：客户开发、报价方案、合同谈判 | 商业 |
| ceo-finance | CFO/财务：成本核算、P&L 分析、利润测算 | 商业 |
| tech-lead | 技术架构师：方案设计、技术选型、架构评审 | 技术 |
| fullstack-dev | 全栈开发：Python 脚本、API、数据库 | 技术 |
| devops-tool | 工具运维：环境搭建、部署、自动化 | 技术 |
| project-manager | 项目管理：进度跟踪、里程碑、周报 | 技术 |
| content-creator | 内容创作：文案、报告、客户文档 | 内容 |
| ui-designer | UI/UX 设计：界面设计、Figma 原型 | 内容 |
| researcher | 调研分析：市场/竞品/技术预研 | 支撑 |
| qa-engineer | QA 测试：代码审查、自动化测试 | 支撑 |

## 三、Business Skills（4 个）

| 名称 | 内容 | 标签 |
|------|------|------|
| AI原生创业指南 | AI Native 服务公司创业方法论 | 创业 |
| Codex接单变现方案 | 4 条变现赛道 + 报价标准 | 变现 |
| 技能团队培训方案 | 技能培训 + 自动优化方案 | 培训 |
| 开发工具链指南 | 5 款开发工具介绍与使用 | 工具 |

## 四、Rules（2 个）

| 名称 | 内容 | 作用域 |
|------|------|--------|
| CLAUDE.md | 项目仓库结构定义 | 全局 |
| AGENCY-HANDBOOK.md | 多 Agent 协作手册 | 全局 |

## 五、导入 PromptHub 的步骤

### 方式 1：桌面端导入（推荐）
1. 安装 PromptHub 桌面版
2. 打开 PromptHub → 设置 → 导入
3. 选择 prompthub/ 目录
4. PromptHub 会自动识别 prompts/skills/rules

### 方式 2：命令行导入
`ash
# 安装 PromptHub CLI 后
prompthub import --dir ./prompthub
`

### 方式 3：手动添加
1. Prompts 标签页 → 手动添加 → 粘贴模板内容
2. Skills 标签页 → 从本地目录导入 → 选择 skills/ 目录
3. Rules 标签页 → 手动添加规则文件

## 六、一键分发到各工具

安装 PromptHub 后，可以使用其 Skill 分发功能，将这些 Agent 定义一键同步到：

- Claude Code: ~/.claude/skills/
- Codex: ~/.codex/skills/ 或 .agents/skills/
- Cursor: ~/.cursor/skills/
- Windsurf: ~/.codeium/windsurf/skills/
- Gemini CLI: ~/.gemini/skills/
- 等 15+ 工具

