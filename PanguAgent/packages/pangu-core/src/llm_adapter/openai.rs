//! OpenAI适配器实现


use reqwest::Client;
use serde_json::json;

pub struct OpenAIAdapter {
    client: Client,
    config: ModelProvider,
    base_url: String,
}

impl OpenAIAdapter {
    pub fn new(config: ModelProvider) -> super::Result<Self> {
        let base_url = match &config {
            ModelProvider::OpenAI { base_url, .. } => base_url.clone().unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
            _ => return Err(LLMError::InternalError("Invalid config type".into())),
        };
        Ok(Self { client: Client::new(), config, base_url })
    }
    
    fn get_api_key(&self) -> super::Result<String> {
        match &self.config { ModelProvider::OpenAI { api_key, .. } => Ok(api_key.clone()), _ => Err(LLMError::InternalError("Not OpenAI config".into())) }
    }
    
    fn get_model(&self) -> super::Result<String> {
        match &self.config { ModelProvider::OpenAI { model, .. } => Ok(model.clone()), _ => Err(LLMError::InternalError("Not OpenAI config".into())) }
    }
    
    fn build_request(&self, req: &GenerateRequest) -> super::Result<serde_json::Value> {
        let mut body = json!({ "model": self.get_model()?, "messages": req.messages.iter().map(|m| {
            let mut msg = json!({ "role": m.role.to_string(), "content": m.content });
            if let Some(name) = &m.name { msg["name"] = json!(name); }
            if let Some(tc) = &m.tool_calls { msg["tool_calls"] = json!(tc); }
            if let Some(tcid) = &m.tool_call_id { msg["tool_call_id"] = json!(tcid); }
            msg
        }).collect::<Vec<_>>() });
        if let Some(t) = req.temperature { body["temperature"] = json!(t); }
        if let Some(mt) = req.max_tokens { body["max_tokens"] = json!(mt); }
        if let Some(tp) = req.top_p { body["top_p"] = json!(tp); }
        if let Some(fp) = req.frequency_penalty { body["frequency_penalty"] = json!(fp); }
        if let Some(pp) = req.presence_penalty { body["presence_penalty"] = json!(pp); }
        if let Some(s) = &req.stop_sequences { body["stop"] = json!(s); }
        if req.stream { body["stream"] = json!(true); }
        if let Some(refs) = &req.response_format { body["response_format"] = json!({"type": if matches!(refs, ResponseFormat::JSON) { "json_object" } else { "text" }}); }
        if let Some(tools) = &req.tools { body["tools"] = json!(tools); }
        if let Some(tc) = &req.tool_choice { body["tool_choice"] = match tc { ToolChoice::Auto => json!("auto"), ToolChoice::Required => json!("required"), ToolChoice::Named(n) => json!({"type":"function","function":{"name":n}}) }; }
        if let Some(seed) = req.seed { body["seed"] = json!(seed); }
        Ok(body)
    }
}

impl LLMAdapter for OpenAIAdapter {
    fn generate(&self, request: &GenerateRequest) -> super::Result<GenerateResponse> {
        let body = self.build_request(request)?;
        let api_key = self.get_api_key()?;
        let response = self.client.post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send().map_err(|e| LLMError::NetworkError(e.to_string()))?;
        if !response.status().is_success() { return Err(LLMError::RequestError(format!("HTTP {}: {}", response.status(), response.text().map_err(|e| LLMError::NetworkError(e.to_string()))?))); }
        let resp: GenerateResponse = response.json().map_err(|e| LLMError::InvalidResponse(e.to_string()))?;
        Ok(resp)
    }
    fn generate_stream(&self, _request: &GenerateRequest) -> super::Result<Box<dyn Iterator<Item = super::Result<StreamChunk>> + Send>> { Err(LLMError::InternalError("Stream not implemented".into())) }
    fn embed(&self, texts: Vec<String>) -> super::Result<Vec<Vec<f32>>> {
        let body = json!({ "model": self.get_model()?, "input": texts });
        let api_key = self.get_api_key()?;
        let response = self.client.post(format!("{}/embeddings", self.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send().map_err(|e| LLMError::NetworkError(e.to_string()))?;
        if !response.status().is_success() { return Err(LLMError::RequestError(response.text().map_err(|_| LLMError::NetworkError("read error".into()))?)); }
        #[derive(Deserialize)] struct EmbedResponse { data: Vec<EmbedData> }
        #[derive(Deserialize)] struct EmbedData { embedding: Vec<f32> }
        let resp: EmbedResponse = response.json().map_err(|e| LLMError::InvalidResponse(e.to_string()))?;
        Ok(resp.data.into_iter().map(|d| d.embedding).collect())
    }
    fn health_check(&self) -> super::Result<()> {
        let api_key = self.get_api_key()?;
        let response = self.client.get(format!("{}/models", self.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .send().map_err(|e| LLMError::NetworkError(e.to_string()))?;
        if !response.status().is_success() { return Err(LLMError::RequestError(response.text().map_err(|_| LLMError::NetworkError("read error".into()))?)); }
        Ok(())
    }
    fn get_usage(&self) -> Usage { Usage { prompt_tokens:0, completion_tokens:0, total_tokens:0 } }
}





