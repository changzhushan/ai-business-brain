//! Anthropic Claude适配器实现
//! 支持模型：Claude 3 Opus, Claude 3 Sonnet, Claude 3 Haiku, Claude 3.5 Sonnet, Claude 4 Opus等


use reqwest::Client;
use serde_json::json;

pub struct AnthropicAdapter {
    client: Client,
    config: ModelProvider,
    api_version: String,
}

impl AnthropicAdapter {
    pub fn new(config: ModelProvider) -> super::Result<Self> {
        Ok(Self {
            client: Client::new(),
            config,
            api_version: "vertex-2023-10-16".to_string(),
        })
    }
    
    fn get_api_key(&self) -> super::Result<String> {
        match &self.config {
            ModelProvider::Anthropic { api_key, .. } => Ok(api_key.clone()),
            _ => Err(LLMError::InternalError("Invalid config type".to_string())),
        }
    }
    
    fn get_model(&self) -> super::Result<String> {
        match &self.config {
            ModelProvider::Anthropic { model, .. } => Ok(model.clone()),
            _ => Err(LLMError::InternalError("Invalid config type".to_string())),
        }
    }
    
    fn build_request(&self, req: &GenerateRequest) -> super::Result<serde_json::Value> {
        let mut body = json!({
            "model": self.get_model()?,
            "max_tokens": req.max_tokens.unwrap_or(2048),
            "messages": req.messages.iter().map(|m| {
                let mut msg = json!({
                    "role": match m.role {
                        MessageRole::System => "user",
                        _ => m.role.to_string().as_str(),
                    },
                    "content": [{
                        "type": "text",
                        "text": m.content,
                    }],
                });
                if let Some(tool_calls) = &m.tool_calls {
                    // Handle tool calls for Anthropic format
                }
                msg
            }).collect::<Vec<_>>(),
        });
        
        if let Some(temp) = req.temperature {
            body["temperature"] = json!(temp);
        }
        if let Some(top_p) = req.top_p {
            body["top_p"] = json!(top_p);
        }
        if let Some(stop) = &req.stop_sequences {
            body["stop_sequences"] = json!(stop);
        }
        if let Some(system_msg) = req.messages.iter().find(|m| m.role == MessageRole::System) {
            body["system"] = json!(system_msg.content);
        }
        
        Ok(body)
    }
}

impl LLMAdapter for AnthropicAdapter {
    fn generate(&self, request: &GenerateRequest) -> super::Result<GenerateResponse> {
        let body = self.build_request(request)?;
        let api_key = self.get_api_key()?;
        
        let response = self.client.post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&body)
            .send().map_err(|e| LLMError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(LLMError::RequestError(response.text().map_err(|e| LLMError::NetworkError(e.to_string()))?));
        }
        
        // TODO: 解析Anthropic响应格式
        Err(LLMError::InternalError("Anthropic response parsing not implemented".to_string()))
    }
    
    fn generate_stream(&self, request: &GenerateRequest) -> super::Result<Box<dyn Iterator<Item = super::Result<StreamChunk>> + Send>> {
        Err(LLMError::InternalError("Stream not implemented".to_string()))
    }
    
    fn embed(&self, _texts: Vec<String>) -> super::Result<Vec<Vec<f32>>> {
        Err(LLMError::InternalError("Anthropic does not support embeddings".to_string()))
    }
    
    fn health_check(&self) -> super::Result<()> {
        Ok(())
    }
    
    fn get_usage(&self) -> Usage {
        Usage {
            prompt_tokens: 0,
            completion_tokens: 0,
            total_tokens: 0,
        }
    }
}




