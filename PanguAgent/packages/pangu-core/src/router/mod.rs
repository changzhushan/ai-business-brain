//! 模型路由模块
//! 根据任务复杂度自动选择最合适的AI模型

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use super::llm_adapter::ModelProvider;

/// 路由策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingStrategy {
    pub simple_tasks: String,
    pub complex_tasks: String,
    pub code_tasks: String,
    pub chinese_tasks: String,
    pub fallback_chain: Vec<String>,
}

/// 模型优先级
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPriority {
    pub model_name: String,
    pub priority: u32,
    pub cost: f64,
    pub speed: f64,
    pub quality: f64,
}

/// 路由结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteResult {
    pub selected_model: String,
    pub provider: String,
    pub reason: String,
    pub estimated_cost: f64,
    pub estimated_latency: u64,
}

/// 路由器Trait
pub trait ModelRouter {
    fn select_model(&self, task_description: &str, task_type: &TaskType) -> PgResult<RouteResult>;
    fn get_fallback(&self, failed_model: &str) -> Option<String>;
    fn list_available_models(&self) -> Vec<String>;
    fn update_routing(&mut self, strategy: RoutingStrategy);
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskType {
    Simple,
    Complex,
    Code,
    Analysis,
    Creative,
    Translation,
    Custom(String),
}

#[derive(Debug, thiserror::Error)]
pub enum RouterError {
    #[error("No available model")]
    NoAvailableModel,
    #[error("Model not found: {0}")]
    ModelNotFound(String),
}

pub type PgResult<T> = std::result::Result<T, RouterError>;

/// 默认路由器实现
pub struct DefaultRouter {
    pub strategy: RoutingStrategy,
    pub available_models: HashMap<String, ModelProvider>,
}



impl DefaultRouter {
    pub fn new() -> Self {
        Self {
            strategy: RoutingStrategy {
                simple_tasks: "gpt-3.5-turbo".to_string(),
                complex_tasks: "gpt-4-turbo".to_string(),
                code_tasks: "claude-3.5-sonnet".to_string(),
                chinese_tasks: "qwen-plus".to_string(),
                fallback_chain: vec!["gpt-3.5-turbo".to_string(), "ollama:llama3".to_string()],
            },
            available_models: HashMap::new(),
        }
    }
}

impl ModelRouter for DefaultRouter {
    fn select_model(&self, _task_description: &str, task_type: &TaskType) -> PgResult<RouteResult> {
        let model_name = match task_type {
            TaskType::Simple => &self.strategy.simple_tasks,
            TaskType::Complex => &self.strategy.complex_tasks,
            TaskType::Code => &self.strategy.code_tasks,
            TaskType::Translation => &self.strategy.chinese_tasks,
            _ => &self.strategy.simple_tasks,
        };
        
        Ok(RouteResult {
            selected_model: model_name.clone(),
            provider: "unknown".to_string(),
            reason: format!("Selected based on task type: {:?}", task_type),
            estimated_cost: 0.0,
            estimated_latency: 1000,
        })
    }

    fn get_fallback(&self, _failed_model: &str) -> Option<String> {
        self.strategy.fallback_chain.first().cloned()
    }

    fn list_available_models(&self) -> Vec<String> {
        self.available_models.keys().cloned().collect()
    }

    fn update_routing(&mut self, strategy: RoutingStrategy) {
        self.strategy = strategy;
    }
}

impl Default for DefaultRouter {
    fn default() -> Self { Self::new() }
}





