---
name: CLAUDE.md
description: AI 商业大脑项目配置文件，定义仓库结构和 CLAUDE.md Schema
category: project
scope: global
---

# CLAUDE.md — 项目配置文件

> 来源: E:\Business woark\Ai business brain\CLAUDE.md

# Wiki Schema — 我的知识库

> 每次会话开始时，请先阅读此文件，再开始工作。

## 📁 仓库结构

```
My-Knowledge-Base/
├── CLAUDE.md              ← 本文件：Schema 配置
├── raw/                   ← 原始资料层（只读，不可修改）
│   ├── articles/          ← 网页剪藏、PDF 导出的 Markdown
│   └── images/            ← 文章内嵌图片
└── wiki/                  ← 知识库层（AI 可全权维护）
    ├── index.md           ← 内容索引
    └── ...                ← AI 生成的结构化笔记
```

## 🗂️ 当前实际映射

| Schema 层 | 实际路径 | 说明 |
|-----------|----------|------|
| 原始资料层 | `notes/` | 存放剪藏/导出的 Markdown 笔记 |
| 知识库层 | `notes/` | 经 AI 结构化整理后的笔记 |
| 索引文件 | `notes/_INDEX.md` | 自动生成的内容索引 |
| 自动化脚本 | `scripts/` | 知识库管理脚本 |

## 📋 工作规则

### 1. 原始资料层（raw/ → notes/）
- **只读原则**：不直接修改原始剪藏内容
- 网页剪藏、PDF 导出统一放入 `notes/`
- 文章内嵌图片随 Markdown 一起存放

### 2. 知识库层（wiki/ → notes/）
- AI 可对结构化笔记进行增删改
- 保持笔记之间的双向链接（Obsidian 格式）
- 定期运行索引重建脚本

### 3. 自动化流程
- 重建索引：运行 `scripts\knowledge-index.ps1`
- 技能安装：运行 `scripts\skill-auto-install.ps1`
- 技能更新检查：运行 `scripts\skill-auto-update-checker.ps1`

### 4. 可用工具
- `/kb-search` — 搜索知识库
- `kb-manager` 代理 — 知识库管理 Agent

## 🔧 环境基线
- **操作系统**：Windows 11 + WSL2 Ubuntu 24.04
- **知识库客户端**：Obsidian（已配置 Dataview 插件）
- **技能目录**：`C:\Users\Administrator\.agents\skills\`
- **日期基准**：2026-06-25

