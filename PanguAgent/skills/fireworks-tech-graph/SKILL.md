---
name: fireworks-tech-graph
description: "Fireworks AI 技术栈/模型架构可视化技能 — 搜索 Fireworks AI 模型信息并生成技术图谱。用 Mermaid/graphviz 生成架构关系图，支持模型关系展示、性能对比图。当用户询问 Fireworks AI 模型架构、技术栈或需要可视化 AI 模型关系时触发。"
version: "1.0.0"
author: "Nous Research"
license: "MIT-0"
keywords:
  - "fireworks"
  - "fireworks ai"
  - "tech-graph"
  - "architecture"
  - "visualization"
  - "mermaid"
  - "graphviz"
  - "model-map"
tags:
  - "visualization"
  - "ai"
  - "infrastructure"
  - "diagram"
metadata:
  openclaw:
    emoji: "🔥"
    requires:
      bins: ["python3", "dot"]
    install:
      - kind: "pip"
        pkg: "requests matplotlib pandas"
      - kind: "apt"
        pkg: "graphviz"
    capabilities:
      - "search"
      - "visualization"
      - "diagram-generation"
    categories: ["visualization", "ai-ml"]
    platforms: ["linux", "darwin", "windows"]
  hermes:
    triggers:
      - "fireworks"
      - "技术图谱"
      - "架构图"
      - "模型关系"
      - "模型对比"
      - "AI架构"
      - "mermaid"
      - "graphviz"
    toolsets:
      - "delegate"
      - "file"
      - "search"
  claude-code:
    triggers:
      - "fireworks"
      - "tech-graph"
      - "model diagram"
      - "架构图"
      - "/tech-graph"
---

# 🔥 Fireworks Tech Graph

**Fireworks AI 技术栈与模型架构可视化工具**

搜索 Fireworks AI 模型信息，用 Mermaid 和 Graphviz 生成清晰的技术关系图和性能对比图表。

## 🤖 三Agent兼容

| Agent | 使用方式 | 触发词 |
|:-----:|:--------|:-------|
| 🔵 **Hermes** | `skill_view('fireworks-tech-graph')` | fireworks / 技术图谱 / 模型关系 / 架构图 |
| 🦞 **OpenClaw** | `clawhub install fireworks-tech-graph` | tech graph / model diagram |
| 🧠 **Claude Code** | 自动发现 SKILL.md | /tech-graph / fireworks |

## 📋 功能概述

| 功能 | 说明 |
|:----|:------|
| 🔍 **模型搜索** | 搜索 Fireworks AI 平台上的模型信息（名称、版本、参数、上下文长度） |
| 🗺️ **架构关系图** | 用 Mermaid 生成模型家族树、微调链、衍生关系图 |
| 📊 **性能对比图** | 用 Mermaid 或 Matplotlib 生成基准测试对比（速度、精度、成本） |
| 🧩 **技术栈图** | 展示 Fireworks AI 的推理栈、部署架构、API 网关拓扑 |
| 📈 **趋势图** | 模型发布时间线、性能演进趋势 |

## 🔍 数据来源

