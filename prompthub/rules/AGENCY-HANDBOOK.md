---
name: AGENCY-HANDBOOK.md
description: AI 商业大脑多 Agent 协作手册，定义 12 个子 Agent 角色、职责和协作协议
category: project
scope: global
---

# AGENCY-HANDBOOK.md — 多 Agent 协作手册

> 来源: AI 商业大脑项目
> 版本: v2.0

# 🤖 AI 商业大脑 — 多 Agent 协作手册

> 版本：v2.0 | 更新日期：2026-06-26  
> 状态：已部署 12 个子 Agent

---

## 一、架构总览

```
                          ┌──────────────┐
                          │   用户       │
                          └──────┬───────┘
                                 │
                          ┌──────▼───────┐
                          │  Orchestrator│  ← 统一入口
                          │   (总调度)   │
                          └──────┬───────┘
                                 │ 任务分派
          ┌──────────────────────┼──────────────────────┐
          │                      │                      │
   ┌──────▼──────┐      ┌───────▼───────┐      ┌───────▼──────┐
   │ 商业运营组  │      │ 技术开发组     │      │ 内容设计组   │
   │             │      │               │      │              │
   │ CEO/战略家  │      │ 技术架构师    │      │ 内容创作者   │
   │ BD/销售     │      │ 全栈开发      │      │ UI/UX 设计师 │
   │ CFO/财务    │      │ DevOps 运维   │      │              │
   └──────┬──────┘      └───────┬───────┘      └───────┬──────┘
          │                      │                      │
          └──────────────────────┼──────────────────────┘
                                 │
                          ┌──────▼───────┐
                          │  支撑组      │
                          │              │
                          │ 调研分析师   │
                          │ QA 测试工程师│
                          │ 知识库管理   │
                          │ 项目管理     │
                          └──────────────┘
```

## 二、12 子 Agent 完整清单

### 商业运营组（3 个）

| 代号 | 名称 | 文件 | 核心职责 |
|------|------|------|----------|
| `ceo-strategist` | CEO/战略家 | ceo-strategist.md | 商业方向、市场机会、定价策略 |
| `bd-sales` | BD/销售 | bd-sales.md | 客户开发、需求沟通、报价方案 |
| `ceo-finance` | CFO/财务 | ceo-finance.md | 成本核算、利润分析、P&L 模型 |

### 技术开发组（4 个）

| 代号 | 名称 | 文件 | 核心职责 |
|------|------|------|----------|
| `tech-lead` | 技术架构师 | tech-lead.md | 方案设计、技术选型、架构评审 |
| `fullstack-dev` | 全栈开发 | fullstack-dev.md | Python 脚本、API、数据库 |
| `devops-tool` | 工具运维 | devops-tool.md | 环境搭建、部署、自动化 |
| `project-manager` | 项目管理 | project-manager.md | 进度跟踪、里程碑、周报 |

### 内容设计组（2 个）

| 代号 | 名称 | 文件 | 核心职责 |
|------|------|------|----------|
| `content-creator` | 内容创作 | content-creator.md | 文案、报告、客户文档 |
| `ui-designer` | UI/UX 设计 | ui-designer.md | 界面设计、Figma 原型 |

### 支撑组（3 个）

| 代号 | 名称 | 文件 | 核心职责 |
|------|------|------|----------|
| `researcher` | 调研分析师 | researcher.md | 市场调研、竞品分析、技术预研 |
| `qa-engineer` | QA 测试 | qa-engineer.md | 代码审查、自动化测试、质量门禁 |
| `kb-manager` | 知识库管理 | kb-manager.md | 索引、更新、技能管理 |

## 三、协作协议

### 1. 任务状态机

```
todo → planning → in_progress → review → done
                ↘ blocked ↗
```

### 2. 通信层级

| 层级 | 场景 | 方式 |
|------|------|------|
| L1 | 简单任务 | 直接分派 |
| L2 | 跨组协作 | orchestrator 协调 |
| L3 | 大型项目 | project-manager 跟踪 |
| L4 | 战略决策 | ceo-strategist 拍板 |

### 3. 升级规则

| 情况 | 升级对象 |
|------|----------|
| 客户投诉 | bd-sales + ceo-strategist |
| 预算超支 | ceo-finance |
| 技术难题 | tech-lead |
| 质量不达标 | qa-engineer → fullstack-dev |
| 需求变更 | bd-sales → ceo-strategist |

