//! LLM适配器模块
//! 支持全球所有主流大模型

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// 支持的模型提供商枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ModelProvider {
    OpenAI { api_key: String, model: String, base_url: Option<String> },
    Anthropic { api_key: String, model: String },
    Google { api_key: String, model: String },
    Ollama { base_url: String, model: String },
    Qwen { api_key: String, model: String },
    DeepSeek { api_key: String, model: String },
    Custom { name: String, base_url: String, api_key: String, model: String },
}

impl ModelProvider {
    pub fn model_name(&self) -> String {
        match self {
            Self::OpenAI { model, .. } |
            Self::Anthropic { model, .. } |
            Self::Google { model, .. } |
            Self::Ollama { model, .. } |
            Self::Qwen { model, .. } |
            Self::DeepSeek { model, .. } |
            Self::Custom { model, .. } => model.clone(),
        }
    }

    pub fn provider_name(&self) -> String {
        match self {
            Self::OpenAI { .. } => "OpenAI".into(),
            Self::Anthropic { .. } => "Anthropic".into(),
            Self::Google { .. } => "Google".into(),
            Self::Ollama { .. } => "Ollama".into(),
            Self::Qwen { .. } => "Qwen".into(),
            Self::DeepSeek { .. } => "DeepSeek".into(),
            Self::Custom { name, .. } => name.clone(),
        }
    }

    pub fn is_openai_compatible(&self) -> bool {
        matches!(self, Self::OpenAI { .. } | Self::Qwen { .. } | Self::DeepSeek { .. })
    }

    pub fn is_local(&self) -> bool {
        matches!(self, Self::Ollama { .. })
    }
}

/// 消息结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
    pub name: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum MessageRole { System, User, Assistant, Tool }

