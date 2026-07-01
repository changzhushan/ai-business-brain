# PanguAgent 架构设计文档

版本：v0.1.0
最后更新：2026-06-30

---

## 1. 架构总览

PanguAgent 采用分层架构设计，从外到内分为五个层次：

Presentation Layer:
  CLI Mode (ink!) | Desktop Mode (Tauri) | Web API (Axum)

Application Layer:
  Task Management | Session Control | Plugin Orchestration

Core Layer:
  Planner | Executor | Memory | Tools | Router | Sandbox

Transport Layer:
  Stdio | TCP | HTTP | gRPC | WebSocket

Platform Abstraction Layer (PAL):
  Windows | macOS | Linux | HarmonyOS

---

## 2. 核心模块详解

### 2.1 Planner（规划器）

负责将用户请求分解为可执行的任务序列。

核心接口：
- plan(request) -> TaskGraph：生成任务执行图
- revise(graph, feedback) -> TaskGraph：根据执行反馈调整计划

任务图节点包含：
- id：唯一标识
- action：行动类型
- dependencies：依赖节点列表
- tools：所需工具列表
- timeout：超时时间

### 2.2 Executor（执行器）

支持三种执行模式：
- 串行执行：按依赖顺序逐个执行
- 并行执行：无依赖节点并发执行
- 条件分支：根据结果动态决定下一步

### 2.3 Memory（记忆系统）

三级记忆架构：

L1 短期记忆：
  存储后端：内存
  检索方式：直接访问
  示例：当前会话上下文

L2 长期记忆：
  存储后端：SQLite + ChromaDB
  检索方式：向量相似度
  示例：历史任务结果

L3 经验记忆：
  存储后端：文件系统（Markdown）
  检索方式：全文搜索
  示例：最佳实践文档

### 2.4 Tools（工具系统）

每个工具都有明确的输入输出契约：
- name：工具名称
- description：工具描述
- schema：JSON Schema 输入验证
- execute：执行逻辑
- validate：输入校验

### 2.5 Router（模型路由）

支持的模型提供商：
- Ollama：本地部署模型
- Claude：Anthropic API
- OpenAI：OpenAI API
- Custom：自定义端点

路由策略：
- 简单任务使用小模型（如 gpt-4o-mini）
- 复杂任务使用大模型（如 claude-sonnet）
- 支持故障自动切换到备用模型

---

## 3. 跨平台抽象层（PAL）

PAL 层屏蔽各操作系统差异，提供统一的系统调用接口。

Platform trait 包含：
- os_name：操作系统名称
- file_system：文件系统操作
- process_manager：进程管理
- network：网络操作
- clipboard：剪贴板
- shell：Shell 执行

各平台实现：
- WindowsPlatform
- MacOsPlatform
- LinuxPlatform
- HarmonyOsPlatform

---

## 4. 数据传输协议

### 4.1 内部通信

采用 JSON-RPC 2.0 作为内部通信协议。

### 4.2 外部接口

- CLI 模式：Stdio 管道
- Desktop 模式：Tauri 事件总线
- Web API 模式：RESTful + WebSocket
- 插件模式：gRPC

---

## 5. 安全架构

### 5.1 沙箱机制

隔离级别：
- Process：进程级隔离
- Container：容器级隔离
- VM：虚拟机级隔离

资源限制：
- 超时时间
- 最大内存
- 网络访问控制
- 文件访问策略

### 5.2 权限模型

基于 RBAC（Role-Based Access Control）：

Reader 角色：文件只读，无网络/进程/系统权限
Writer 角色：文件读写，无网络/进程/系统权限
Operator 角色：文件读写 + 受限网络 + 允许进程执行 + 受限系统修改
Admin 角色：完全权限

---

## 6. 插件系统架构

### 6.1 插件生命周期

Install -> Validate -> Register -> Load -> Execute -> Uninstall

### 6.2 插件接口

- metadata：插件元数据
- register_tools：注册工具
- register_skills：注册技能
- on_load：加载回调
- on_unload：卸载回调

---

## 7. 部署架构

### 7.1 CLI 部署

通过 Cargo 安装：
cargo install pangu-agent

或通过预编译二进制：
curl -fsSL https://pangu-agent.dev/install.sh | bash

### 7.2 Desktop 部署

Windows: pangu-agent-x64.msi (~25MB)
macOS: pangu-agent-arm64.dmg (~30MB)
Linux: pangu-agent-x86_64.AppImage (~35MB)
HarmonyOS: pangu-agent-release.hap (~40MB)

### 7.3 服务端部署

支持 Docker Compose 部署，配置模型提供商和端点。

---

本文档持续更新，最新架构请以 main 分支为准。


