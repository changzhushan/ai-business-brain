---
tags: [#工具分析, #Prompt]
---

# PromptHub 工具分析

> 分析日期：2026-06-26
> 来源：https://github.com/legeling/PromptHub
> 版本：v0.5.8（稳定版）/ v0.5.9-beta.1（预览版）
> Stars：1419+
> 许可证：AGPL-3.0

---

## 一、是什么

PromptHub 是一款 **本地优先的 Prompt、Skill 与 AI 编程资产工作台**（Electron 桌面应用）。

核心定位：把你的 Prompt、SKILL.md 和项目级 AI 编程资产放进一个本地工作区，统一管理。

## 二、核心能力

### 1. Prompt 管理
- 文件夹、标签、收藏三层组织
- 模板变量 `{{variable}}` 支持
- 全文搜索（FTS5）、Markdown 渲染、代码高亮
- 版本控制：每次保存自动写入历史版本，支持对比和回滚

### 2. Skill 商店与一键分发
- **内置 20+ 精选技能**（来自 Anthropic、OpenAI 等）
- **一键安装到 15+ 平台**：Claude Code、Cursor、Windsurf、Codex、Kiro、Kilo Code、Gemini CLI、Cline、Qoder、QoderWork、CodeBuddy、Trae、Trae CN、OpenCode 等
- 本地扫描：自动发现本地已有 SKILL.md
- Symlink / Copy 双模式
- AI 翻译与润色、安全扫描

### 3. Rules 管理
- 集中管理 `.cursor/rules`、`.claude/CLAUDE.md`、AGENTS.md 等规则文件
- 支持手动添加项目级 Rules

### 4. 项目与 Agent 资产工作区
- 扫描项目里的 `.claude/skills`、`.agents/skills`、`skills`、`.gemini` 等目录
- 为单个项目建立独立 Skill 工作区

### 5. AI 测试与生成
- 内置 AI 测试，支持 OpenAI、Anthropic、Gemini、Azure、自定义 endpoint
- 同一 Prompt 多模型并行对比
- AI 生成技能、AI 润色技能

### 6. 数据、同步与备份
- 本地优先：所有数据默认存在本地
- WebDAV 同步（坚果云、Nextcloud 等）
- 自部署 PromptHub Web 可作为同步源
- 全量备份/恢复使用 `.phub.gz` 压缩格式

### 7. 隐私与安全
- 主密码保护应用入口
- AES-256-GCM 加密
- 私密文件夹内容加密存储（Beta）
- 7 种界面语言

## 三、技术架构

```
PromptHub/
├── apps/
│   ├── desktop/     # Electron 桌面端（主产品）
│   ├── cli/         # 独立 CLI
│   └── web/         # 自部署 Web
├── packages/
│   ├── core/        # 核心逻辑
│   ├── db/          # SQLite 数据层
│   └── shared/      # 共享类型
└── .agents/         # 内置技能
```

- **前端**：React 19 + TypeScript + TailwindCSS
- **后端**：Electron + SQLite
- **跨平台**：macOS / Windows / Linux

## 四、与 Skills Hub 对比

| 维度 | PromptHub | Skills Hub |
|------|-----------|------------|
| 定位 | Prompt + Skill + Rules 统一管理 | 专注 Skill 管理 |
| 分发 | 一键安装到 15+ 平台 | 一键安装到 47+ 平台 |
| Prompt 管理 | ✅ 完整 | ❌ 无 |
| Rules 管理 | ✅ 支持 | ❌ 无 |
| 版本控制 | ✅ 自动历史 | ❌ 无 |
| 同步备份 | ✅ WebDAV + 自部署 | ❌ 无 |
| 加密安全 | ✅ AES-256 + 主密码 | ❌ 无 |
| AI 测试 | ✅ 多模型对比 | ❌ 无 |
| 平台数 | 15+ | 47+ |
| 技术栈 | Electron + React | Tauri + React |

## 五、对我们的价值

### 适合整合的场景

1. **Prompt 管理**：我们的 Codex 接单提示词模板（3套）可以导入 PromptHub 统一管理
2. **Skill 分发**：我们创建的 12 个子 Agent 定义文件可以用 PromptHub 一键分发到 Codex/Claude Code/Cursor 等多平台
3. **版本控制**：Agent 定义的变更有历史记录，可随时回滚
4. **多工具同步**：一份 SKILL.md 同时安装到 Codex、Claude Code、Cursor 等

### 建议安装方案

1. **安装 PromptHub 桌面版**（Windows）
   - 下载：https://github.com/legeling/PromptHub/releases/download/v0.5.8/PromptHub-Setup-0.5.8-x64.exe
   - 安装后导入我们的 `notes/` 知识库内容作为 Prompt
   - 导入 `.claude/agents/` 下的 Agent 定义为 Skills

2. **配合 Skills Hub 使用**
   - PromptHub 管 Prompt + Skill 管理
   - Skills Hub 管 Skill 分发到 47+ 平台
   - 两者互补

---

*分析由 AI Business Brain orchestrator Agent 完成*
