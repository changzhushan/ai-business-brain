//! 任务执行器模块

use crate::planner::{TaskNode, TaskGraph, ExecutionFeedback};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// 执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub task_id: String,
    pub success: bool,
    pub output: String,
    pub duration: Duration,
    pub error: Option<String>,
    pub feedback: Option<ExecutionFeedback>,
}

/// 执行模式
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ExecutionMode {
    Serial,
    Parallel,
    Conditional,
}

/// 执行器 trait
pub trait Executor {
    /// 执行单个任务
    fn execute(&self, task: &TaskNode) -> std::result::Result<ExecutionResult, ExecutorError>;
    /// 并行执行多个任务
    fn execute_parallel(&self, tasks: &[TaskNode]) -> std::result::Result<Vec<ExecutionResult>, ExecutorError>;
    /// 带重试的执行
    fn execute_with_recovery(&self, task: &TaskNode, max_retries: u32) -> std::result::Result<ExecutionResult, ExecutorError>;
}

/// 执行器错误
#[derive(Debug, thiserror::Error)]
pub enum ExecutorError {
    #[error("Task execution failed: {0}")]
    TaskFailed(String),
    #[error("Task timeout after {0:?}")]
    Timeout(Duration),
    #[error("Tool execution error: {0}")]
    ToolError(String),
    #[error("Sandbox violation: {0}")]
    SandboxViolation(String),
    #[error("Internal error: {0}")]
    InternalError(String),
}

pub type PgResult<T> = std::result::Result<T, ExecutorError>;

/// 默认执行器实现
pub struct DefaultExecutor;

impl DefaultExecutor {
    pub fn new() -> Self {
        Self
    }
}

impl Executor for DefaultExecutor {
    fn execute(&self, task: &TaskNode) -> PgResult<ExecutionResult> {
        let start = std::time::Instant::now();
        // TODO: 实现真正的任务执行逻辑
        Ok(ExecutionResult {
            task_id: task.id.clone(),
            success: true,
            output: format!("Executed task: {}", task.description),
            duration: start.elapsed(),
            error: None,
            feedback: None,
        })
    }

    fn execute_parallel(&self, tasks: &[TaskNode]) -> PgResult<Vec<ExecutionResult>> {
        tasks.iter().map(|t| self.execute(t)).collect()
    }

    fn execute_with_recovery(&self, task: &TaskNode, max_retries: u32) -> PgResult<ExecutionResult> {
        let mut last_error = None;
        for attempt in 0..=max_retries {
            match self.execute(task) {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = Some(e.to_string());
                    if attempt < max_retries {
                        tracing::warn!("Retry attempt {}/{} for task {}: {}", attempt + 1, max_retries, task.id, e);
                    }
                }
            }
        }
        Err(ExecutorError::TaskFailed(format!(
            "Failed after {} retries. Last error: {}",
            max_retries,
            last_error.unwrap_or_default()
        )))
    }
}



