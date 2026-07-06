---
name: awesome-hermes
description: "Hermes/OpenClaw/Claude Code 三Agent生态资源索引技能 — 发现、浏览和安装有用的技能与工具。包含技能推荐、工具推荐、最佳实践链接。可按分类浏览（开发、写作、数据分析等）。当用户需要查找/发现/推荐技能时触发。"
version: "1.0.0"
author: "Nous Research"
license: "MIT-0"
keywords:
  - "awesome"
  - "index"
  - "resource"
  - "discovery"
  - "registry"
  - "catalog"
tags:
  - "discovery"
  - "reference"
  - "ecosystem"
  - "hermes"
  - "openclaw"
metadata:
  openclaw:
    emoji: "📚"
    requires:
      bins: ["curl", "git"]
    install:
      - kind: "github"
        owner: "NousResearch"
        repo: "awesome-hermes"
    capabilities:
      - "search"
      - "discovery"
      - "recommendation"
    categories: ["reference", "productivity"]
    platforms: ["linux", "darwin", "windows"]
  hermes:
    triggers:
      - "awesome"
      - "技能推荐"
      - "生态资源"
      - "发现技能"
      - "索引"
      - "find skill"
    toolsets:
      - "delegate"
      - "file"
      - "search"
  claude-code:
    triggers:
      - "awesome"
      - "find-skills"
      - "skill index"
      - "推荐技能"
---

# 📚 Awesome Hermes

**Hermes / OpenClaw / Claude Code 三Agent生态资源索引**

本技能帮助用户快速发现、浏览和安装 Agent 生态中可用的技能、工具和最佳实践。

## 🤖 三Agent兼容

| Agent | 使用方式 | 触发词 |
|:-----:|:--------|:-------|
| 🔵 **Hermes** | `skill_view('awesome-hermes')` | 技能推荐 / 发现技能 / 生态资源 |
| 🦞 **OpenClaw** | `clawhub search <keyword>` | awesome / find skills |
| 🧠 **Claude Code** | 自动发现 SKILL.md | /find-skills / 推荐技能 |

## 📖 目录结构

```
awesome-hermes/
├── SKILL.md                     # 本文件 — 技能入口和索引
├── references/
│   ├── skills-by-category.md    # 技能分类目录
│   ├── best-practices.md        # 最佳实践集合
│   ├── tools-guide.md           # 推荐工具指南
│   └── community-resources.md   # 社区资源链接
└── scripts/
    ├── search_skills.py         # 搜索已安装技能
    └── recommend.py             # 智能推荐引擎
```

## 🗂️ 技能分类索引

### 🔧 开发工具

| 技能 | 说明 | 安装 |
|:----|:-----|:-----|
| `hermes-webui` | Web UI 界面，图形化操作 Hermes | `clawhub install hermes-webui` |
| `skill-creator` | 创建和发布新技能 | 内置 |
| `github` | GitHub 仓库管理，CI/CD 发布 | 内置 |
| `search-first` | 搜索优先工作流 | 内置 |

### ✍️ 写作与内容

| 技能 | 说明 | 安装 |
|:----|:-----|:-----|
| `wuguishifu` | 上古神兽排版，代码风格文档 | 内置 |
| `markdown` | Markdown 文档编写与格式化 | 内置 |
| `docx` | Word 文档生成与编辑 | `clawhub install docx` |

### 📊 数据分析

| 技能 | 说明 | 安装 |
|:----|:-----|:-----|
| `data-analysis` | Pandas/Matplotlib 数据探索与可视化 | 内置 |
| `vega-lite` | Vega-Lite 可视化图表生成 | 内置 |
| `bigquery` | Google BigQuery SQL 查询与分析 | `clawhub install bigquery` |

### 🔐 安全与合规

| 技能 | 说明 | 安装 |
|:----|:-----|:-----|
| `skill-comply` | 自动化合规度测量 | 内置 |
| `security-audit` | 代码安全审查 | `clawhub install security-audit` |
| `secret-scan` | 密钥泄露扫描 | `clawhub install secret-scan` |

### 🤖 Agent 管理

