# API 参考文档

## 目录

- [核心 API](#核心-api)
- [LLM 适配器 API](#llm-适配器-api)
- [消息适配器 API](#消息适配器-api)
- [工具 API](#工具-api)
- [记忆 API](#记忆-api)
- [插件 API](#插件-api)
- [TypeScript SDK](#typescript-sdk)

## 核心 API

### Agent 结构体

`
ust
pub struct Agent {
    pub config: AgentConfig,
    pub id: String,
    pub role: AgentRole,
}

impl Agent {
    pub fn new(config: AgentConfig, id: String, role: AgentRole) -> Self;
    pub fn default() -> Self;
    pub fn run(&self, request: &str) -> Result<ExecutionResult>;
    pub fn chat(&self, message: &str) -> Result<ChatResponse>;
}
`

### AgentConfig

`
ust
pub struct AgentConfig {
    pub default_model: String,
    pub memory_path: String,
    pub tool_timeout_secs: u64,
    pub max_retries: u32,
    pub enable_sandbox: bool,
    pub embedding_model: String,
    pub max_tokens: usize,
}
`

## LLM 适配器 API

### ModelProvider 枚举

`
ust
pub enum ModelProvider {
    // 国际模型
    OpenAI { api_key: String, model: String, ... },
    Anthropic { api_key: String, model: String, ... },
    Google { api_key: String, model: String, ... },
    
    // 国内模型
    Qwen { api_key: String, model: String, ... },
    Ernie { api_key: String, secret_key: String, ... },
    ChatGLM { api_key: String, model: String, ... },
    
    // 本地部署
    Ollama { base_url: String, model: String, ... },
    vLLM { base_url: String, api_key: String, ... },
    
    // 自定义
    Custom { name: String, base_url: String, ... },
}
`

### GenerateRequest

`
ust
pub struct GenerateRequest {
    pub messages: Vec<Message>,
    pub model: String,
    pub temperature: Option<f32>,
    pub max_tokens: Option<usize>,
    pub top_p: Option<f32>,
    pub tools: Option<Vec<ToolDefinition>>,
    pub stream: bool,
}
`

### GenerateResponse

`
ust
pub struct GenerateResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<Choice>,
    pub usage: Usage,
}
`

## 消息适配器 API

### Message 结构体

`
ust
pub struct Message {
    pub id: String,
    pub type_: MessageType,
    pub content: String,
    pub sender: SenderInfo,
    pub recipient: RecipientInfo,
    pub timestamp: u64,
    pub attachments: Vec<Attachment>,
}
`

### MessageAdapter Trait

`
ust
pub trait MessageAdapter {
    fn send_message(&self, message: &Message) -> Result<MessageId, MessengerError>;
    fn receive_message(&self, message_id: &MessageId) -> Result<Message, MessengerError>;
    fn subscribe(&self, callback: Box<dyn Fn(Message) + Send>) -> Result<SubscriptionId, MessengerError>;
}
`

## 工具 API

### Tool Trait

`
ust
pub trait Tool {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn schema(&self) -> JsonSchema;
    fn execute(&self, input: Value) -> Result<Value, ToolError>;
    fn validate(&self, input: Value) -> Result<(), ToolError>;
}
`

## 记忆 API

### Memory Trait

`
ust
pub trait Memory {
    fn store(&self, key: &str, value: Value) -> Result<(), MemoryError>;
    fn retrieve(&self, key: &str) -> Result<Option<Value>, MemoryError>;
    fn search(&self, query: &str, limit: usize) -> Result<Vec<MemoryEntry>, MemoryError>;
    fn delete(&self, key: &str) -> Result<(), MemoryError>;
}
`

## 插件 API

### Plugin Trait

`
ust
pub trait Plugin {
    fn metadata(&self) -> PluginMetadata;
    fn register_tools(&self, registry: &mut ToolRegistry);
    fn register_skills(&self, registry: &mut SkillRegistry);
    fn on_load(&mut self) -> Result<()>;
    fn on_unload(&mut self) -> Result<()>;
}
`

## TypeScript SDK

### 安装

`ash
npm install @pangu-agent/sdk
`

### 基本用法

`	ypescript
import { Agent, ModelProvider } from '@pangu-agent/sdk';

// 创建 Agent
const agent = new Agent({
  model: ModelProvider.OpenAI,
  apiKey: 'your-api-key',
  modelName: 'gpt-4'
});

// 执行任务
const result = await agent.run('分析这份销售数据');
console.log(result);

// 多轮对话
await agent.chat('你好');
await agent.chat('帮我写一段代码');
`

### API 参考

#### Agent 类

`	ypescript
class Agent {
  constructor(config: AgentConfig);
  run(task: string): Promise<ExecutionResult>;
  chat(message: string): Promise<ChatResponse>;
  setModel(model: ModelProvider): void;
  getMemory(): MemoryStore;
}
`

#### ModelProvider 枚举

`	ypescript
enum ModelProvider {
  OpenAI = 'openai',
  Anthropic = 'anthropic',
  Google = 'google',
  Qwen = 'qwen',
  Ernie = 'ernie',
  Ollama = 'ollama',
  // ... 更多
}
`

## 错误处理

### 错误类型

`
ust
pub enum LLMError {
    RequestError(String),
    AuthError(String),
    RateLimit(String),
    ModelNotFound(String),
    Timeout(Duration),
}

pub enum MessengerError {
    PlatformNotSupported(String),
    AuthFailed(String),
    RateLimit(String),
    NetworkError(String),
}
`

### 错误处理最佳实践

`
ust
// 使用 Result 类型
fn safe_operation() -> Result<Output, Error> {
    // 实现
}

// 使用 ? 运算符
async fn async_operation() -> Result<Output, Error> {
    let result = potentially_failing_operation()?;
    Ok(result)
}
`

## 示例代码

### 基本 Agent 使用

`
ust
use pangu_core::{Agent, AgentConfig, AgentRole};

fn main() {
    let config = AgentConfig::default();
    let agent = Agent::new(config, \"agent-1\".to_string(), AgentRole::Orchestrator);
    
    let result = agent.run(\"分析这份数据\").unwrap();
    println!(\"Result: {}\", result.output);
}
`

### 多模型路由

`
ust
use pangu_core::{LLMManager, ModelProvider, presets};

fn main() {
    let mut manager = LLMManager::new();
    
    // 添加多个模型
    manager.add_provider(
        \"gpt-4\".to_string(),
        presets::gpt4turbo(\"your-api-key\".to_string())
    ).unwrap();
    
    manager.add_provider(
        \"claude\".to_string(),
        presets::claude35sonnet(\"your-api-key\".to_string())
    ).unwrap();
    
    // 设置默认模型
    manager.set_default(\"gpt-4\").unwrap();
    
    // 使用默认模型
    let response = manager.generate(&request).unwrap();
}
`

## 获取帮助

- 查看文档：https://docs.pangu-agent.dev
- 提交 Issue：https://github.com/pangu-agent/pangu-agent/issues
- 加入 Discord：https://discord.gg/pangu-agent


