//! LLM适配器工厂

use super::*;

pub struct LLMAdapterFactory;

impl LLMAdapterFactory {
    pub fn create(provider: ModelProvider) -> super::Result<Box<dyn LLMAdapter>> {
        match &provider {
            ModelProvider::OpenAI { .. } => Ok(Box::new(super::openai::OpenAIAdapter::new(provider)?)),
            _ => Err(LLMError::InternalError(format!("Adapter not implemented for: {}", provider.provider_name()))),
        }
    }
}

/// 统一的LLM管理器
pub struct LLMManager {
    adapters: HashMap<String, Box<dyn LLMAdapter>>,
    default_provider: String,
    usage_stats: UsageStats,
}

#[derive(Default)]
pub struct UsageStats { pub total_requests: usize, pub total_tokens: usize, pub total_cost: f64 }

impl LLMManager {
    pub fn new() -> Self { Self { adapters: HashMap::new(), default_provider: String::new(), usage_stats: UsageStats::default() } }
    
    pub fn add_provider(&mut self, name: String, provider: ModelProvider) -> super::Result<()> {
        let adapter = LLMAdapterFactory::create(provider)?;
        self.adapters.insert(name.clone(), adapter);
        if self.default_provider.is_empty() { self.default_provider = name; }
        Ok(())
    }
    
    pub fn set_default(&mut self, name: &str) -> super::Result<()> {
        if !self.adapters.contains_key(name) { return Err(LLMError::InternalError(format!("Provider {} not found", name))); }
        self.default_provider = name.to_string();
        Ok(())
    }
    
    pub fn generate(&self, request: &GenerateRequest) -> super::Result<GenerateResponse> {
        let adapter = self.adapters.get(&self.default_provider).ok_or(LLMError::InternalError("No default adapter".into()))?;
        let response = adapter.generate(request)?;
        self.usage_stats.total_requests += 1;
        self.usage_stats.total_tokens += response.usage.total_tokens;
        Ok(response)
    }
    
    pub fn generate_with_model(&self, model_name: &str, request: &GenerateRequest) -> super::Result<GenerateResponse> {
        let adapter = self.adapters.get(model_name).ok_or(LLMError::InternalError(format!("Model {} not found", model_name)))?;
        adapter.generate(request)
    }
    
    pub fn get_usage_stats(&self) -> &UsageStats { &self.usage_stats }
    pub fn list_providers(&self) -> Vec<String> { self.adapters.keys().cloned().collect() }
}

impl Default for LLMManager { fn default() -> Self { Self::new() } }





