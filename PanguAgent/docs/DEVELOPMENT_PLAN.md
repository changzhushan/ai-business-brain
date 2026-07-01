# PanguAgent 开发方案

> **项目名称：** PanguAgent（盘古Agent）
> **版本：** v0.1.0-draft
> **创建日期：** 2026-06-30
> **状态：** 方案设计阶段

---

## 一、项目概述

### 1.1 项目愿景

构建一个**全平台、开源、模块化**的 AI Agent 运行时框架，支持 CLI 命令行模式和桌面 GUI 模式，原生兼容 Windows、macOS、Linux 和 HarmonyOS（鸿蒙）四大操作系统。

### 1.2 核心目标

| 目标 | 描述 | 优先级 |
|------|------|--------|
| 跨平台兼容 | 一次编写，四端运行 | P0 |
| CLI + Desktop 双模式 | 开发者用 CLI，普通用户用 Desktop | P0 |
| 插件化架构 | 工具、技能、记忆系统均可热插拔 | P0 |
| 多模型路由 | 支持 Ollama 本地模型 + 云端 API 无缝切换 | P1 |
| 安全沙箱 | 工具执行隔离，防止恶意操作 | P1 |
| 开放协议 | 定义标准 Agent 通信协议，便于第三方集成 | P1 |

### 1.3 竞品分析

| 特性 | PanguAgent | LangChain | AutoGen | CrewAI | Open Interpreter |
|------|-----------|-----------|---------|--------|-----------------|
| 跨平台 | ✅ Win/Mac/Linux/HarmonyOS | ❌ 主要 Linux/Mac | ❌ Python only | ❌ Python only | ❌ Win/Mac/Linux |
| CLI 模式 | ✅ 原生 | ⚠️ 需封装 | ❌ | ❌ | ✅ |
| Desktop GUI | ✅ 原生 | ❌ | ❌ | ❌ | ❌ |
| 插件系统 | ✅ 热插拔 | ⚠️ 较松散 | ❌ | ❌ | ❌ |
| 鸿蒙支持 | ✅ 原生 | ❌ | ❌ | ❌ | ❌ |
| 本地模型 | ✅ Ollama/Claude API | ⚠️ 需配置 | ⚠️ | ⚠️ | ✅ |
| 开源协议 | Apache 2.0 | MIT | MIT | MIT | GPL-3.0 |
| 学习曲线 | 中等 | 高 | 高 | 中 | 低 |

---

## 二、技术架构设计

### 2.1 整体架构

`
┌─────────────────────────────────────────────────────────┐
│                    PanguAgent Runtime                    │
├─────────────────────────────────────────────────────────┤
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌────────┐ │
│  │  CLI     │  │ Desktop  │  │ Web API  │  │ Plugin │ │
│  │  Mode    │  │  Mode    │  │  Server  │  │ Hub    │ │
│  └────┬─────┘  └────┬─────┘  └────┬─────┘  └───┬────┘ │
│       │              │             │             │       │
│  ┌────┴──────────────┴─────────────┴─────────────┴────┐ │
│  │              Core Engine (核心引擎)                 │ │
│  ├───────────────────────────────────────────────────┤ │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌────────┐ │ │
│  │  │ Planner │ │ Executor│ │ Memory  │ │ Tools  │ │ │
│  │  │ (规划器)│ │ (执行器)│ │ (记忆)  │ │ (工具) │ │ │
│  │  └─────────┘ └─────────┘ └─────────┘ └────────┘ │ │
│  └───────────────────────────────────────────────────┘ │
│       │              │             │             │       │
│  ┌────┴──────────────┴─────────────┴─────────────┴────┐ │
│  │           Transport Layer (传输层)                  │ │
│  ├───────────────────────────────────────────────────┤ │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌────────┐ │ │
│  │  │  Stdio  │ │  TCP    │ │  HTTP   │ │ gRPC   │ │ │
│  │  └─────────┘ └─────────┘ └─────────┘ └────────┘ │ │
│  └───────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│  Platform Abstraction Layer (PAL)                       │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐          │
│  │Windows │ │ macOS  │ │ Linux  │ │Harmony │          │
│  └────────┘ └────────┘ └────────┘ └────────┘          │
└─────────────────────────────────────────────────────────┘
`

### 2.2 核心技术栈

| 层级 | 技术选型 | 理由 |
|------|---------|------|
| **核心语言** | Rust + TypeScript | Rust 保证性能和内存安全，TS 提供类型安全的上层接口 |
| **CLI 框架** | Clap (Rust) + Ink! | 高性能终端交互 |
| **Desktop GUI** | Tauri 2.0 (Rust + Web) | 轻量级桌面应用，比 Electron 小 10 倍 |
| **Web API** | Axum (Rust) | 异步 HTTP 框架 |
| **包管理器** | Cargo (Rust) + npm (TS) | 双语言协同 |
| **构建系统** | Cargo + Turborepo | 统一构建流程 |
| **测试框架** | Rust: cargo-test, TS: Vitest | 原生测试支持 |
| **CI/CD** | GitHub Actions | 自动化构建多平台包 |
| **打包工具** | AppImage/Flatpak (Linux), DMG (Mac), MSI (Win), HAP (HarmonyOS) | 各平台原生格式 |

