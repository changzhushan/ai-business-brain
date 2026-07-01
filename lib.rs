//! PanguCore - 盘古Agent 核心引擎
//!
//! 这是 PanguAgent 的核心库，提供任务规划、执行、记忆、工具调度等基础能力。

pub mod planner;
pub mod executor;
pub mod memory;
pub mod tools;
pub mod router;
pub mod sandbox;
pub mod transport;

pub use planner::*;
pub use executor::*;
pub use memory::*;
pub use tools::*;
pub use router::*;
pub use sandbox::*;
pub use transport::*;

/// Agent 主入口结构体
pub struct Agent {
    pub config: AgentConfig,
}

#[derive(Debug, Clone)]
pub struct AgentConfig {
    /// 默认模型提供商
    pub default_model: String,
    /// 记忆存储路径
    pub memory_path: String,
    /// 工具执行超时（秒）
    pub tool_timeout_secs: u64,
    /// 最大重试次数
    pub max_retries: u32,
}

impl Agent {
    pub fn new(config: AgentConfig) -> Self {
        Self { config }
    }
}