## 四、标准业务流程

### 流程 1：接单交付（最长用）

```
客户咨询 → bd-sales（需求+报价）
    ↓
tech-lead（技术方案）
    ↓
fullstack-dev（开发实现）
    ↓
qa-engineer（测试验收）
    ↓
content-creator（使用文档）
    ↓
交付客户 → bd-sales（尾款+续费）
```

### 流程 2：市场调研

```
调研需求 → researcher（数据搜集）
    ↓
ceo-strategist（商业评估）
    ↓
content-creator（报告撰写）
    ↓
交付决策
```

### 流程 3：产品开发

```
产品构想 → ceo-strategist（定位）
    ↓
researcher（竞品分析）
    ↓
tech-lead（架构设计）
    ↓
ui-designer（界面设计）
    ↓
fullstack-dev（开发实现）
    ↓
qa-engineer（测试验收）
    ↓
content-creator（产品文档）
    ↓
project-manager（全程跟踪）
```

## 五、目录结构

```
E:\Business woark\Ai business brain\
├── .claude/
│   └── agents/                    ← 12 个子 Agent 定义
│       ├── orchestrator.md        ← 总调度
│       ├── ceo-strategist.md      ← CEO/战略家
│       ├── bd-sales.md            ← BD/销售
│       ├── ceo-finance.md         ← CFO/财务
│       ├── tech-lead.md           ← 技术架构师
│       ├── fullstack-dev.md       ← 全栈开发
│       ├── devops-tool.md         ← 工具运维
│       ├── project-manager.md     ← 项目管理
│       ├── content-creator.md     ← 内容创作
│       ├── ui-designer.md         ← UI/UX 设计
│       ├── researcher.md          ← 调研分析
│       ├── qa-engineer.md         ← QA 测试
│       └── agent-orchestration.md ← 协作框架
├── notes/
│   ├── _INDEX.md                  ← 知识库索引
│   ├── _DECISIONS.md              ← 决策日志
│   ├── strategy/                  ← CEO 战略文档
│   ├── sales/
│   │   ├── clients/               ← 客户档案
│   │   ├── proposals/             ← 报价方案
│   │   └── contracts/             ← 合同记录
│   ├── finance/
│   │   ├── models/                ← 财务模型
│   │   ├── pricing/               ← 定价测算
│   │   └── monthly-reports/       ← 月报
│   ├── tech/
│   │   ├── architectures/         ← 技术方案
│   │   ├── stacks/                ← 技术选型
│   │   ├── standards/             ← 开发规范
│   │   └── infra/                 ← 基础设施
│   ├── content/
│   │   ├── marketing/             ← 营销文案
│   │   ├── reports/               ← 技术报告
│   │   ├── deliverables/          ← 交付文档
│   │   └── blog/                  ← 博客文章
│   ├── design/
│   │   ├── prototypes/            ← 设计原型
│   │   ├── guidelines/            ← 设计规范
│   │   └── system/                ← 设计系统
│   ├── research/
│   │   ├── competitors/           ← 竞品分析
│   │   └── tech-reviews/          ← 技术预研
│   ├── qa/
│   │   ├── tests/                 ← 测试用例
│   │   ├── bugs/                  ← Bug 记录
│   │   └── reports/               ← 质量报告
│   ├── orchestrator/
│   │   ├── log/                   ← 调度日志
│   │   └── deliveries/            ← 交付汇总
│   └── projects/                  ← 项目空间
├── scripts/                       ← 自动化脚本
└── tools/                         ← 工具链
```

## 六、快速参考

### 我该说什么？

| 你想做 | 对我说 |
|--------|--------|
| 接一个新客户 | "帮我接一个 XX 类型的订单" |
| 做市场调研 | "调研一下 XX 市场" |
| 开发一个工具 | "帮我做一个 XX 自动化脚本" |
| 写一份报告 | "写一份 XX 分析报告" |
| 设计一个产品 | "帮我设计一个 XX 产品" |
| 检查项目进度 | "查看当前项目进度" |

### 我怎么做？

1. 我（orchestrator）解析你的需求
2. 分派给对应的子 Agent
3. 各子 Agent 协作执行
4. 汇总结果交付给你

就这么简单。你只管提需求，剩下的交给团队。

