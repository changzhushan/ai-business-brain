//! 任务规划器模块
//!
//! 负责将用户请求分解为可执行的任务序列（TaskGraph）

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// 行动类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ActionType {
    /// 执行代码
    ExecuteCode(String, Language),
    /// 读取文件
    ReadFile(String),
    /// 写入文件
    WriteFile(String, String),
    /// 执行 Shell 命令
    ExecuteCommand(String),
    /// 网络请求
    HttpRequest(HttpRequest),
    /// 搜索
    Search(String),
    /// 自定义操作
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Language {
    Python,
    JavaScript,
    TypeScript,
    Rust,
    Bash,
    PowerShell,
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HttpRequest {

/// 任务节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskNode {
    pub id: String,
    pub action: ActionType,
    pub dependencies: Vec<String>,
    pub tools: Vec<String>,
    pub timeout: Duration,
    pub description: String,
}

/// 任务图
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskGraph {
    pub nodes: Vec<TaskNode>,
    pub entry_point: String,
}

/// 规划器 trait
pub trait Planner {
    /// 将自然语言请求分解为任务图
    fn plan(&self, request: &str) -> std::result::Result<TaskGraph, PlannerError>;
    /// 根据执行反馈修订任务图
    fn revise(&self, graph: &TaskGraph, feedback: &ExecutionFeedback) -> std::result::Result<TaskGraph, PlannerError>;
}

/// 执行反馈
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionFeedback {
    pub task_id: String,
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}

/// 规划器错误
#[derive(Debug, thiserror::Error)]
pub enum PlannerError {
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    #[error("Failed to parse request: {0}")]
    ParseError(String),
    #[error("Circular dependency detected in task graph")]
    CircularDependency,
    #[error("Unknown task: {0}")]
    UnknownTask(String),
    #[error("Tool not found: {0}")]
    ToolNotFound(String),
    #[error("Planner internal error: {0}")]
    InternalError(String),
}

pub type PgResult<T> = std::result::Result<T, PlannerError>;

/// 默认规划器实现（规则基础版）
pub struct RuleBasedPlanner;

impl RuleBasedPlanner {
    pub fn new() -> Self {
        Self
    }
}

impl Planner for RuleBasedPlanner {
    fn plan(&self, request: &str) -> std::result::Result<TaskGraph, PlannerError> {
        // TODO: 实现真正的 LLM 驱动规划
        // 目前返回一个简单的单节点任务图作为占位
        let node = TaskNode {
            id: "task-0".to_string(),
            action: ActionType::Custom(request.to_string()),
            dependencies: vec![],
            tools: vec![],
            timeout: Duration::from_secs(60),
            description: request.to_string(),
        };
        Ok(TaskGraph {
            nodes: vec![node],
            entry_point: "task-0".to_string(),
        })
    }

    fn revise(&self, graph: &TaskGraph, _feedback: &ExecutionFeedback) -> std::result::Result<TaskGraph, PlannerError> {
        // TODO: 实现基于反馈的修订逻辑
        Ok(graph.clone())
    }
}