impl std::fmt::Display for MessageRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageRole::System => write!(f, "system"),
            MessageRole::User => write!(f, "user"),
            MessageRole::Assistant => write!(f, "assistant"),
            MessageRole::Tool => write!(f, "tool"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall { pub id: String, pub r#type: String, pub function: FunctionCall }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall { pub name: String, pub arguments: String }

/// 生成请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateRequest {
    pub messages: Vec<Message>,
    pub model: String,
    pub temperature: Option<f64>,
    pub max_tokens: Option<usize>,
    pub top_p: Option<f64>,
    pub frequency_penalty: Option<f64>,
    pub presence_penalty: Option<f64>,
    pub stop_sequences: Option<Vec<String>>,
    pub stream: bool,
    pub tools: Option<Vec<ToolDefinition>>,
    pub tool_choice: Option<ToolChoice>,
    pub response_format: Option<ResponseFormat>,
    pub seed: Option<u64>,
    pub metadata: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition { pub r#type: String, pub function: FunctionDefinition }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDefinition { pub name: String, pub description: String, pub parameters: Value }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToolChoice { Auto, Required, Named(String) }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResponseFormat { Text, JSON }

impl Default for GenerateRequest {
    fn default() -> Self {
        Self {
            messages: vec![],
            model: "".into(),
            temperature: Some(0.7),
            max_tokens: Some(2048),
            top_p: Some(1.0),
            frequency_penalty: Some(0.0),
            presence_penalty: Some(0.0),
            stop_sequences: None,
            stream: false,
            tools: None,
            tool_choice: None,
            response_format: None,
            seed: None,
            metadata: None,
        }
    }
}

/// 生成响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<Choice>,
    pub usage: Usage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    pub index: usize,
    pub message: Message,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub total_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamChunk {
    pub delta: Message,
    pub finish_reason: Option<String>,
    pub usage: Option<Usage>,
}

/// LLM适配器Trait
pub trait LLMAdapter: Send + Sync {
    fn generate(&self, request: &GenerateRequest) -> Result<GenerateResponse>;
    fn generate_stream(&self, request: &GenerateRequest) -> Result<Box<dyn Iterator<Item = Result<StreamChunk>> + Send>>;
    fn embed(&self, texts: Vec<String>) -> Result<Vec<Vec<f32>>>;
    fn health_check(&self) -> Result<()>;
    fn get_usage(&self) -> Usage;
}

/// LLM错误
#[derive(Debug, thiserror::Error)]
pub enum LLMError {
    #[error("API request failed: {0}")]
    RequestError(String),
    #[error("Authentication failed: {0}")]
    AuthError(String),
    #[error("Rate limit exceeded: {0}")]
    RateLimit(String),
    #[error("Model not found: {0}")]
    ModelNotFound(String),
    #[error("Invalid response: {0}")]
    InvalidResponse(String),
    #[error("Timeout")]
    Timeout,
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),
    #[error("Internal error: {0}")]
    InternalError(String),
}

pub type Result<T> = std::result::Result<T, LLMError>;

/// 预置模型工厂
pub mod presets {
    use super::*;

    pub fn gpt_4_turbo(api_key: String) -> ModelProvider {
        ModelProvider::OpenAI { api_key, model: "gpt-4-turbo".into(), base_url: None }
    }

    pub fn gpt_3_5_turbo(api_key: String) -> ModelProvider {
        ModelProvider::OpenAI { api_key, model: "gpt-3.5-turbo".into(), base_url: None }
    }

    pub fn claude_3_5_sonnet(api_key: String) -> ModelProvider {
        ModelProvider::Anthropic { api_key, model: "claude-3-5-sonnet-20241022".into() }
    }

    pub fn ollama(model: String, base_url: Option<String>) -> ModelProvider {
        ModelProvider::Ollama {
            base_url: base_url.unwrap_or("http://localhost:11434".into()),
            model,
        }
    }

    pub fn qwen(api_key: String, model: Option<String>) -> ModelProvider {
        ModelProvider::Qwen {
            api_key,
            model: model.unwrap_or("qwen-plus".into()),
        }
    }

    pub fn deepseek(api_key: String, model: Option<String>) -> ModelProvider {
        ModelProvider::DeepSeek {
            api_key,
            model: model.unwrap_or("deepseek-chat".into()),
        }
    }
}

/// 模型能力描述
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelCapability {
    pub name: String,
    pub provider: String,
    pub max_tokens: usize,
    pub supports_tools: bool,
    pub supports_images: bool,
    pub supports_code_interpreter: bool,
    pub supports_functions: bool,
    pub supports_streaming: bool,
    pub supports_embeddings: bool,
    pub speed: ModelSpeed,
    pub cost_per_1m_tokens: CostInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModelSpeed { Instant, Fast, Normal, Slow, VerySlow }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostInfo { pub prompt: f64, pub completion: f64 }

pub fn get_model_capabilities(model_name: &str) -> Option<ModelCapability> {
    match model_name {
        "gpt-4o" | "gpt-4o-2024-05-13" => Some(ModelCapability {
            name: "GPT-4o".into(), provider: "OpenAI".into(), max_tokens: 128000,
            supports_tools: true, supports_images: true, supports_code_interpreter: true,
            supports_functions: true, supports_streaming: true, supports_embeddings: false,
            speed: ModelSpeed::Fast,
            cost_per_1m_tokens: CostInfo { prompt: 2.5, completion: 10.0 },
        }),
        "gpt-3.5-turbo" => Some(ModelCapability {
            name: "GPT-3.5 Turbo".into(), provider: "OpenAI".into(), max_tokens: 16385,
            supports_tools: true, supports_images: false, supports_code_interpreter: false,
            supports_functions: true, supports_streaming: true, supports_embeddings: true,
            speed: ModelSpeed::Fast,
            cost_per_1m_tokens: CostInfo { prompt: 0.5, completion: 1.5 },
        }),
        "claude-3-5-sonnet-20241022" => Some(ModelCapability {
            name: "Claude 3.5 Sonnet".into(), provider: "Anthropic".into(), max_tokens: 200000,
            supports_tools: true, supports_images: true, supports_code_interpreter: false,
            supports_functions: true, supports_streaming: true, supports_embeddings: false,
            speed: ModelSpeed::Fast,
            cost_per_1m_tokens: CostInfo { prompt: 3.0, completion: 15.0 },
        }),
        "qwen-plus" | "qwen-turbo" | "qwen-max" => Some(ModelCapability {
            name: "通义千问".into(), provider: "阿里云".into(), max_tokens: 32000,
            supports_tools: true, supports_images: true, supports_code_interpreter: true,
            supports_functions: true, supports_streaming: true, supports_embeddings: true,
            speed: ModelSpeed::Fast,
            cost_per_1m_tokens: CostInfo { prompt: 0.04, completion: 0.12 },
        }),
        "deepseek-chat" => Some(ModelCapability {
            name: "DeepSeek".into(), provider: "DeepSeek".into(), max_tokens: 128000,
            supports_tools: true, supports_images: false, supports_code_interpreter: false,
            supports_functions: true, supports_streaming: true, supports_embeddings: true,
            speed: ModelSpeed::Fast,
            cost_per_1m_tokens: CostInfo { prompt: 0.14, completion: 0.28 },
        }),
        _ => None,
    }
}