### 2.3 模块划分

`
PanguAgent/
├── packages/
│   ├── pangu-core/          # 核心引擎 (Rust)
│   │   ├── src/
│   │   │   ├── planner/     # 任务规划器
│   │   │   ├── executor/    # 任务执行器
│   │   │   ├── memory/      # 记忆系统
│   │   │   ├── tools/       # 工具注册与调度
│   │   │   └── transport/   # 传输层
│   │   └── Cargo.toml
│   ├── pangu-cli/           # CLI 模式 (Rust)
│   │   ├── src/
│   │   └── Cargo.toml
│   ├── pangu-desktop/       # Desktop 模式 (Tauri)
│   │   ├── src-tauri/       # Rust 后端
│   │   ├── src/             # Web 前端 (Vue/React)
│   │   └── package.json
│   ├── pangu-sdk/           # TypeScript SDK
│   │   ├── src/
│   │   └── package.json
│   └── pangu-plugins/       # 插件系统
│       ├── sdk/             # 插件开发 SDK
│       └── registry/        # 插件市场
├── src/                     # 共享代码
├── docs/                    # 文档
├── tests/                   # 集成测试
├── scripts/                 # 构建脚本
├── ci/                      # CI 配置
├── config/                  # 配置文件模板
└── examples/                # 示例项目
`

---

## 三、核心功能设计

### 3.1 记忆系统 (Memory)

采用三层记忆架构：

| 层级 | 类型 | 存储方式 | 生命周期 |
|------|------|---------|---------|
| L1 | 短期记忆 | 会话内上下文 | 单次会话 |
| L2 | 长期记忆 | SQLite + 向量数据库 | 持久化 |
| L3 | 经验记忆 | 文件系统 (Markdown/JSON) | 永久 |

### 3.2 工具系统 (Tools)

- **内置工具：** 文件读写、代码执行、网页搜索、API 调用
- **插件工具：** 通过插件系统扩展
- **安全沙箱：** 每个工具在独立沙箱中执行

### 3.3 模型路由 (Router)

支持动态切换 AI 模型后端：

```yaml
# .pangu/config.yaml
models:
  primary: ollama   # 默认本地模型
  fallback: claude  # 云端备用
  routing:
    simple_tasks: gpt-4o-mini    # 简单任务用小模型
    complex_tasks: claude-sonnet # 复杂任务用大模型
`

---

## 四、开发里程碑

### Phase 1: 基础架构 (Week 1-4)
- [ ] 完成 Cargo workspace 配置
- [ ] 实现核心引擎骨架 (planner/executor/memory)
- [ ] CLI 模式基础交互
- [ ] 单元测试覆盖率 > 80%

### Phase 2: 跨平台适配 (Week 5-8)
- [ ] Tauri Desktop 应用开发
- [ ] Windows 原生支持完善
- [ ] macOS/Darwin 适配
- [ ] Linux (Ubuntu/Fedora) 适配

### Phase 3: HarmonyOS 适配 (Week 9-12)
- [ ] ArkTS 客户端开发
- [ ] HarmonyOS SDK 集成
- [ ] 鸿蒙分布式能力对接

### Phase 4: 插件生态 (Week 13-16)
- [ ] 插件 SDK 发布
- [ ] 插件市场雏形
- [ ] 首批官方插件

### Phase 5: 打包发布 (Week 17-20)
- [ ] CI/CD 流水线搭建
- [ ] 四平台安装包制作
- [ ] 文档完善
- [ ] 开源发布

---

## 五、多平台打包方案

### 5.1 打包工具矩阵

| 平台 | 格式 | 工具 | 输出 |
|------|------|------|------|
| Windows | MSI/EXE | NSIS / WiX | pangu-agent-x64.msi |
| macOS | DMG | create-dmg | pangu-agent-arm64.dmg |
| Linux | AppImage/DEB | AppImageKit | pangu-agent-x86_64.AppImage |
| HarmonyOS | HAP | DevEco Studio | pangu-agent-release.hap |

### 5.2 CI/CD 流水线

```yaml
# .github/workflows/release.yml
name: Release
on:
  release:
    types: [published]

jobs:
  build-windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo build --release
      - run: ./scripts/package/windows.ps1

  build-macos:
    runs-on: macos-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo build --release
      - run: ./scripts/package/macos.sh

  build-linux:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo build --release
      - run: ./scripts/package/linux.sh

  build-harmonyos:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: ./scripts/package/harmonyos.sh
`

---

## 六、安全与合规

| 类别 | 措施 |
|------|------|
| 代码执行沙箱 | 每个工具调用在独立进程/容器内执行 |
| 权限控制 | 基于角色的工具访问权限 |
| 数据加密 | 本地记忆数据 AES-256 加密存储 |
| 网络通信 | TLS 1.3 强制加密 |
| 审计日志 | 所有工具调用记录不可篡改日志 |

---

## 七、后续演进路线

1. **v0.2** — 支持多人协作 Agent
2. **v0.3** — 可视化 Agent 编排界面
3. **v0.4** — 插件市场正式上线
4. **v1.0** — 生产级稳定版本

---

*本文档为开发方案草案，将在开发过程中持续迭代更新。*


