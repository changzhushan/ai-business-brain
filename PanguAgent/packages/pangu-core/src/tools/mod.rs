//! 工具系统模块
//! 内置工具：文件管理、代码执行、网络搜索、数据处理等

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 工具Trait
pub trait Tool {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn category(&self) -> ToolCategory;
    fn schema(&self) -> Value;
    fn execute(&self, input: Value) -> PgResult<Value>;
    fn validate(&self, input: Value) -> PgResult<()>;
    fn enabled(&self) -> bool { true }
    fn set_enabled(&mut self, enabled: bool);
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ToolCategory {
    File,
    Code,
    Network,
    Data,
    System,
    Communication,
    Custom(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    #[error("Validation failed: {0}")]
    Validation(String),
    #[error("Execution failed: {0}")]
    Execution(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Timeout: {0}")]
    Timeout(String),
    #[error("Tool disabled")]
    Disabled,
}

pub type PgResult<T> = std::result::Result<T, ToolError>;

/// 工具注册表
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}



impl ToolRegistry {
    pub fn new() -> Self {
        Self { tools: HashMap::new() }
    }

    pub fn register(&mut self, tool: Box<dyn Tool>) {
        let name = tool.name().to_string();
        self.tools.insert(name, tool);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    pub fn list(&self) -> Vec<&dyn Tool> {
        self.tools.values().filter(|t| t.enabled()).map(|t| t.as_ref()).collect()
    }

    pub fn execute(&self, name: &str, input: Value) -> PgResult<Value> {
        match self.tools.get(name) {
            Some(tool) => tool.validate(input.clone())?,
            None => return Err(ToolError::Execution(format!("Tool not found: {}", name))),
        }
        match self.tools.get(name) {
            Some(tool) => tool.execute(input),
            None => Err(ToolError::Execution(format!("Tool not found: {}", name))),
        }
    }

    pub fn len(&self) -> usize {
        self.tools.len()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self { Self::new() }
}

/// 文件管理工具
pub struct FileManagerTool;

impl Tool for FileManagerTool {
    fn name(&self) -> &str { "file-manager" }
    fn description(&self) -> &str { "文件读写、目录浏览、搜索" }
    fn category(&self) -> ToolCategory { ToolCategory::File }
    fn schema(&self) -> Value { serde_json::json!({"type":"object","properties":{"action":{"type":"string"},"path":{"type":"string"}}}) }
    fn execute(&self, _input: Value) -> PgResult<Value> {
        Ok(serde_json::json!({"status":"ok","message":"File operation executed"}))
    }
    fn validate(&self, _input: Value) -> PgResult<()> { Ok(()) }
    fn set_enabled(&mut self, _enabled: bool) {}
}

/// 代码执行工具
pub struct CodeExecutorTool;

impl Tool for CodeExecutorTool {
    fn name(&self) -> &str { "code-executor" }
    fn description(&self) -> &str { "在沙箱中执行代码" }
    fn category(&self) -> ToolCategory { ToolCategory::Code }
    fn schema(&self) -> Value { serde_json::json!({"type":"object","properties":{"language":{"type":"string"},"code":{"type":"string"}}}) }
    fn execute(&self, _input: Value) -> PgResult<Value> {
        Ok(serde_json::json!({"status":"ok","output":"","exit_code":0}))
    }
    fn validate(&self, _input: Value) -> PgResult<()> { Ok(()) }
    fn set_enabled(&mut self, _enabled: bool) {}
}

/// 网络搜索工具
pub struct WebSearchTool;

impl Tool for WebSearchTool {
    fn name(&self) -> &str { "web-search" }
    fn description(&self) -> &str { "在互联网上搜索信息" }
    fn category(&self) -> ToolCategory { ToolCategory::Network }
    fn schema(&self) -> Value { serde_json::json!({"type":"object","properties":{"query":{"type":"string"},"engine":{"type":"string"}}}) }
    fn execute(&self, _input: Value) -> PgResult<Value> {
        Ok(serde_json::json!({"status":"ok","results":[]}))
    }
    fn validate(&self, _input: Value) -> PgResult<()> { Ok(()) }
    fn set_enabled(&mut self, _enabled: bool) {}
}






