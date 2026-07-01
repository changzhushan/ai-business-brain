# 开发者指南

## 目录

- [项目结构](#项目结构)
- [开发环境](#开发环境)
- [核心模块](#核心模块)
- [添加新模型](#添加新模型)
- [添加新通讯平台](#添加新通讯平台)
- [添加新工具](#添加新工具)
- [调试技巧](#调试技巧)
- [发布流程](#发布流程)

## 项目结构

`
PanguAgent/
├── packages/
│   ├── pangu-core/        # 核心引擎 (Rust)
│   │   ├── src/
│   │   │   ├── planner/    # 任务规划器
│   │   │   ├── executor/   # 任务执行器
│   │   │   ├── memory/     # 记忆系统
│   │   │   ├── tools/      # 工具系统
│   │   │   ├── router/     # 模型路由
│   │   │   ├── sandbox/    # 安全沙箱
│   │   │   ├── transport/  # 传输层
│   │   │   ├── llm_adapter/ # LLM适配器
│   │   │   ├── messenger/  # 消息适配器
│   │   │   └── lib.rs      # 主入口
│   │   └── Cargo.toml
│   ├── pangu-cli/         # CLI 模式 (Rust)
│   ├── pangu-desktop/     # Desktop 模式 (Tauri)
│   ├── pangu-sdk/         # TypeScript SDK
│   └── pangu-plugins/     # 插件系统
├── docs/                  # 文档
├── tests/                 # 集成测试
├── scripts/               # 构建脚本
└── examples/              # 示例
`

## 开发环境

### 安装依赖

`ash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Node.js
# 从 https://nodejs.org 下载安装

# 安装 Tauri CLI
npm install -g @tauri-apps/cli

# 安装 Cargo 扩展
cargo install cargo-watch
cargo install cargo-tarpaulin
`

### 开发服务器

`ash
# 监听文件变化并重新构建
cargo watch -x 'run --package pangu-cli'

# 运行 Desktop 开发模式
cd packages/pangu-desktop
npm run dev
`

## 核心模块

### Planner（规划器）

任务规划器负责将用户请求分解为可执行的任务序列。

`
ust
pub trait Planner {
    fn plan(&self, request: &str) -> Result<TaskGraph, PlannerError>;
    fn revise(&self, graph: &TaskGraph, feedback: &ExecutionFeedback) -> Result<TaskGraph, PlannerError>;
}
`

### Executor（执行器）

任务执行器负责实际执行任务。

`
ust
pub trait Executor {
    fn execute(&self, task: &TaskNode) -> Result<ExecutionResult, ExecutorError>;
    fn execute_parallel(&self, tasks: &[TaskNode]) -> Result<Vec<ExecutionResult>, ExecutorError>;
}
`

### Memory（记忆系统）

三级记忆架构：

`
ust
pub trait Memory {
    fn store(&self, key: &str, value: Value) -> Result<(), MemoryError>;
    fn retrieve(&self, key: &str) -> Result<Option<Value>, MemoryError>;
    fn search(&self, query: &str, limit: usize) -> Result<Vec<MemoryEntry>, MemoryError>;
}
`

## 添加新模型

### 步骤

1. 在 llm_adapter/mod.rs 中添加新的 ModelProvider 变体
2. 创建新的适配器文件（如 my_model.rs）
3. 实现 LLMAdapter trait
4. 在 actory.rs 中添加工厂方法
5. 在 presets 模块中添加预设配置

### 示例

`
ust
// 1. 添加枚举变体
pub enum ModelProvider {
    // ... 现有变体
    MyModel {
        api_key: String,
        model: String,
        base_url: String,
    },
}

// 2. 创建适配器
pub struct MyModelAdapter {
    client: Client,
    config: ModelProvider,
}

impl LLMAdapter for MyModelAdapter {
    fn generate(&self, request: &GenerateRequest) -> Result<GenerateResponse, LLMError> {
        // 实现 API 调用逻辑
    }
}

// 3. 添加工厂方法
impl LLMAdapterFactory {
    pub fn create(provider: &ModelProvider) -> Result<Box<dyn LLMAdapter>, LLMError> {
        match provider {
            // ... 现有匹配
            ModelProvider::MyModel { .. } => {
                Ok(Box::new(MyModelAdapter::new(provider.clone())?))
            }
        }
    }
}
`

## 添加新通讯平台

### 步骤

1. 在 messenger/mod.rs 中添加新的 PlatformType 变体
2. 创建新的适配器文件（如 my_platform.rs）
3. 实现 MessageAdapter trait
4. 添加认证和消息处理逻辑

### 示例

`
ust
// 1. 添加平台类型
pub enum PlatformType {
    // ... 现有平台
    MyPlatform,
}

// 2. 创建适配器
pub struct MyPlatformAdapter {
    client: Client,
    config: PlatformConfig,
}

impl MessageAdapter for MyPlatformAdapter {
    fn send_message(&self, message: &Message) -> Result<MessageId, MessengerError> {
        // 实现发送逻辑
    }
    
    fn receive_message(&self, message_id: &MessageId) -> Result<Message, MessengerError> {
        // 实现接收逻辑
    }
}
`

## 添加新工具

### 步骤

1. 在 	ools/mod.rs 中定义新工具
2. 实现 Tool trait
3. 注册到工具管理器

### 示例

`
ust
pub struct MyTool {
    name: String,
    description: String,
}

impl Tool for MyTool {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn description(&self) -> &str {
        &self.description
    }
    
    fn schema(&self) -> JsonSchema {
        // 定义输入输出 schema
    }
    
    fn execute(&self, input: Value) -> Result<Value, ToolError> {
        // 实现工具逻辑
    }
}
`

## 调试技巧

### 启用详细日志

`ash
# 设置日志级别
export RUST_LOG=debug
pangu run \"your task\"
`

### 使用调试器

`ash
# 使用 cargo-debug
cargo install cargo-debug
cargo run --package pangu-cli
`

### 性能分析

`ash
# 使用 cargo-flamegraph
cargo install flamegraph
cargo flamegraph --package pangu-cli
`

## 发布流程

### 版本号规范

遵循 [Semantic Versioning](https://semver.org/)：

`
主版本.次版本.修订版本
1.2.3
`

### 发布步骤

1. 更新版本号
2. 更新 CHANGELOG.md
3. 运行完整测试套件
4. 构建各平台安装包
5. 创建 GitHub Release
6. 发布到包管理器（Cargo/npm）

### 构建脚本

`ash
# 构建所有平台
./scripts/build-all.sh

# 构建特定平台
./scripts/build-windows.sh
./scripts/build-macos.sh
./scripts/build-linux.sh
./scripts/build-harmonyos.sh
`

## 常见问题

### Q: 如何添加新的配置选项？

A: 在 AgentConfig 结构体中添加新字段，并在配置文件中添加相应配置项。

### Q: 如何处理异步操作？

A: 使用 Tokio 运行时，确保所有 I/O 操作都是异步的。

### Q: 如何测试网络相关的代码？

A: 使用 mockito 或 wiremock 创建 mock 服务器。

## 获取帮助

- 查看文档：https://docs.pangu-agent.dev
- 提交 Issue：https://github.com/pangu-agent/pangu-agent/issues
- 加入 Discord：https://discord.gg/pangu-agent


