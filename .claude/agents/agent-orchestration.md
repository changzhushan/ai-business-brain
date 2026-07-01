---
name: agent-orchestration
description: 多 Agent 协作调度框架。定义子 Agent 间的通信协议、任务流转规则和统一调度机制。
---

# 🤖 AI 商业大脑 — 多 Agent 协作框架

> 版本：v1.0 | 更新日期：2026-06-26

## 架构总览

```
                    ┌─────────────┐
                    │  Orchestrator│  ← 用户入口
                    │   (总调度)   │
                    └──────┬──────┘
                           │ 任务分派
           ┌───────────────┼───────────────┐
           │               │               │
    ┌──────▼──────┐ ┌─────▼──────┐ ┌──────▼──────┐
    │  Researcher │ │   Writer   │ │ ProjectMgr  │
    │  (调研分析)  │ │ (内容创作)  │ │ (项目管理)   │
    └─────────────┘ └────────────┘ └──────┬──────┘
           │               │               │
           └───────────────┼───────────────┘
                           │
                    ┌──────▼──────┐
                    │  KB Manager │
                    │  (知识库)    │
                    └─────────────┘
                    ┌──────▼──────┐
                    │ DevOps Tool │
                    │  (工具运维)  │
                    └─────────────┘
```

## 子 Agent 清单

| 代号 | 名称 | 职责 | 文件 |
|------|------|------|------|
| `orchestrator` | 总调度 | 接收需求、拆分任务、协调分发 | `.claude/agents/orchestrator.md` |
| `kb-manager` | 知识库管理 | 搜索、索引、更新、安装技能 | `.claude/agents/kb-manager.md` |
| `researcher` | 调研分析师 | 市场调研、竞品分析、信息搜集 | `.claude/agents/researcher.md` |
| `writer` | 内容创作者 | 文案创作、报告撰写、内容优化 | `.claude/agents/writer.md` |
| `project-manager` | 项目经理 | 项目规划、进度跟踪、里程碑管理 | `.claude/agents/project-manager.md` |
| `devops-tool` | 工具运维 | 环境搭建、脚本开发、工具链维护 | `.claude/agents/devops-tool.md` |

## 协作协议

### 1. 任务流转规则

```
用户请求 → orchestrator 解析
              ↓
         判断任务类型
              ↓
    ┌─────────┼─────────┐
    │         │         │
  知识库   调研/写作   开发/运维
    │         │         │
 kb-manager researcher devops-tool
    │         │         │
    └─────────┼─────────┘
              ↓
         writer (如需产出内容)
              ↓
         project-manager (如需跟踪进度)
              ↓
         orchestrator 汇总交付
```

### 2. 任务状态机

```
todo → planning → in_progress → review → done
                ↘ blocked ↗
```

- **blocked**：需要人工决策时挂起，等待用户输入
- **review**：子 Agent 交付后，由 orchestrator 或 project-manager 验收
- **done**：验收通过后归档

### 3. 通信方式

| 场景 | 通信方式 | 示例 |
|------|----------|------|
| 简单任务 | 直接调用 | "帮我调研 XX 市场" |
| 复杂项目 | orchestrator 分派 | "做一个完整的竞品分析报告" |
| 阻塞等待 | 人工介入 | 任务 blocked，等待用户确认 |
| 进度查询 | 看板命令 | `hermes kanban list` / `hermes kanban stats` |

## 目录结构

```
E:\Business woark\Ai business brain\
├── .claude/
│   ├── agents/              ← 子 Agent 定义
│   │   ├── orchestrator.md
│   │   ├── kb-manager.md
│   │   ├── researcher.md
│   │   ├── writer.md
│   │   ├── project-manager.md
│   │   └── devops-tool.md
│   └── skills/              ← 可用技能
├── notes/
│   ├── _INDEX.md            ← 知识库索引
│   ├── research/            ← 调研产出
│   ├── content/             ← 内容产出
│   └── projects/            ← 项目空间
├── scripts/                 ← 自动化脚本
│   ├── knowledge-index.ps1
│   ├── skill-auto-install.ps1
│   └── skill-auto-update-checker.ps1
└── tools/                   ← 工具链
```

## 使用示例

### 示例 1：简单调研任务
```
用户：调研一下 AI 客服市场的现状
↓
orchestrator → 判断为调研任务
↓
researcher → 搜集数据 → 输出报告
↓
writer → 优化报告格式
↓
orchestrator → 交付最终报告
```

### 示例 2：完整项目
```
用户：帮我做一个 AI 原生创业的商业计划书
↓
orchestrator → 拆解为子任务
  ├─ researcher: 市场调研 + 竞品分析
  ├─ writer: 撰写商业计划书
  ├─ devops-tool: 搭建数据可视化工具
  └─ project-manager: 跟踪进度 + 里程碑
↓
各子 Agent 并行执行
↓
orchestrator → 整合所有产出
↓
交付完整商业计划书
```

## 决策日志

所有重大决策记录在：`notes/_DECISIONS.md`

## 更新记录

| 日期 | 版本 | 变更 |
|------|------|------|
| 2026-06-26 | v1.0 | 初始版本，创建 6 个子 Agent 定义 |
