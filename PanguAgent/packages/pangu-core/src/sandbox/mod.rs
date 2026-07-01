//! 安全沙箱模块
//! 工具执行隔离，防止恶意操作

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// 隔离级别
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum IsolationLevel {
    Process,
    Container,
    VM,
}

/// 文件访问策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAccessPolicy {
    pub allowed_paths: Vec<String>,
    pub denied_patterns: Vec<String>,
    pub max_file_size: u64,
}

/// 沙箱配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    pub isolation_level: IsolationLevel,
    pub timeout: Duration,
    pub max_memory: usize,
    pub network_access: bool,
    pub file_access: FileAccessPolicy,
    pub max_processes: usize,
    pub allowed_commands: Vec<String>,
    pub denied_commands: Vec<String>,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            isolation_level: IsolationLevel::Process,
            timeout: Duration::from_secs(60),
            max_memory: 512 * 1024 * 1024,
            network_access: false,
            file_access: FileAccessPolicy {
                allowed_paths: vec![],
                denied_patterns: vec![],
                max_file_size: 10 * 1024 * 1024,
            },
            max_processes: 10,
            allowed_commands: vec![],
            denied_commands: vec!["rm -rf /".to_string(), "format".to_string()],
        }
    }
}

/// 沙箱执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxResult {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration: Duration,
    pub violations: Vec<SandboxViolation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxViolation {
    pub rule: String,
    pub description: String,
    pub severity: ViolationSeverity,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ViolationSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// 沙箱管理器
pub struct SandboxManager {
    pub config: SandboxConfig,
    pub active_sandboxes: HashMap<String, SandboxState>,
}

use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxState {
    pub pid: Option<u32>,
    pub started_at: u64,
    pub status: SandboxStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SandboxStatus {
    Running,
    Completed,
    Failed,
    Terminated,
}

impl SandboxManager {
    pub fn new(config: SandboxConfig) -> Self {
        Self { config, active_sandboxes: HashMap::new() }
    }

    pub fn execute_in_sandbox(&self, cmd: &str, args: &[&str]) -> PgResult<SandboxResult> {
        // TODO: 实现真正的沙箱执行
        // 当前返回模拟结果
        Ok(SandboxResult {
            success: true,
            stdout: "executed successfully".to_string(),
            stderr: String::new(),
            exit_code: 0,
            duration: Duration::from_millis(100),
            violations: vec![],
        })
    }

    pub fn check_violations(&self, command: &str) -> Vec<SandboxViolation> {
        let mut violations = vec![];
        for denied in &self.config.denied_commands {
            if command.contains(denied) {
                violations.push(SandboxViolation {
                    rule: format!("denied_command:{}", denied),
                    description: format!("Command contains denied pattern: {}", denied),
                    severity: ViolationSeverity::Critical,
                });
            }
        }
        violations
    }

    pub fn len_active(&self) -> usize {
        self.active_sandboxes.len()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SandboxError {
    #[error("Command denied by policy: {0}")]
    CommandDenied(String),
    #[error("Timeout exceeded")]
    TimeoutExceeded,
    #[error("Memory limit exceeded")]
    MemoryLimitExceeded,
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}

pub type PgResult<T> = std::result::Result<T, SandboxError>;