- **官方 API**: Fireworks AI [模型目录端点](https://api.fireworks.ai/inference/v1/models)
- **基准数据**: 公开基准测试榜单 (Open LLM Leaderboard, LMSYS Chatbot Arena)
- **文档**: Fireworks AI [官方文档](https://docs.fireworks.ai/)
- **社区**: 博客、论文、技术报告

## 🗺️ 图表类型

### 1. 模型家族树 (Mermaid)

```mermaid
graph TD
    subgraph "🔤 Base Models"
        LLaMA[LLaMA 2/3]
        MIXTRAL[Mixtral]
        QWEN[Qwen2]
    end

    subgraph "🔄 Fireworks Fine-tuned"
        FW_MIXTRAL[Fireworks-mixtral]
        FW_LLAMA[Fireworks-llama]
        FW_QWEN[Fireworks-qwen]
    end

    subgraph "🏆 Community Fine-tunes"
        LLAMA_FT[Llama-3-8B-Instruct]
        QWEN_FT[Qwen2-72B-Instruct]
    end

    LLaMA --> FW_LLAMA
    LLaMA --> LLAMA_FT
    MIXTRAL --> FW_MIXTRAL
    QWEN --> FW_QWEN
    QWEN --> QWEN_FT
```

### 2. 性能对比图 (Mermaid)

```mermaid
xychart-beta
    title "Fireworks 模型推理速度对比"
    x-axis ["Llama-3-8B", "Mixtral-8x7B", "Qwen2-72B", "DeepSeek-V2"]
    y-axis "Tokens/sec" 0 --> 200
    bar [180, 95, 45, 30]
```

### 3. 技术栈部署图 (Mermaid)

```mermaid
flowchart LR
    subgraph "📦 Client"
        A[User App]
    end

    subgraph "🌐 Fireworks API Edge"
        B[API Gateway]
        C[Load Balancer]
    end

    subgraph "⚡ Inference Layer"
        D[vLLM Engine]
        E[TensorRT-LLM]
        F[Custom Kernels]
    end

    subgraph "🗄️ Model Storage"
        G[Model Registry]
        H[S3/Object Store]
    end

    A --> B
    B --> C
    C --> D & E
    D --> F
    E --> F
    F --> G
    G --> H
```

### 4. 模型能力雷达图 (Graphviz/Matplotlib)

使用 Matplotlib 生成雷达图，从以下维度对比模型：
- 🏎️ **速度** (TTFT, TPOT)
- 📏 **上下文长度** (Context Window)
- 🎯 **准确度** (MMLU, HumanEval)
- 💰 **成本** (价格 per 1M tokens)
- 🌐 **多语言** (多语言基准表现)

## 🚀 使用示例

### 示例 1: 搜索模型

```bash
# 搜索所有模型
fireworks-graph search

# 搜索特定模型族
fireworks-graph search --family llama
fireworks-graph search --family mixtral

# 搜索带过滤
fireworks-graph search --min-params 70B --max-price 1.0
```

### 示例 2: 生成技术图谱

```text
用户: "帮我画出 Fireworks AI 上 LLaMA 家族的关系图"

Agent: (调用 fireworks-tech-graph 技能)

## 🔥 LLaMA 模型家族关系图

```mermaid
graph TD
    LLaMA2[LLaMA 2 7B/13B/70B]
    LLaMA3[LLaMA 3 8B/70B/405B]
    LLaMA2_FT[Fine-tunes: CodeLlama, Vicuna]
    LLaMA3_FT[Fine-tunes: Llama-3-Instruct, Hermes-3]

    LLaMA2 -->|Base| LLaMA3
    LLaMA2 -->|SFT/RLHF| LLaMA2_FT
    LLaMA3 -->|SFT/RLHF| LLaMA3_FT
```

Fireworks AI 目前托管了 [N] 个 LLaMA 系列模型...
```

### 示例 3: 模型性能对比

```text
用户: "对比 Fireworks 上 Mixtral 和 LLaMA-3 的性能"

Agent:

## 📊 Mixtral vs LLaMA-3 性能对比

| 指标 | Mixtral 8x7B | LLaMA-3 70B |
|:----|:------------|:------------|
| 参数量 | 46.7B (12B active) | 70B |
| 上下文 | 32K | 8K (extended 128K) |
| MMLU | 70.6 | 82.0 |
| HumanEval | 51.4 | 81.7 |
| 速度 (tok/s) | ~95 | ~35 |
| 价格 ($/1M tok) | $0.50 | $0.90 |

推理延迟对比图:
```mermaid
xychart-beta
    title "延迟对比 (ms)"
    x-axis ["Mixtral 8x7B", "LLaMA-3 70B", "Qwen2 72B"]
    y-axis "ms" 0 --> 500
    bar [180, 320, 280]
```
```

### 示例 4: 完整技术栈

```text
用户: "展示 Fireworks AI 的完整技术栈架构"

Agent:

## 🏗️ Fireworks AI 技术栈全景图

```mermaid
flowchart TB
    subgraph "Layer 1: API Layer"
        REST[REST API]
        GRPC[gRPC]
        WS[WebSocket]
    end

    subgraph "Layer 2: Serving"
        ROUTER[Request Router]
        QUOTA[Quota Manager]
        AUTH[Auth]
    end

    subgraph "Layer 3: Inference Engine"
        VLLM[vLLM]
        TRT[TensorRT-LLM]
        LMA[LLM API]
    end

    subgraph "Layer 4: Optimization"
        KV[KV Cache]
        PREFILL[Prefill]
        SPEC[Speculative Decoding]
        QUANT[Quantization]
    end

    REST --> ROUTER
    GRPC --> ROUTER
    WS --> ROUTER
    ROUTER --> QUOTA & AUTH
    QUOTA --> VLLM & TRT & LMA
    VLLM --> KV & PREFILL & SPEC & QUANT
    TRT --> KV & QUANT
```
```

## 📂 资源文件

```
fireworks-tech-graph/
├── SKILL.md
├── references/
│   ├── fireworks-models.md        # Fireworks 模型目录参考
│   ├── benchmark-data.md          # 基准测试数据参考
│   └── mermaid-templates.md       # Mermaid 图表模板
└── scripts/
    ├── fireworks_search.py        # Fireworks API 搜索
    ├── generate_graph.py          # 图表生成器
    └── benchmark_plot.py          # 性能对比绘图
```

## ⚠️ 注意事项

1. **API 限频** — Fireworks API 有速率限制，批量请求需间隔
2. **数据时效** — 模型和基准数据会更新，定期刷新缓存
3. **图表大小** — Mermaid 图表不超过 50 个节点，保持可读性
4. **Graphviz 安装** — 需要 `sudo apt install graphviz` 或等效
5. **Mermaid 兼容** — 优先使用 Mermaid（Markdown 原生支持），Graphviz 用于复杂图
6. **API Key** — 搜索模型目录需要 Fireworks API Key（仅只读权限）
7. **缓存策略** — 模型列表缓存 24 小时，基准数据缓存 7 天