| 技能 | 说明 | 安装 |
|:----|:-----|:-----|
| `agent-manager` | 多Agent 配置与切换 | 内置 |
| `self-evolution-hybrid-memory` | 混合记忆自我进化 | 内置 |
| `claude-code-bridge` | Claude Code 互联桥 | `clawhub install claude-code-bridge` |

### 🎮 创意与娱乐

| 技能 | 说明 | 安装 |
|:----|:-----|:-----|
| `happy` | 积极情绪/愉悦体验生成 | 内置 |
| `art-generator` | AI 艺术创作提示词生成 | `clawhub install art-generator` |
| `story-weaver` | 互动故事创作 | `clawhub install story-weaver` |

### 🧠 机器学习与 AI

| 技能 | 说明 | 安装 |
|:----|:-----|:-----|
| `fireworks-tech-graph` | Fireworks AI 技术栈可视化 | 内置 |
| `andrej-karpathy-skills` | Karpathy 教学项目合集 | 内置 |
| `model-eval` | LLM 评估与对比 | `clawhub install model-eval` |

## 🔍 快速查找技能

### 按关键词搜索

```bash
# 搜索所有已安装技能
clawhub search web
clawhub search data
clawhub search security

# 搜索远程技能仓库
clawhub search --remote "react"
clawhub search --remote --category "写作"
```

### 查看技能详情

```bash
# 查看技能信息
clawhub info hermes-webui

# 查看技能依赖
clawhub info hermes-webui --deps

# 查看技能配置选项
clawhub info hermes-webui --config
```

## 💡 最佳实践

### 技能选择原则

1. **匹配任务类型** — 开发用开发类技能，写作用内容类技能
2. **检查依赖** — 确保运行环境满足技能依赖 (Python/Node/CLI)
3. **优先内置** — 内置技能无需安装，开箱即用
4. **版本兼容** — 查看技能版本和 Hermes Agent 版本兼容性

### 技能组合推荐

| 任务场景 | 推荐技能组合 |
|:---------|:-------------|
| 开发项目文档 | `github` + `markdown` + `wuguishifu` |
| 数据分析报告 | `data-analysis` + `vega-lite` + `docx` |
| 安全审计 | `skill-comply` + `security-audit` + `secret-scan` |
| 多Agent协作 | `agent-manager` + `claude-code-bridge` |
| 学习 AI | `andrej-karpathy-skills` + `fireworks-tech-graph` |

### 技能维护

```bash
# 更新技能
clawhub update <skill-name>

# 更新所有技能
clawhub update --all

# 卸载技能
clawhub uninstall <skill-name>

# 列出可更新技能
clawhub list --updates
```

## 🛠️ 推荐工具

| 工具 | 用途 | 三Agent支持 |
|:----|:-----|:------------|
| `Claude Code` | 代码编辑与 CLI Agent | 原生支持 |
| `OpenClaw` | 技能市场与生态管理 | 市场平台 |
| `GitHub CLI` | 仓库管理与 CI/CD | 通过 github 技能 |
| `uv` | Python 包管理器 | 所有 Agent |
| `Vite` | 前端构建工具 | 通过 hermes-webui |
| `Mermaid` | 图表可视化 | 很多技能依赖 |

## 🌐 社区资源

- **ClawHub 技能市场**: https://clawhub.nousresearch.com
- **Hermes Agent 文档**: https://hermes-agent.nousresearch.com/docs
- **OpenClaw GitHub**: https://github.com/orgs/OpenClaw
- **三Agent社区讨论**: https://discord.gg/nousresearch

## ⚠️ 注意事项

1. **技能来源**：优先安装来自 ClawHub 或官方 GitHub 的技能
2. **依赖检查**：安装前检查 `SKILL.md` 中的 `requires` 字段
3. **版本锁定**：生产环境建议锁定技能版本
4. **定期清理**：定期卸载不再使用的技能以节省空间
5. **安全警告**：不要安装来源不明的技能，可能包含恶意代码
6. **反馈贡献**：发现优秀技能可提交 PR 到 awesome-hermes 仓库
